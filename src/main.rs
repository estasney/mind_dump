use arboard::Clipboard;
use arg_parser::Args;
use clap::Parser;
use std::fs;
use std::sync::{Arc, Mutex};
use whisper_rs::install_whisper_log_trampoline;
use crate::meter::{CliDisplay, FftMeter, FftMeterDisplay};
use crate::model::{Model, WhisperModel, MODELDIR};

mod capture;

mod arg_parser;

mod keys;
mod meter;

mod gui;
mod model;
mod out;
mod transcribe;

pub const APP_NAME: &str = "mind_dump";

fn setup_model(model: Model) -> WhisperModel {
    // Silences the whisper.cpp logs
    install_whisper_log_trampoline();
    let model_dir = MODELDIR.as_path();
    fs::create_dir_all(model_dir).expect("Failed to create model directory");
    WhisperModel::with_model(model).load()
}

fn run_cli(args: Args) {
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
        let meter = Arc::new(Mutex::new(FftMeter::default()));
        let meter_clone = Arc::clone(&meter);
        let meter_callback = move |samples: &[f32]| {
            meter_clone.lock().unwrap().add_samples(samples);
        };
        
        let display = Arc::new(CliDisplay::default());
        let display_clone = Arc::clone(&display);
        
        let display_callback = move || {
            let display = Arc::clone(&display);
            let fft_result = {
                let mut meter_locked = meter.lock().unwrap();
                meter_locked.get_fft(display.n_bands)
            };
            display.display(fft_result);
        };
        
        let (capture_rx, stop_signal, capture_handle) = capture::start_capture_thread(meter_callback, display_callback);
        // Start the transcribe thread
        let (transcribe_rx, transcribe_handle) =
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
        display_clone.clear();

        clipboard.clear().unwrap();

        for segment in transcribe_rx.iter() {
            println!("{}", segment);
            let prev = {
                clipboard.get_text().unwrap_or_else(|_e| {
                    String::new()
                })
            };
            clipboard.set_text(&format!("{}{}", prev, segment)).unwrap();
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



#[cfg(feature = "gui")]
fn run_gui(_args: Args) -> eframe::Result {
    install_whisper_log_trampoline();
    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([370.0, 600.0])
            .with_min_inner_size([250.0, 400.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Mind Dump",
        native_options,
        Box::new(|cc| Ok(Box::new(gui::MindDumpApp::new(cc)))),
    )
}

#[cfg(feature = "gui")]
fn main() {
    let args = Args::parse();
    if args.gui {
        run_gui(args).expect("Failed to run GUI");
    } else {
        run_cli(args);
    }
}

#[cfg(not(feature = "gui"))]
fn main() {
    let args = Args::parse();
    run_cli(args);
}
