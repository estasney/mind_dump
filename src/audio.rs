use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{Stream};
use std::sync::{Arc, Mutex};
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

pub struct Audio {
    stop_signal: Arc<AtomicBool>,
    input_stream: Option<Stream>,
    output_stream: Option<Stream>,
    audio_data: Arc<Mutex<Vec<f32>>>,
}

impl Audio {
    pub fn new() -> Self {
        Self {
            stop_signal: Arc::new(AtomicBool::new(false)),
            input_stream: None,
            output_stream: None,
            audio_data: Arc::new(Mutex::new(Vec::new())),
        }
    }

    pub fn start(&mut self) {
        self.stop_signal.store(false, Ordering::Relaxed);
        self.audio_data.lock().unwrap().clear();

        let host = cpal::default_host();

        let input_device = host.default_input_device().expect("Failed to get default input device");
        let output_device = host.default_output_device().expect("Failed to get default output device");

        let input_config = input_device.default_input_config().expect("Failed to get default input config");
        let output_config = output_device.default_output_config().expect("Failed to get default output config");



        let stop_signal = self.stop_signal.clone();
        let audio_data = self.audio_data.clone();

        let input_stream = input_device.build_input_stream(
            &input_config.into(),
            move |data: &[f32], _: &cpal::InputCallbackInfo| {
                if stop_signal.load(Ordering::Relaxed) {
                    return;
                }
                let mut input_data = audio_data.lock().unwrap();
                input_data.extend_from_slice(data);
            },
            move |err| {
                eprintln!("Input stream error: {:?}", err);
            },
            None
        ).expect("Failed to build input stream");

        input_stream.play().expect("Failed to play input stream");

        let output_data = self.audio_data.clone();
        let output_stream = output_device.build_output_stream(
            &output_config.into(),
            move |data: &mut [f32], _: &cpal::OutputCallbackInfo| {
                let mut output_data = output_data.lock().unwrap();
                let len = data.len();
                if output_data.len() >= len {
                    data.copy_from_slice(&output_data[..len]);
                    output_data.drain(..len);
                } else {
                    data.fill(0.0);
                }
            },
            move |err| {
                eprintln!("Output stream error: {:?}", err);
            },
            None
        ).expect("Failed to build output stream");

        output_stream.play().expect("Failed to play output stream");

        self.input_stream = Some(input_stream);
        self.output_stream = Some(output_stream);
    }

    pub fn stop(&mut self) {
        self.stop_signal.store(true, Ordering::Relaxed);
        thread::sleep(Duration::from_millis(100)); // Give some time to stop
        self.input_stream = None;
        self.output_stream = None;
    }
}