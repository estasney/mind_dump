use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{
    BuildStreamError, DefaultStreamConfigError, Device, DevicesError, FromSample, PlayStreamError,
    SampleFormat, SizedSample, Stream, StreamConfig, StreamError, SupportedStreamConfig,
};

use crate::meter::FftMeter;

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
            InputChoice::SystemDefault => host
                .default_input_device()
                .ok_or_else(|| io::Error::other("No microphone found.")),
            InputChoice::Named(name) => {
                let mut matches = host
                    .input_devices()
                    .map_err(devices_error)?
                    .filter(|device| device.name().is_ok_and(|device_name| &device_name == name));
                match (matches.next(), matches.next()) {
                    (Some(device), None) => Ok(device),
                    (None, _) => Err(io::Error::other(format!("No microphone named \"{name}\"."))),
                    (Some(_), Some(_)) => Err(io::Error::other(format!(
                        "Several microphones named \"{name}\"."
                    ))),
                }
            }
        }
    }
}

fn devices_error(error: DevicesError) -> io::Error {
    match error {
        DevicesError::BackendSpecific { err } => io::Error::other(err.description),
    }
}

fn stream_error(error: StreamError) -> io::Error {
    match error {
        StreamError::DeviceNotAvailable => io::Error::other("Microphone disconnected."),
        StreamError::BackendSpecific { err } => io::Error::other(err.description),
    }
}

pub fn input_device_names() -> io::Result<Vec<String>> {
    Ok(cpal::default_host()
        .input_devices()
        .map_err(devices_error)?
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

fn input_config(device: &Device) -> io::Result<SupportedStreamConfig> {
    // Windows shared mode accepts only the device's own format.
    device.default_input_config().map_err(|error| match error {
        DefaultStreamConfigError::DeviceNotAvailable => {
            io::Error::other("Microphone not available.")
        }
        DefaultStreamConfigError::StreamTypeNotSupported => {
            io::Error::other("Microphone does not support recording.")
        }
        DefaultStreamConfigError::BackendSpecific { err } => io::Error::other(err.description),
    })
}

fn open_stream(
    device: &Device,
    supported: &SupportedStreamConfig,
    on_samples: impl FnMut(&[f32]) + Send + 'static,
    on_error: impl FnMut(StreamError) + Send + 'static,
) -> io::Result<Stream> {
    let config = supported.config();
    let stream = match supported.sample_format() {
        SampleFormat::F32 => build_mono_stream::<f32>(device, &config, on_samples, on_error),
        SampleFormat::I16 => build_mono_stream::<i16>(device, &config, on_samples, on_error),
        SampleFormat::U16 => build_mono_stream::<u16>(device, &config, on_samples, on_error),
        SampleFormat::I32 => build_mono_stream::<i32>(device, &config, on_samples, on_error),
        other => {
            return Err(io::Error::other(format!(
                "Unsupported microphone sample format: {other}."
            )))
        }
    }
    .map_err(|error| match error {
        BuildStreamError::DeviceNotAvailable => io::Error::other("Microphone not available."),
        BuildStreamError::StreamConfigNotSupported => {
            io::Error::other("Microphone format not supported.")
        }
        BuildStreamError::InvalidArgument => io::Error::other("Invalid microphone settings."),
        BuildStreamError::StreamIdOverflow => io::Error::other("Too many audio streams."),
        BuildStreamError::BackendSpecific { err } => io::Error::other(err.description),
    })?;
    stream.play().map_err(|error| match error {
        PlayStreamError::DeviceNotAvailable => io::Error::other("Microphone not available."),
        PlayStreamError::BackendSpecific { err } => io::Error::other(err.description),
    })?;
    Ok(stream)
}

/// `on_levels` receives the meter's band levels while recording.
pub fn start_capture_thread(
    input: &InputChoice,
    mut on_levels: impl FnMut(Vec<f32>) + Send + 'static,
) -> io::Result<CaptureThread> {
    let device = input.resolve()?;
    let stop_signal = Arc::new(Mutex::new(false));
    let stop_clone = Arc::clone(&stop_signal);
    let (opened_tx, opened_rx) = mpsc::channel();
    let (recording_tx, recording_rx) = mpsc::channel();

    let handle = thread::spawn(move || {
        let supported = match input_config(&device) {
            Ok(supported) => supported,
            Err(error) => {
                let _ = opened_tx.send(Err(error));
                return;
            }
        };
        let sample_rate = supported.sample_rate().0;
        let meter = Arc::new(Mutex::new(FftMeter::new(sample_rate)));
        let meter_clone = Arc::clone(&meter);
        let capture_buffer = Arc::new(Mutex::new(Vec::new()));
        let capture_clone = Arc::clone(&capture_buffer);
        let on_samples = move |samples: &[f32]| {
            capture_clone.lock().unwrap().extend_from_slice(samples);
            meter_clone.lock().unwrap().add_samples(samples);
        };
        let pending_error = Arc::new(Mutex::new(None));
        let error_clone = Arc::clone(&pending_error);
        let on_error = move |error: StreamError| {
            *error_clone.lock().unwrap() = Some(error);
        };

        let stream = match open_stream(&device, &supported, on_samples, on_error) {
            Ok(stream) => {
                let _ = opened_tx.send(Ok(()));
                stream
            }
            Err(error) => {
                let _ = opened_tx.send(Err(error));
                return;
            }
        };

        while !*stop_clone.lock().unwrap() {
            if let Some(error) = pending_error.lock().unwrap().take() {
                let _ = recording_tx.send(Err(stream_error(error)));
                return;
            }
            on_levels(meter.lock().unwrap().levels());
            thread::sleep(std::time::Duration::from_millis(50));
        }
        drop(stream);

        let samples = mem::take(&mut *capture_buffer.lock().unwrap());
        // Windows gives zeros when microphone access is off.
        let recording = if !samples.is_empty() && samples.iter().all(|&sample| sample == 0.0) {
            Err(io::Error::other("The microphone recorded only silence."))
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
