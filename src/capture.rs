use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{Device, FromSample, SampleFormat, SizedSample, Stream, StreamConfig, StreamError};

use std::mem;
use std::sync::mpsc::Receiver;
use std::sync::{mpsc, Arc, Mutex};
use std::{io, thread};

pub struct Recording {
    pub samples: Vec<f32>,
    pub sample_rate: u32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub enum InputChoice {
    #[default]
    SystemDefault,
    Named(String),
}

impl InputChoice {
    pub fn label(&self) -> &str {
        match self {
            InputChoice::SystemDefault => "System default",
            InputChoice::Named(name) => name,
        }
    }

    pub fn resolve(&self) -> io::Result<Device> {
        let host = cpal::default_host();
        match self {
            InputChoice::SystemDefault => host.default_input_device().ok_or_else(|| {
                io::Error::other(
                    "No microphone found. Connect one, or enable it in the system sound settings.",
                )
            }),
            InputChoice::Named(name) => {
                let mut matches = host
                    .input_devices()
                    .map_err(io::Error::other)?
                    .filter(|device| device.name().is_ok_and(|device_name| &device_name == name));
                match (matches.next(), matches.next()) {
                    (Some(device), None) => Ok(device),
                    (None, _) => Err(io::Error::other(format!(
                        "No microphone named \"{name}\" is connected."
                    ))),
                    (Some(_), Some(_)) => Err(io::Error::other(format!(
                        "Several microphones are named \"{name}\". Choose the system default \
                         and set the microphone in the system sound settings."
                    ))),
                }
            }
        }
    }
}

pub fn input_device_names() -> io::Result<Vec<String>> {
    Ok(cpal::default_host()
        .input_devices()
        .map_err(io::Error::other)?
        .filter_map(|device| device.name().ok())
        .collect())
}

pub type CaptureThread = (
    Receiver<io::Result<Recording>>,
    Arc<Mutex<bool>>,
    thread::JoinHandle<()>,
);

fn build_mono_stream<T>(
    device: &Device,
    config: &StreamConfig,
    mut on_samples: impl FnMut(&[f32]) + Send + 'static,
    on_error: impl FnMut(StreamError) + Send + 'static,
) -> Result<Stream, cpal::BuildStreamError>
where
    T: SizedSample,
    f32: FromSample<T>,
{
    let channels = config.channels as usize;
    device.build_input_stream(
        config,
        move |data: &[T], _: &cpal::InputCallbackInfo| {
            let mono: Vec<f32> = data
                .chunks(channels)
                .map(|frame| {
                    frame
                        .iter()
                        .map(|&sample| sample.to_sample::<f32>())
                        .sum::<f32>()
                        / channels as f32
                })
                .collect();
            on_samples(&mono);
        },
        on_error,
        None,
    )
}

/// Returns the playing stream and its sample rate.
fn open_stream(
    device: &Device,
    on_samples: impl FnMut(&[f32]) + Send + 'static,
    on_error: impl FnMut(StreamError) + Send + 'static,
) -> io::Result<(Stream, u32)> {
    // Windows shared mode accepts only the device's own format.
    let supported = device.default_input_config().map_err(|error| {
        io::Error::other(format!("Failed to read the microphone format: {error}"))
    })?;
    let config = supported.config();
    let stream = match supported.sample_format() {
        SampleFormat::F32 => build_mono_stream::<f32>(device, &config, on_samples, on_error),
        SampleFormat::I16 => build_mono_stream::<i16>(device, &config, on_samples, on_error),
        SampleFormat::U16 => build_mono_stream::<u16>(device, &config, on_samples, on_error),
        SampleFormat::I32 => build_mono_stream::<i32>(device, &config, on_samples, on_error),
        other => {
            return Err(io::Error::other(format!(
                "The microphone uses an unsupported sample format: {other}"
            )))
        }
    }
    .map_err(|error| io::Error::other(format!("Failed to open the microphone: {error}")))?;
    stream
        .play()
        .map_err(|error| io::Error::other(format!("Failed to start the microphone: {error}")))?;
    Ok((stream, config.sample_rate.0))
}

pub fn start_capture_thread<F, T>(
    input: &InputChoice,
    stream_callback: F,
    mut display_callback: T,
) -> io::Result<CaptureThread>
where
    F: Fn(&[f32]) + Send + 'static,
    T: FnMut() + Send + 'static,
{
    let device = input.resolve()?;
    let stop_signal = Arc::new(Mutex::new(false));
    let stop_clone = Arc::clone(&stop_signal);
    let (opened_tx, opened_rx) = mpsc::channel();
    let (recording_tx, recording_rx) = mpsc::channel();

    let handle = thread::spawn(move || {
        let capture_buffer = Arc::new(Mutex::new(Vec::new()));
        let capture_clone = Arc::clone(&capture_buffer);
        let on_samples = move |samples: &[f32]| {
            capture_clone.lock().unwrap().extend_from_slice(samples);
            stream_callback(samples);
        };
        let stream_error = Arc::new(Mutex::new(None));
        let error_clone = Arc::clone(&stream_error);
        let on_error = move |error: StreamError| {
            *error_clone.lock().unwrap() = Some(error);
        };

        let (stream, sample_rate) = match open_stream(&device, on_samples, on_error) {
            Ok(opened) => {
                let _ = opened_tx.send(Ok(()));
                opened
            }
            Err(error) => {
                let _ = opened_tx.send(Err(error));
                return;
            }
        };

        while !*stop_clone.lock().unwrap() {
            if let Some(error) = stream_error.lock().unwrap().take() {
                let _ = recording_tx.send(Err(io::Error::other(format!(
                    "The microphone stopped: {error}"
                ))));
                return;
            }
            display_callback();
            thread::sleep(std::time::Duration::from_millis(50));
        }
        drop(stream);

        let samples = mem::take(&mut *capture_buffer.lock().unwrap());
        // Windows gives zeros when microphone access is off.
        let recording = if !samples.is_empty() && samples.iter().all(|&sample| sample == 0.0) {
            Err(io::Error::other(
                "The microphone recorded only silence. Check that it is not muted. \
                 On Windows, check Settings > Privacy & security > Microphone.",
            ))
        } else {
            Ok(Recording {
                samples,
                sample_rate,
            })
        };
        let _ = recording_tx.send(recording);
    });

    match opened_rx.recv() {
        Ok(Ok(())) => Ok((recording_rx, stop_signal, handle)),
        Ok(Err(error)) => Err(error),
        Err(_) => Err(io::Error::other("The microphone thread stopped.")),
    }
}
