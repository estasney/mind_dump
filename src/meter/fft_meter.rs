use crate::meter::mel::{MelFilterBank, MelFilterBankParams};
use rustfft::num_complex::Complex;
use rustfft::{Fft, FftPlanner};
use std::sync::{Arc, Mutex};

pub const DEFAULT_N_BANDS: usize = 8;

const BUFFER_TOLERANCE: usize = 4;

pub struct FftMeter {
    fft: Arc<dyn Fft<f32>>,
    fft_size: usize,
    sample_buffer: Mutex<Vec<f32>>,
    filters: MelFilterBank,
    cached_norms: Vec<f32>,
    cache_valid: bool,
}

impl FftMeter {
    pub fn new(config: &MelFilterBankParams) -> Self {
        let mut planner = FftPlanner::new();
        let fft = planner.plan_fft_forward(config.fft_size);
        let sample_buffer = Mutex::new(Vec::new());
        let filters = MelFilterBank::with_params(config);

        FftMeter {
            fft,
            fft_size: config.fft_size,
            sample_buffer,
            filters,
            cached_norms: Vec::new(),
            cache_valid: false,
        }
    }
    pub fn add_samples(&mut self, samples: &[f32]) {
        if samples.is_empty() {
            return;
        }
        self.sample_buffer
            .lock()
            .unwrap()
            .extend_from_slice(samples);
        self.cache_valid = false;
        let current_buffer_len = self.sample_buffer.lock().unwrap().len();
        if current_buffer_len > self.fft_size * BUFFER_TOLERANCE {
            self.sample_buffer
                .lock()
                .unwrap()
                .drain(..current_buffer_len - self.fft_size);
        }
    }
    pub fn get_fft(&mut self, n_bands: usize) -> Vec<usize> {
        // Check that we have at least FFT_SIZE samples
        let mut input = {
            let mut buffer_locked = self.sample_buffer.lock().unwrap();
            if buffer_locked.len() < self.fft_size {
                // Check if we can use a cached result
                if self.cache_valid {
                    return self
                        .filters
                        .map_to_range(&self.cached_norms, 0, n_bands - 1);
                }
                return vec![0; n_bands];
            }
            let input: Vec<Complex<f32>> = buffer_locked
                .drain(..self.fft_size)
                .map(|x| Complex { re: x, im: 0.0 })
                .collect();
            input
        };
        self.fft.process(&mut input);
        let norms: Vec<f32> = input.iter().map(|x| x.norm_sqr()).collect();
        self.cached_norms = norms.clone();
        self.cache_valid = true;
        let mel_result = self.filters.apply(&norms);
        self.filters.map_to_range(&mel_result, 0, n_bands - 1)
    }
}

impl Default for FftMeter {
    fn default() -> Self {
        FftMeter::new(&MelFilterBankParams::default())
    }
}
