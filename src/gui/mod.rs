mod transcript;
mod app;
mod model_combo;

use crate::{capture, model, transcribe};

use crate::meter::{FftMeter, GuiDisplay, DEFAULT_N_BANDS};
use crate::model::{ModelFile, WhisperModel};
use eframe::epaint::FontFamily;
use egui::{
    Color32, FontData, FontDefinitions
    ,
};
use include_dir::{include_dir, Dir};
use std::sync::{mpsc, Arc, Mutex};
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
    whisper_model: Option<Arc<WhisperModel>>,
    capture_rx: Option<mpsc::Receiver<Vec<f32>>>,
    stop_signal: Option<Arc<Mutex<bool>>>,
    capture_handle: Option<std::thread::JoinHandle<std::io::Result<()>>>,
    transcribe_handle: Option<std::thread::JoinHandle<std::io::Result<()>>>,
    transcribe_rx: Option<mpsc::Receiver<String>>,
    n_bands: usize,
    bands: Arc<Mutex<Vec<usize>>>,
    fft_display: GuiDisplay,
}

#[cfg(feature = "gui")]
static ASSETS_DIR: Dir = include_dir!("$CARGO_MANIFEST_DIR/assets");

impl MindDumpApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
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
        MindDumpApp::default()
    }

    fn model_file(&self) -> &ModelFile {
        &self.model_files[self.model_file_index]
    }
    
    fn start_recording(&mut self) {
        if let Some(whisper_model) = &self.whisper_model {
            self.is_recording = true;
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
                capture::start_capture_thread(meter_callback, display_callback);
            self.capture_rx = Some(capture_rx);
            self.stop_signal = Some(stop_signal);
            self.capture_handle = Some(capture_handle);
            let (transcribe_rx, transcribe_handle) = transcribe::start_transcribe_thread(
                self.capture_rx.take().unwrap(),
                Arc::clone(whisper_model),
            );
            self.transcribe_handle = Some(transcribe_handle);
            self.transcribe_rx = Some(transcribe_rx);
        } else {
            self.set_model_file(0);
            self.start_recording();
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
        capture_handle.join().unwrap().unwrap();
        for segment in self.transcribe_rx.take().unwrap().iter() {
            self.transcriptions.push(Transcription {
                text: segment,
                index: self.transcriptions.len(),
                last_copied: None,
            });
        }
        // Wait for transcribe thread
        let transcribe_handle = self.transcribe_handle.take().unwrap();
        transcribe_handle.join().unwrap().unwrap_or_else(|e| {
            eprintln!("Error: {}", e);
        });
        {
            let mut lock = self.stop_signal.as_ref().unwrap().lock().unwrap();
            *lock = false;
        }
    }

    pub fn set_model_file(&mut self, index: usize) {
        self.model_file_index = index;
        if self.model_file().downloaded {
            let whisper_model = WhisperModel::with_model(self.model_file().model.clone()).load();
            self.whisper_model = Some(Arc::new(whisper_model));
        }
    }
}

impl Default for MindDumpApp {
    fn default() -> Self {
        let model_files = model::scan_model_files();
        // Our whisper_model is None if no models have been downloaded
        // Otherwise, it is the first model in the list
        let whisper_model = model_files.first().and_then(|model_file| {
            if model_file.downloaded {
                Some(Arc::new(
                    WhisperModel::with_model(model_file.model.clone()).load(),
                ))
            } else {
                None
            }
        });
        Self {
            model_file_index: 0,
            model_files,
            whisper_model,
            transcriptions: Vec::new(),
            is_recording: false,
            stop_signal: None,
            capture_rx: None,
            capture_handle: None,
            transcribe_handle: None,
            transcribe_rx: None,
            n_bands: DEFAULT_N_BANDS,
            bands: Arc::new(Mutex::new(vec![0; DEFAULT_N_BANDS])),
            fft_display: GuiDisplay::default(),
        }
    }
}


