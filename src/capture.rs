use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};


use std::sync::mpsc::Receiver;
use std::sync::{mpsc, Arc, Mutex};
use std::{io, thread};

type CaptureReceiver = Receiver<Vec<f32>>;
type CaptureStopSignal = Arc<Mutex<bool>>;
type CaptureThreadHandle = thread::JoinHandle<io::Result<()>>;
pub type CaptureThread = (CaptureReceiver, CaptureStopSignal, CaptureThreadHandle);

pub const SAMPLE_RATE: u32 = 16000;

pub fn start_capture_thread<F, T>(stream_callback: F, mut display_callback: T) -> CaptureThread 
where 
    F: Fn(&[f32]) + Send + 'static, 
    T: FnMut() + Send + 'static
{
    let stop_signal: Arc<Mutex<bool>> = Arc::new(Mutex::new(false));
    let (tx, rx) = mpsc::channel();
    let host = cpal::default_host();
    let device = host
        .default_input_device()
        .expect("No input device available");
    let config = cpal::StreamConfig {
        channels: 1,
        sample_rate: cpal::SampleRate(SAMPLE_RATE),
        buffer_size: cpal::BufferSize::Default,
    };
    let tx_clone = tx.clone();
    let stop_clone = stop_signal.clone();

    let handle = thread::spawn(move || {
        let capture_buffer = Arc::new(Mutex::new(Vec::new()));
        let capture_clone = capture_buffer.clone();
        let stream = device
            .build_input_stream(
                &config,
                move |data: &[f32], _: &cpal::InputCallbackInfo| {
                    let capture_clone = Arc::clone(&capture_clone);
                    capture_clone.lock().unwrap().extend_from_slice(data);
                    stream_callback(data);
                    
                },
                |err| {
                    panic!("An error occurred on the input audio stream: {}", err);
                },
                None,
            )
            .expect("Failed to build input stream");

        stream.play().expect("Failed to pause the audio stream");

        loop {
            let is_stopped = { *stop_clone.lock().unwrap() };
            if is_stopped {
                {
                    let locked_capture = capture_buffer.lock().unwrap();
                    tx_clone.send(locked_capture.to_vec()).unwrap();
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
