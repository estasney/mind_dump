use arboard::Clipboard;
use clap::Parser;
use dirs::data_local_dir;
use std::fs;
use std::path::PathBuf;
use std::sync::Arc;
use whisper_rs::install_whisper_log_trampoline;
use arg_parser::Args;

use crate::arg_parser::Model;
use crate::model::WhisperModel;

mod capture;

mod arg_parser;

mod keys;
mod meter;
mod model;
mod out;
mod transcribe;

pub const APP_NAME: &str = "mind_dump";
pub const MODELS_FOLDER: &str = "models";

fn setup_model(model: Model) -> WhisperModel {
    // Silences the whisper.cpp logs
    install_whisper_log_trampoline();
    let model_dir: PathBuf = [
        data_local_dir().unwrap().as_path(),
        APP_NAME.as_ref(),
        MODELS_FOLDER.as_ref(),
    ]
    .iter()
    .collect();
    fs::create_dir_all(model_dir).expect("Failed to create model directory");
    WhisperModel::with_model(model).load()
}

fn main() {
    let args = Args::parse();
    let shortcut = args.shortcut;
    let model = args.model;
    let whisper_model = Arc::new(setup_model(model));

    let mut clipboard = Clipboard::new().unwrap();
    out::preamble_cli(&shortcut, args.hold_duration);

    loop {
        // Spawn a thread to listen for the shortcut key being pressed. Wait for recv
        let pressed_handle = keys::listen_for_start(&shortcut, args.hold_duration);
        pressed_handle.join().unwrap().unwrap();

        // Start the capture thread
        let (capture_rx, stop_signal, capture_handle) = capture::start_capture_thread();
        // Start the transcribe thread
        let (transcribe_tx, transcribe_handle) =
            transcribe::start_transcribe_thread(capture_rx, Arc::clone(&whisper_model));

        let release_handle = keys::start_key_release_thread(&shortcut);
        release_handle.join().unwrap().unwrap();
        // Send stop signal to capture thread
        {
            let mut lock = stop_signal.lock().unwrap();
            *lock = true;
        }
        // Capture thread will send captured audio data to transcribe thread
        // Wait for capture thread to finish
        capture_handle.join().unwrap().unwrap();

        let mut segments = Vec::new();

        for segment in transcribe_tx.iter() {
            println!("{}", segment);
            segments.push(segment);
        }
        if !segments.is_empty() {
            clipboard.set_text(segments.join("\n")).unwrap();
        }

        // Wait for transcribe thread
        transcribe_handle.join().unwrap().unwrap_or_else(|e| {
            eprintln!("Error: {}", e);
        });

        {
            let mut lock = stop_signal.lock().unwrap();
            *lock = false;
        }
    }
}
