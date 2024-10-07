pub struct MelFilterBankParams {
    n_mels: usize,
    f_min: usize,
    f_max: usize,
    sample_rate: usize,
    pub(crate) fft_size: usize,
}

impl MelFilterBankParams {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn n_mels(mut self, n_mels: usize) -> Self {
        self.n_mels = n_mels;
        self
    }

    pub fn f_min(mut self, f_min: usize) -> Self {
        self.f_min = f_min;
        self
    }

    pub fn f_max(mut self, f_max: usize) -> Self {
        self.f_max = f_max;
        self
    }

    pub fn fft_size(mut self, fft_size: usize) -> Self {
        self.fft_size = fft_size;
        self
    }

    pub fn sample_rate(mut self, sample_rate: usize) -> Self {
        self.sample_rate = sample_rate;
        self.f_max = sample_rate / 2;
        self
    }
}

impl Default for MelFilterBankParams {
    fn default() -> Self {
        Self {
            n_mels: 8,
            f_min: 0,
            f_max: 8000,
            sample_rate: 16000,
            fft_size: 512,
        }
    }
}
pub struct MelFilterBank {
    filters: Vec<MelFilter>,
}

impl MelFilterBank {
    // Constructor to initialize the Mel filter bank
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_params(params: &MelFilterBankParams) -> Self {
        let filters = MelFilterBank::create_mel_filter_bank(
            params.n_mels,
            params.fft_size,
            params.sample_rate,
            params.f_min,
            params.f_max,
        );
        Self { filters }
    }

    // Function to create the Mel filter bank
    fn create_mel_filter_bank(
        n_mels: usize,
        fft_size: usize,
        sample_rate: usize,
        f_min: usize,
        f_max: usize,
    ) -> Vec<MelFilter> {
        let mut filters = Vec::with_capacity(n_mels);

        // Convert the lowest and highest frequencies to the Mel scale
        let min_mel = Self::hertz_to_mel(f_min as f32);
        let max_mel = Self::hertz_to_mel(f_max as f32);

        // Calculate the Mel scale points equally spaced between the min and max Mel
        let mel_points: Vec<f32> = (0..=n_mels + 1)
            .map(|i| min_mel + (max_mel - min_mel) * i as f32 / (n_mels + 1) as f32)
            .collect();

        // Convert Mel scale points back to Hertz
        let hz_points: Vec<f32> = mel_points
            .iter()
            .map(|&mel| Self::mel_to_hertz(mel))
            .collect();

        // Convert Hertz to FFT bin numbers
        let bin_points: Vec<usize> = hz_points
            .iter()
            .map(|&hz| ((hz * (fft_size as f32 + 1.0)) / sample_rate as f32).floor() as usize)
            .collect();

        // Create each triangular filter
        for i in 1..=n_mels {
            let start_bin = bin_points[i - 1];
            let center_bin = bin_points[i];
            let end_bin = bin_points[i + 1];

            // let mut weights = vec![0.0; fft_size / 2 + 1];
            let mut weights = vec![0.0; fft_size / 2 + 1];

            for j in start_bin..center_bin {
                weights[j] = (j as f32 - start_bin as f32) / (center_bin as f32 - start_bin as f32);
            }
            for j in center_bin..end_bin {
                weights[j] = (end_bin as f32 - j as f32) / (end_bin as f32 - center_bin as f32);
            }

            filters.push(MelFilter {
                weights,
                range: (start_bin, end_bin),
            });
        }

        filters
    }
    fn hertz_to_mel(hz: f32) -> f32 {
        2595.0 * (1.0 + hz / 700.0).log10()
    }

    fn mel_to_hertz(mel: f32) -> f32 {
        700.0 * (10.0f32.powf(mel / 2595.0) - 1.0)
    }

    pub fn apply(&self, fft: &[f32]) -> Vec<f32> {
        let mut result = vec![0.0; self.filters.len()];

        for (bin, filter) in self.filters.iter().enumerate() {
            let mut sum = 0.0;
            // Each bin will work across multiple indices of the FFT output
            let (start, end) = filter.range;
            for idx in start..end {
                sum += fft[idx] * filter.weights[idx];
            }
            result[bin] = sum.log10();
        }
        result
    }

    pub fn map_to_range(
        &self,
        mel_result: &[f32],
        range_start: usize,
        range_end: usize,
    ) -> Vec<usize> {
        let min_val = mel_result
            .iter()
            .min_by(|a, b| a.partial_cmp(b).unwrap())
            .unwrap();
        let max_val = mel_result
            .iter()
            .max_by(|a, b| a.partial_cmp(b).unwrap())
            .unwrap();
        mel_result
            .iter()
            .map(|val| {
                let scaled = (val - min_val) / (max_val - min_val);
                let range = range_end - range_start;
                (scaled * range as f32 + range_start as f32) as usize
            })
            .collect()
    }
}

impl Default for MelFilterBank {
    fn default() -> Self {
        let params = MelFilterBankParams::new();
        let filters = MelFilterBank::create_mel_filter_bank(
            params.n_mels,
            params.fft_size,
            params.sample_rate,
            params.f_min,
            params.f_max,
        );
        Self { filters }
    }
}

// Define the MelFilter struct to represent a single Mel filter

type BinRange = (usize, usize);
struct MelFilter {
    weights: Vec<f32>, // Coefficients for this filter
    range: BinRange,   // [start, end) bin indices for this filter
}

impl MelFilter {
    // Constructor to create a single Mel filter
    fn new(weights: Vec<f32>, range: BinRange) -> Self {
        Self { weights, range }
    }
}
