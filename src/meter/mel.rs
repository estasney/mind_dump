pub struct MelFilterBank {
    filters: Vec<MelFilter>,
}

impl MelFilterBank {
    /// Triangular filters from 0 Hz to 8 kHz, or to the Nyquist rate if lower.
    pub fn new(n_mels: usize, fft_size: usize, sample_rate: u32) -> Self {
        let f_max = (sample_rate as f32 / 2.0).min(8000.0);
        let max_mel = Self::hertz_to_mel(f_max);

        // Mel points equally spaced from 0 Hz to f_max, as FFT bins.
        let bin_points: Vec<usize> = (0..=n_mels + 1)
            .map(|i| Self::mel_to_hertz(max_mel * i as f32 / (n_mels + 1) as f32))
            .map(|hz| ((hz * (fft_size as f32 + 1.0)) / sample_rate as f32).floor() as usize)
            .collect();

        let filters = bin_points
            .windows(3)
            .map(|points| {
                let (start_bin, center_bin, end_bin) = (points[0], points[1], points[2]);
                let mut weights = vec![0.0; fft_size / 2 + 1];
                for (weight, j) in weights[start_bin..center_bin].iter_mut().zip(start_bin..) {
                    *weight =
                        (j as f32 - start_bin as f32) / (center_bin as f32 - start_bin as f32);
                }
                for (weight, j) in weights[center_bin..end_bin].iter_mut().zip(center_bin..) {
                    *weight = (end_bin as f32 - j as f32) / (end_bin as f32 - center_bin as f32);
                }
                MelFilter {
                    weights,
                    range: (start_bin, end_bin),
                }
            })
            .collect();
        Self { filters }
    }

    fn hertz_to_mel(hz: f32) -> f32 {
        2595.0 * (1.0 + hz / 700.0).log10()
    }

    fn mel_to_hertz(mel: f32) -> f32 {
        700.0 * (10.0f32.powf(mel / 2595.0) - 1.0)
    }

    /// Weighted power sum of each filter.
    pub fn apply(&self, power: &[f32]) -> Vec<f32> {
        self.filters
            .iter()
            .map(|filter| {
                let (start, end) = filter.range;
                power[start..end]
                    .iter()
                    .zip(&filter.weights[start..end])
                    .map(|(power, weight)| power * weight)
                    .sum()
            })
            .collect()
    }
}

type BinRange = (usize, usize);
struct MelFilter {
    weights: Vec<f32>,
    range: BinRange, // [start, end) bin indices
}
