use crate::meter::mel::MelFilterBank;
use rustfft::num_complex::Complex;
use rustfft::{Fft, FftPlanner};
use std::f32::consts::TAU;
use std::sync::Arc;

pub const DEFAULT_N_BANDS: usize = 8;

pub struct FftMeter {
    fft: Arc<dyn Fft<f32>>,
    window: Vec<f32>,
    filters: MelFilterBank,
    recent: Vec<f32>,
    has_new_samples: bool,
    levels: Vec<f32>,
}

impl FftMeter {
    pub fn new(sample_rate: u32) -> Self {
        let fft_size = 512;
        let window = (0..fft_size)
            .map(|i| 0.5 - 0.5 * (TAU * i as f32 / fft_size as f32).cos())
            .collect();
        FftMeter {
            fft: FftPlanner::new().plan_fft_forward(fft_size),
            window,
            filters: MelFilterBank::new(DEFAULT_N_BANDS, fft_size, sample_rate),
            recent: Vec::with_capacity(fft_size),
            has_new_samples: false,
            levels: vec![0.0; DEFAULT_N_BANDS],
        }
    }

    pub fn add_samples(&mut self, samples: &[f32]) {
        self.recent.extend_from_slice(samples);
        let excess = self.recent.len().saturating_sub(self.window.len());
        self.recent.drain(..excess);
        self.has_new_samples |= !samples.is_empty();
    }

    /// Band levels from 0 to 1. The scale is fixed: -70 dB is 0 and -20 dB is 1,
    /// where 0 dB is a full-scale sine.
    pub fn levels(&mut self) -> Vec<f32> {
        let (floor_db, ceiling_db) = (-70.0, -20.0);
        if self.has_new_samples && self.recent.len() == self.window.len() {
            let mut spectrum: Vec<Complex<f32>> = self
                .recent
                .iter()
                .zip(&self.window)
                .map(|(sample, weight)| Complex::new(sample * weight, 0.0))
                .collect();
            self.fft.process(&mut spectrum);
            let full_scale = (self.window.iter().sum::<f32>() / 2.0).powi(2);
            let power: Vec<f32> = spectrum
                .iter()
                .map(|bin| bin.norm_sqr() / full_scale)
                .collect();
            self.levels = self
                .filters
                .apply(&power)
                .iter()
                .map(|&energy| {
                    ((10.0 * energy.log10() - floor_db) / (ceiling_db - floor_db)).clamp(0.0, 1.0)
                })
                .collect();
            self.has_new_samples = false;
        }
        self.levels.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sine(sample_rate: u32, hz: f32, amplitude: f32) -> Vec<f32> {
        (0..sample_rate / 10)
            .map(|i| amplitude * (TAU * hz * i as f32 / sample_rate as f32).sin())
            .collect()
    }

    fn levels_of(samples: &[f32], sample_rate: u32) -> Vec<f32> {
        let mut meter = FftMeter::new(sample_rate);
        meter.add_samples(samples);
        meter.levels()
    }

    #[test]
    fn quiet_noise_shows_no_bars() {
        let noise: Vec<f32> = (0..4800u32)
            .map(|i| (i.wrapping_mul(2654435761) as f32 / u32::MAX as f32 - 0.5) * 1e-4)
            .collect();
        assert!(levels_of(&noise, 48000).iter().all(|&level| level == 0.0));
    }

    #[test]
    fn digital_silence_shows_no_bars() {
        assert!(levels_of(&[0.0; 4800], 48000)
            .iter()
            .all(|&level| level == 0.0));
    }

    #[test]
    fn tone_lights_the_same_band_at_any_sample_rate() {
        let loudest_band = |sample_rate| {
            let levels = levels_of(&sine(sample_rate, 1000.0, 0.1), sample_rate);
            let band = (0..levels.len())
                .max_by(|&a, &b| levels[a].total_cmp(&levels[b]))
                .unwrap();
            (band, levels[band])
        };
        let (band_16k, level_16k) = loudest_band(16000);
        let (band_48k, level_48k) = loudest_band(48000);
        assert_eq!(band_16k, band_48k);
        assert!(level_16k > 0.5 && level_48k > 0.5);
    }

    #[test]
    fn levels_hold_between_updates() {
        let mut meter = FftMeter::new(16000);
        meter.add_samples(&sine(16000, 1000.0, 0.1));
        let first = meter.levels();
        assert_eq!(first.len(), DEFAULT_N_BANDS);
        assert_eq!(meter.levels(), first);
    }
}
