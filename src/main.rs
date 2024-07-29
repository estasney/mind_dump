use std::sync::{Arc, mpsc, Mutex};
use std::thread;
use std::time::Duration;

use arboard::Clipboard;
use device_query::{Keycode};

mod capture;
mod transcribe;

mod model;
mod keys;

const SHORTCUT_KEY: Keycode = Keycode::F9;
const HOLD_DURATION: Duration = Duration::from_millis(200);


fn main() {
    let mut key_monitor = keys::KeyHandler::new(SHORTCUT_KEY, HOLD_DURATION);
    let (tx, rx) = mpsc::channel();
    let captured_audio = Arc::new(Mutex::new(Vec::new()));
    let stop_recording = Arc::new(Mutex::new(false));
    let mut clipboard = Clipboard::new().unwrap();

    let mut active = false;
    let mut handle: Option<thread::JoinHandle<()>> = None;

    println!(
        "MindDump is running. Press and hold {} for at least {}ms to trigger the event.",
        SHORTCUT_KEY,
        HOLD_DURATION.as_millis()
    );

    loop {
        let key_pressed = &key_monitor.key_tick();

        match (active, key_pressed) {
            (true, false) => {
                
                handle.take();
                println!("Transcribing audio...");
                let transcription = transcribe::transcribe_audio(captured_audio.clone());
                clipboard.set_text(&transcription).unwrap();
                captured_audio.lock().unwrap().clear();
                active = false;
            }
            (false, true) => {
                // Key held for the required duration
                
                active = true;
            }
            _ => {}
        }

        if active && handle.is_none() {
            
            let stop_recording = stop_recording.clone();
            let tx = tx.clone();
            let captured_audio = captured_audio.clone();
            let stop_recording_copy = stop_recording.clone();
            handle = Some(thread::spawn(move || {
                capture::handle_audio_capture(captured_audio, stop_recording, tx);
            }));
            while key_monitor.key_tick() == true {
                // Wait for the key to be released
                thread::sleep(Duration::from_millis(100));
                println!("Waiting for key release");
            }
            *stop_recording_copy.lock().unwrap() = true;
            // Key released after being held
            // Wait for the audio capture thread to finish
            rx.recv().unwrap();
            *stop_recording_copy.lock().unwrap() = false;
        }
        thread::sleep(Duration::from_millis(100));
    }
}
