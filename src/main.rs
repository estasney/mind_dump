use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use device_query::{DeviceQuery, DeviceState, Keycode};
use std::sync::{mpsc, Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};
const SHORTCUT_KEY: Keycode = Keycode::F9;
const HOLD_DURATION: Duration = Duration::from_millis(200);
fn is_shortcut_key_pressed(keys: &DeviceState) -> bool {
    let keys: Vec<Keycode> = keys.get_keys();
    keys.contains(&SHORTCUT_KEY) && keys.len() == 1
}

fn write_to_file(captured_audio: Arc<Mutex<Vec<f32>>>, filename: &str) {
    let spec = hound::WavSpec {
        channels: 2,
        sample_rate: 44100,
        bits_per_sample: 32,
        sample_format: hound::SampleFormat::Float,
    };

    let mut writer = hound::WavWriter::create(filename, spec).unwrap();
    let audio_data = captured_audio.lock().unwrap();
    for sample in audio_data.iter() {
        writer.write_sample(*sample).unwrap();
    }
    writer.finalize().unwrap();
}

fn handle_audio_capture(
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
    let config = device
        .default_input_config()
        .expect("No default input config");
    println!("Default input config: {:?}", config);
    let stream = device
        .build_input_stream(
            &config.config(),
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

fn main() {
    let device_state = DeviceState::new();
    let (tx, rx) = mpsc::channel();
    let captured_audio = Arc::new(Mutex::new(Vec::new()));
    let stop_recording = Arc::new(Mutex::new(false));

    let mut key_pressed_time: Option<Instant> = None;
    let mut key_held: bool = false;
    let mut handle: Option<thread::JoinHandle<()>> = None;

    println!(
        "MindDump is running. Press and hold {} for at least {}ms to trigger the event.",
        SHORTCUT_KEY,
        HOLD_DURATION.as_millis()
    );

    loop {
        let key_pressed = is_shortcut_key_pressed(&device_state);
        let now = Instant::now();

        match (key_pressed, &key_pressed_time, key_held) {
            (false, Some(_), true) => {
                // Key released after being held
                *stop_recording.lock().unwrap() = true;
                key_pressed_time = None;
                key_held = false;
                if let Some(handle) = handle.take() {
                    handle.join().expect("Failed to join thread");
                    rx.try_recv().ok().map(|audio_data| {
                        write_to_file(Arc::new(Mutex::new(audio_data)), "output.wav");
                    });
                }
            }
            (false, Some(_), false) => {
                // Key released without being held
                println!("Cancelling press.");
                key_pressed_time = None;
            }
            (true, None, false) => {
                // Key pressed for the first time
                key_pressed_time = Some(now);
            }
            (true, Some(t), false) if (now - *t) > HOLD_DURATION => {
                // Key held for the required duration
                println!("Key held for at least {}ms", t.elapsed().as_millis());
                key_held = true;
            }
            (true, Some(_), true) => {
                // Key still held after triggering the event
                println!("Key held, continue recording");
            }
            _ => {}
        }

        if key_held && handle.is_none() {
            let stop_recording = stop_recording.clone();
            let tx = tx.clone();
            let captured_audio = captured_audio.clone();
            handle = Some(thread::spawn(move || {
                handle_audio_capture(captured_audio, stop_recording, tx);
            }));
        }

        thread::sleep(Duration::from_millis(100));
    }
}
