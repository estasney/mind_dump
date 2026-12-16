use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{Device, FromSample, SampleFormat, SizedSample, Stream, StreamConfig};

use std::sync::mpsc::Receiver;
use std::sync::{mpsc, Arc, Mutex};
use std::{io, thread};

pub struct Recording {
    pub samples: Vec<f32>,
    pub sample_rate: u32,
}

type CaptureReceiver = Receiver<Recording>;
type CaptureStopSignal = Arc<Mutex<bool>>;
type CaptureThreadHandle = thread::JoinHandle<io::Result<()>>;
pub type CaptureThread = (CaptureReceiver, CaptureStopSignal, CaptureThreadHandle);

fn build_mono_stream<T, F>(
    device: &Device,
    config: &StreamConfig,
    mut on_samples: F,
) -> Result<Stream, cpal::BuildStreamError>
where
    T: SizedSample,
    f32: FromSample<T>,
    F: FnMut(&[f32]) + Send + 'static,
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
        |err| {
            panic!("An error occurred on the input audio stream: {}", err);
        },
        None,
    )
}

pub fn start_capture_thread<F, T>(stream_callback: F, mut display_callback: T) -> CaptureThread
where
    F: Fn(&[f32]) + Send + 'static,
    T: FnMut() + Send + 'static,
{
    let stop_signal: Arc<Mutex<bool>> = Arc::new(Mutex::new(false));
    let (tx, rx) = mpsc::channel();
    let host = cpal::default_host();
    let device = host
        .default_input_device()
        .expect("No input device available");
    let tx_clone = tx.clone();
    let stop_clone = stop_signal.clone();

    let handle = thread::spawn(move || {
        // Windows shared mode accepts only the device's own format.
        let supported = device
            .default_input_config()
            .unwrap_or_else(|error| panic!("Failed to read the microphone format: {error}"));
        let sample_rate = supported.sample_rate().0;
        let config = supported.config();
        let capture_buffer = Arc::new(Mutex::new(Vec::new()));
        let capture_clone = capture_buffer.clone();
        let on_samples = move |samples: &[f32]| {
            capture_clone.lock().unwrap().extend_from_slice(samples);
            stream_callback(samples);
        };
        let stream = match supported.sample_format() {
            SampleFormat::F32 => build_mono_stream::<f32, _>(&device, &config, on_samples),
            SampleFormat::I16 => build_mono_stream::<i16, _>(&device, &config, on_samples),
            SampleFormat::U16 => build_mono_stream::<u16, _>(&device, &config, on_samples),
            SampleFormat::I32 => build_mono_stream::<i32, _>(&device, &config, on_samples),
            other => panic!("Unsupported microphone sample format: {other}"),
        }
        .unwrap_or_else(|error| panic!("Failed to open the microphone: {error}"));

        stream.play().expect("Failed to pause the audio stream");

        loop {
            let is_stopped = { *stop_clone.lock().unwrap() };
            if is_stopped {
                {
                    let locked_capture = capture_buffer.lock().unwrap();
                    tx_clone
                        .send(Recording {
                            samples: locked_capture.to_vec(),
                            sample_rate,
                        })
                        .unwrap();
                }
                break;
            }
            display_callback();
            thread::sleep(std::time::Duration::from_millis(50));
        }
        Ok(())
    });

    (rx, stop_signal, handle)
}
