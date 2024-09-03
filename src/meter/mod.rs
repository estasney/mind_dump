mod mel;

use rustfft::{Fft, FftPlanner};
use std::sync::{Arc, Mutex};

use crate::meter::mel::{MelFilterBank, MelFilterBankParams};
use crossterm::cursor::{Hide, MoveToColumn, RestorePosition, SavePosition};
use crossterm::queue;
use crossterm::style::Print;
use crossterm::terminal::{Clear, ClearType};
use rustfft::num_complex::Complex;
use std::io::{stdout, Write};

pub const FFT_SIZE: usize = 512;
pub const NUM_BANDS: usize = 8;
const BAR_CHARS: [char; NUM_BANDS] = [' ', '▁', '▂', '▃', '▄', '▅', '▆', '▇'];

pub struct Meter {
    fft: Arc<dyn Fft<f32>>,
    sample_buffer: Mutex<Vec<f32>>,
    filters: MelFilterBank,
    fft_valid: bool, // Whether the FFT calculated matches the current sample buffer
    energies: Vec<char>,
}

impl Meter {
    pub fn with_sample_rate(sample_rate: f32) -> Self {
        let mut planner = FftPlanner::new();
        let fft = planner.plan_fft_forward(FFT_SIZE);
        let sample_buffer = Mutex::new(Vec::new());
        let mel_params = MelFilterBankParams::new()
            .sample_rate(sample_rate as usize)
            .fft_size(FFT_SIZE);
        let filters = MelFilterBank::with_params(mel_params);
        Meter {
            fft,
            sample_buffer,
            filters,
            fft_valid: false,
            energies: vec![' '; NUM_BANDS],
        }
    }

    pub fn add_samples(&mut self, samples: &[f32]) {
        self.sample_buffer
            .lock()
            .unwrap()
            .extend_from_slice(samples);
        self.fft_valid = false;
    }

    pub fn update(&mut self) -> &Self {
        if !self.fft_valid {
            self.get_fft();
        }
        self
    }
    pub fn display(&self) {
        let mut stdout = stdout();
        queue!(stdout, Hide).unwrap();
        queue!(stdout, Clear(ClearType::CurrentLine)).unwrap();
        queue!(stdout, MoveToColumn(0)).unwrap();
        queue!(stdout, SavePosition).unwrap();

        for char in self.energies.iter() {
            queue!(stdout, Print(*char)).unwrap();
        }
        queue!(stdout, RestorePosition).unwrap();
        stdout.flush().unwrap();
    }

    pub fn clear_output(&self) {
        let mut stdout = stdout();
        queue!(stdout, Clear(ClearType::CurrentLine)).unwrap();
        queue!(stdout, MoveToColumn(0)).unwrap();
        stdout.flush().unwrap();
    }

    fn get_fft(&mut self) {
        // Check that we have at least FFT_SIZE samples
        let mut input = {
            let mut buffer_locked = self.sample_buffer.lock().unwrap();
            if buffer_locked.len() < FFT_SIZE {
                self.fft_valid = false;
                return;
            }
            let input: Vec<Complex<f32>> = buffer_locked
                .drain(..FFT_SIZE)
                .map(|x| Complex { re: x, im: 0.0 })
                .collect();
            input
        };
        self.fft.process(&mut input);
        let norms: Vec<f32> = input.iter().map(|x| x.norm_sqr()).collect();
        let mel_result = self.filters.apply(&norms);
        let bin_values = self
            .filters
            .map_to_range(&mel_result, 0, BAR_CHARS.len() - 1);

        let mut energy_chars = vec![' '; NUM_BANDS];
        for (i, &bin) in bin_values.iter().enumerate() {
            energy_chars[i] = BAR_CHARS[bin];
        }
        self.energies = energy_chars;
    }
}

impl Default for Meter {
    fn default() -> Self {
        Meter::with_sample_rate(16000.0)
    }
}
