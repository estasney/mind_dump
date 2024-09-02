use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};

use std::sync::mpsc::Receiver;
use std::sync::{mpsc, Arc, Mutex};
use std::{io, thread};


use crate::out::Meter;

type CaptureReceiver = Receiver<Vec<f32>>;
type CaptureStopSignal = Arc<Mutex<bool>>;
type CaptureThreadHandle = thread::JoinHandle<io::Result<()>>;
type CaptureThread = (CaptureReceiver, CaptureStopSignal, CaptureThreadHandle);

const SAMPLE_RATE: u32 = 16000;



pub fn start_capture_thread() -> CaptureThread {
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
        let meter = Arc::new(Mutex::new(Meter::with_sample_rate(SAMPLE_RATE as f32)));
        let meter_clone = Arc::clone(&meter);
        let capture_buffer= Arc::new(Mutex::new(Vec::new()));
        let capture_clone = capture_buffer.clone();
        
        let stream = device
            .build_input_stream(
                &config,
                move |data: &[f32], _: &cpal::InputCallbackInfo| {
                    let capture_clone = Arc::clone(&capture_clone);
                    let meter_clone = Arc::clone(&meter);
                    capture_clone.lock().unwrap().extend_from_slice(data);
                    meter_clone.lock().unwrap().add_samples(data);
                },
                |err| {
                    panic!("An error occurred on the input audio stream: {}", err);
                },
                None,
            )
            .expect("Failed to build input stream");
        
        stream.play().expect("Failed to pause the audio stream");
        
        loop {
            
            let is_stopped = {*stop_clone.lock().unwrap()};
            if is_stopped {
                {
                    let locked_capture = capture_buffer.lock().unwrap();
                    tx_clone.send(locked_capture.to_vec()).unwrap();
                }
                break;
            }
            meter_clone.lock().unwrap().update().display();
            thread::sleep(std::time::Duration::from_millis(50));
        }
        meter_clone.lock().unwrap().clear_output();
        Ok(())
    });

    (rx, stop_signal, handle)
}

