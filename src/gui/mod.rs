mod transcript;
mod app;
mod model_combo;

use crate::capture::InputChoice;
use crate::{capture, model, transcribe};

use crate::meter::{FftMeter, GuiDisplay, DEFAULT_N_BANDS};
use crate::model::{ModelFile, Transcriber};
use eframe::epaint::FontFamily;
use egui::{
    Color32, FontData, FontDefinitions
    ,
};
use include_dir::{include_dir, Dir};
use std::io;
use std::sync::{mpsc, Arc, Mutex};
use std::thread::{self, JoinHandle};
use transcript::Transcription;

const DL_CHAR: &'static str = " ⤓";
const CLIPBOARD_CHAR: &'static str = "📋";
const CHECK_CHAR: &'static str = "✅";
const GREEN: Color32 = Color32::from_rgb(110, 255, 110);


pub(crate) struct MindDumpApp {
    model_file_index: usize,
    model_files: Vec<ModelFile>,
    transcriptions: Vec<Transcription>,
    is_recording: bool,
    transcriber: Option<Arc<Transcriber>>,
    model_error: Option<String>,
    loading: Option<JoinHandle<io::Result<Transcriber>>>,
    input: InputChoice,
    input_names: Vec<String>,
    recording_error: Option<String>,
    stop_signal: Option<Arc<Mutex<bool>>>,
    capture_handle: Option<JoinHandle<()>>,
    transcribe_handle: Option<std::thread::JoinHandle<std::io::Result<()>>>,
    transcribe_rx: Option<mpsc::Receiver<String>>,
    n_bands: usize,
    bands: Arc<Mutex<Vec<usize>>>,
    fft_display: GuiDisplay,
}

#[cfg(feature = "gui")]
static ASSETS_DIR: Dir = include_dir!("$CARGO_MANIFEST_DIR/assets");

impl MindDumpApp {
    pub fn new(cc: &eframe::CreationContext<'_>, input: InputChoice) -> Self {
        let mut fonts = FontDefinitions::default();
        let roboto_font = ASSETS_DIR
            .get_file("fonts/Inter_18pt-Thin.ttf")
            .expect("Failed to load font");

        fonts.font_data.insert(
            "Inter".to_owned(),
            FontData::from_owned(roboto_font.contents().to_vec()),
        );
        fonts
            .families
            .get_mut(&FontFamily::Proportional)
            .unwrap()
            .insert(0, "Inter".to_owned());
        cc.egui_ctx.set_fonts(fonts);
        MindDumpApp::with_input(input)
    }

    fn model_file(&self) -> &ModelFile {
        &self.model_files[self.model_file_index]
    }
    
    fn start_recording(&mut self) {
        self.recording_error = None;
        if let Some(transcriber) = &self.transcriber {
            let meter = Arc::new(Mutex::new(FftMeter::default()));
            let meter_clone = Arc::clone(&meter);
            let meter_callback = move |samples: &[f32]| {
                meter_clone.lock().unwrap().add_samples(samples);
            };
            let n_bands = self.n_bands;
            let bands_clone = Arc::clone(&self.bands);
            let display_callback = move || {
                let meter = Arc::clone(&meter);
                let fft_result = {
                    let mut meter_locked = meter.lock().unwrap();
                    meter_locked.get_fft(n_bands)
                };
                let mut bands_locked = bands_clone.lock().unwrap();
                *bands_locked = fft_result;
            };
            let (capture_rx, stop_signal, capture_handle) =
                match capture::start_capture_thread(&self.input, meter_callback, display_callback) {
                    Ok(capture) => capture,
                    Err(error) => {
                        self.recording_error = Some(error.to_string());
                        return;
                    }
                };
            self.is_recording = true;
            self.stop_signal = Some(stop_signal);
            self.capture_handle = Some(capture_handle);
            let (transcribe_rx, transcribe_handle) =
                transcribe::start_transcribe_thread(capture_rx, Arc::clone(transcriber));
            self.transcribe_handle = Some(transcribe_handle);
            self.transcribe_rx = Some(transcribe_rx);
        }
    }

    fn start_loading(&mut self) {
        let model = self.model_file().model;
        self.loading = Some(thread::spawn(move || Transcriber::load(model)));
    }

    fn finish_loading(&mut self) {
        let Some(loading) = self.loading.take_if(|loading| loading.is_finished()) else {
            return;
        };
        match loading.join() {
            Ok(Ok(transcriber)) => {
                self.transcriber = Some(Arc::new(transcriber));
                self.model_files[self.model_file_index].set_downloaded(true);
            }
            Ok(Err(error)) => self.model_error = Some(error.to_string()),
            Err(_) => self.model_error = Some("Model loading stopped.".to_string()),
        }
    }

    fn stop_recording(&mut self) {
        if !self.is_recording {
            return;
        }
        self.is_recording = false;
        {
            let mut lock = self.stop_signal.as_ref().unwrap().lock().unwrap();
            *lock = true;
        }
        // Capture thread will send captured audio to transcribe thread
        let capture_handle = self.capture_handle.take().unwrap();
        // Wait for capture thread to finish
        if capture_handle.join().is_err() {
            self.recording_error = Some("The microphone thread stopped.".to_string());
        }
        for segment in self.transcribe_rx.take().unwrap().iter() {
            self.transcriptions.push(Transcription {
                text: segment,
                index: self.transcriptions.len(),
                last_copied: None,
            });
        }
        // Wait for transcribe thread
        let transcribe_handle = self.transcribe_handle.take().unwrap();
        if let Ok(Err(error)) = transcribe_handle.join() {
            self.recording_error = Some(error.to_string());
        }
        {
            let mut lock = self.stop_signal.as_ref().unwrap().lock().unwrap();
            *lock = false;
        }
    }

    pub fn set_model_file(&mut self, index: usize) {
        self.model_file_index = index;
        self.transcriber = None;
        if self.model_file().downloaded {
            self.start_loading();
        }
    }
}

impl MindDumpApp {
    fn with_input(input: InputChoice) -> Self {
        let (input_names, recording_error) = match capture::input_device_names() {
            Ok(names) => (names, None),
            Err(error) => (Vec::new(), Some(error.to_string())),
        };
        let mut app = Self {
            input,
            input_names,
            recording_error,
            model_file_index: 0,
            model_files: model::scan_model_files(),
            transcriber: None,
            model_error: None,
            loading: None,
            transcriptions: Vec::new(),
            is_recording: false,
            stop_signal: None,
            capture_handle: None,
            transcribe_handle: None,
            transcribe_rx: None,
            n_bands: DEFAULT_N_BANDS,
            bands: Arc::new(Mutex::new(vec![0; DEFAULT_N_BANDS])),
            fft_display: GuiDisplay::default(),
        };
        app.set_model_file(0);
        app
    }
}


