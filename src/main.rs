use arboard::Clipboard;
use arg_parser::Args;
use clap::Parser;
use dirs::data_local_dir;

use std::path::PathBuf;
use std::sync::{mpsc, Arc, Mutex};
use std::time::Duration;
use std::{fs, thread};
use std::io::{stdout, Write};
use termion::color;

use whisper_rs::install_whisper_log_trampoline;

mod capture;
mod transcribe;

mod arg_parser;
mod keys;
mod model;

pub const APP_NAME: &str = "mind_dump";
pub const MODELS_FOLDER: &str = "models";

fn main() {
    // Silences the whisper-rs logs
    install_whisper_log_trampoline();
    let args = Args::parse();
    let shortcut = args.shortcut;

    let mut key_monitor = keys::KeyHandler::new(shortcut.clone(), args.hold_duration);
    let model_dir: PathBuf = [
        data_local_dir().unwrap().as_path(),
        APP_NAME.as_ref(),
        MODELS_FOLDER.as_ref(),
    ]
    .iter()
    .collect();
    fs::create_dir_all(model_dir).expect("Failed to create model directory");
    let mut whisper_model = model::WhisperModel::new(args.model);
    whisper_model.load();

    let (tx, rx) = mpsc::channel();
    let captured_audio = Arc::new(Mutex::new(Vec::new()));
    let stop_recording = Arc::new(Mutex::new(false));
    let mut clipboard = Clipboard::new().unwrap();
    let mut active = false;
    let mut handle: Option<thread::JoinHandle<()>> = None;
    print!(
        "Press and hold {}{}{:?}{}",
        termion::style::Bold,
        termion::color::Fg(color::Green),
        shortcut
            .iter()
            .map(|key| key.to_string())
            .collect::<Vec<String>>()
            .join(" + "),
        termion::style::Reset
    );

    if args.hold_duration.as_millis() > 0 {
        println!(" for at least {}{}ms{}", termion::style::Bold, args.hold_duration.as_millis(), termion::style::Reset);
    } else {
        println!(" to start recording audio");
    }

    loop {
        let key_pressed = &key_monitor.key_tick();

        match (active, key_pressed) {
            (true, false) => {
                handle.take();
                println!("{}{}Transcribing audio",termion::cursor::Up(1), termion::clear::CurrentLine);
                let transcription =
                    transcribe::transcribe_audio(captured_audio.clone(), &whisper_model);
                captured_audio.lock().unwrap().clear();
                active = false;
                if transcription.is_some() {
                    clipboard.set_text(&transcription.unwrap()).unwrap();
                }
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
            stdout().flush().unwrap();
            print!("Recording audio.");
            while key_monitor.key_tick() == true {
                // Wait for the key to be released
                thread::sleep(Duration::from_millis(100));
                print!(".");
                stdout().flush().unwrap();

            }
            println!();
            *stop_recording_copy.lock().unwrap() = true;
            // Key released after being held
            // Wait for the audio capture thread to finish
            rx.recv().unwrap();
            *stop_recording_copy.lock().unwrap() = false;
        }
        thread::sleep(Duration::from_millis(100));
    }
}
