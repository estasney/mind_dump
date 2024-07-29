use std::sync::{Arc, mpsc, Mutex};
use std::thread;
use std::time::Duration;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};

pub fn handle_audio_capture(
    captured_audio: Arc<Mutex<Vec<f32>>>,
    stop_recording: Arc<Mutex<bool>>,
    tx: mpsc::Sender<Vec<f32>>,
) {
    let host = cpal::default_host();
    let device = host
        .default_input_device()
        .expect("No input device available");
    let inner_audio_data = captured_audio.clone();
    println!("Capturing audio from: {}", device.name().unwrap());
    let config = cpal::StreamConfig {
        channels: 1,
        sample_rate: cpal::SampleRate(16000),
        buffer_size: cpal::BufferSize::Default,
    };

    println!("Default input config: {:?}", config);
    let stream = device
        .build_input_stream(
            &config,
            move |data: &[f32], _: &cpal::InputCallbackInfo| {
                let mut buffer = inner_audio_data.lock().unwrap();
                buffer.extend_from_slice(data);
            },
            |err| {
                eprintln!("An error occurred on the input audio stream: {}", err);
            },
            None,
        )
        .expect("Failed to build input stream");

    stream.play().expect("Failed to start the audio stream");

    while !*stop_recording.lock().unwrap() {
        thread::sleep(Duration::from_millis(100));
    }

    drop(stream);

    tx.send(captured_audio.lock().unwrap().clone())
        .expect("Failed to send data");
}