use std::io::{stdout, Write};
use std::path::PathBuf;
use std::sync::{mpsc, Arc};
use std::time::Duration;
use std::{fs, thread};

use arboard::Clipboard;
use clap::Parser;
use dirs::data_local_dir;
use whisper_rs::install_whisper_log_trampoline;

use arg_parser::Args;

use crate::arg_parser::Model;
use crate::capture::AudioCaptureState;
use crate::model::WhisperModel;

mod capture;
mod transcribe;

mod arg_parser;
mod keys;
mod model;
mod out;

pub const APP_NAME: &str = "mind_dump";
pub const MODELS_FOLDER: &str = "models";

fn setup_model(model: Model) -> Arc<WhisperModel> {
    // Silences the whisper-rs logs
    install_whisper_log_trampoline();
    let model_dir: PathBuf = [
        data_local_dir().unwrap().as_path(),
        APP_NAME.as_ref(),
        MODELS_FOLDER.as_ref(),
    ]
    .iter()
    .collect();
    fs::create_dir_all(model_dir).expect("Failed to create model directory");
    let mut whisper_model = WhisperModel::new(model);
    whisper_model.load();
    Arc::new(whisper_model)
}

fn main() {
    let args = Args::parse();
    let shortcut = args.shortcut;
    let model = args.model;
    let whisper_model = setup_model(model);
    let mut key_monitor = keys::KeyHandler::new(shortcut.clone(), args.hold_duration);
    let audio_state = Arc::new(AudioCaptureState::new());

    let (tx_audio, rx_audio) = mpsc::channel();
    let (tx_transcript, rx_transcript) = mpsc::channel();

    let mut clipboard = Clipboard::new().unwrap();
    let mut active = false;
    let mut capture_handle: Option<thread::JoinHandle<()>> = None;
    out::preamble_cli(&shortcut, args.hold_duration);

    loop {
        let key_pressed = &key_monitor.key_tick();
        match (active, key_pressed) {
            (true, false) => {
                // Key released, start transcribing
                capture_handle.take();
                out::print_transcribing();
                let state_clone = Arc::clone(&audio_state);
                let model_clone = Arc::clone(&whisper_model);
                let tx = tx_transcript.clone();
                Some(thread::spawn(move || {
                    let inner_clone = Arc::clone(&state_clone);
                    transcribe::transcribe_audio(inner_clone, model_clone, tx);
                }));
                let transcript = rx_transcript.recv().unwrap();
                if let Some(transcript) = transcript {
                    clipboard.set_text(&transcript).unwrap();
                    println!("{}", transcript);
                } else {
                    println!("No transcript available");
                }
                active = false;
            }
            (false, true) => {
                // Key held for the required duration

                active = true;
            }
            _ => {}
        }

        if active && capture_handle.is_none() {
            let tx = tx_audio.clone();

            let state_clone = Arc::clone(&audio_state);
            capture_handle = Some(thread::spawn(move || {
                capture::handle_audio_capture(state_clone, tx);
            }));
            stdout().flush().unwrap();
            print!("Recording audio.");
            while key_monitor.key_tick() == true {
                // Wait for the key to be released
                thread::sleep(Duration::from_millis(100));
                print!(".");
                stdout().flush().unwrap();
            }
            println!();
            audio_state.set_stop_recording(true);
            // Key released after being held
            // Wait for the audio capture thread to finish
            rx_audio.recv().unwrap();
            audio_state.set_stop_recording(false);
        }
        thread::sleep(Duration::from_millis(100));
    }
}
