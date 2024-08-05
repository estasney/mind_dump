use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::sync::{mpsc, Arc, Mutex};

pub struct AudioCaptureState {
    captured_audio: Mutex<Vec<f32>>,
    stop_recording: Mutex<bool>,
}

impl AudioCaptureState {
    pub fn new() -> Self {
        AudioCaptureState {
            captured_audio: Mutex::new(Vec::new()),
            stop_recording: Mutex::new(false),
        }
    }
    pub fn set_stop_recording(&self, value: bool) {
        *self.stop_recording.lock().unwrap() = value;
    }
    pub fn clear_captured_audio(&self) {
        self.captured_audio.lock().unwrap().clear();
    }
    pub fn get_captured_audio(&self) -> Vec<f32> {
        self.captured_audio.lock().unwrap().clone()
    }
}
pub fn handle_audio_capture(audio_state: Arc<AudioCaptureState>, tx: mpsc::Sender<Vec<f32>>) {
    let host = cpal::default_host();
    let device = host
        .default_input_device()
        .expect("No input device available");

    let state_clone = Arc::clone(&audio_state);
    let config = cpal::StreamConfig {
        channels: 1,
        sample_rate: cpal::SampleRate(16000),
        buffer_size: cpal::BufferSize::Default,
    };
    state_clone.clear_captured_audio();
    let stream = device
        .build_input_stream(
            &config,
            move |data: &[f32], _: &cpal::InputCallbackInfo| {
                let mut buffer = state_clone.captured_audio.lock().unwrap();
                buffer.extend_from_slice(data);
            },
            |err| {
                eprintln!("An error occurred on the input audio stream: {}", err);
            },
            None,
        )
        .expect("Failed to build input stream");

    stream.play().expect("Failed to start the audio stream");

    let stop_clone = Arc::clone(&audio_state);

    loop {
        let stop = {
            let flag = stop_clone.stop_recording.lock().unwrap();
            *flag
        };
        if stop {
            tx.send(audio_state.get_captured_audio()).unwrap();
            return;
        }
    }
    
    
}
