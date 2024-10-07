use crate::meter::fft_meter::DEFAULT_N_BANDS;
use crate::meter::FftMeterDisplay;

pub struct DebugDisplay {
    n_bands: usize,
}

impl DebugDisplay {
    pub fn new(n_bands: usize) -> DebugDisplay {
        DebugDisplay { n_bands }
    }
}

impl Default for DebugDisplay {
    fn default() -> Self {
        DebugDisplay::new(DEFAULT_N_BANDS)
    }
}

impl FftMeterDisplay for DebugDisplay {
    fn display(&self, fft_bin_energies: Vec<usize>) {
        println!("{:?}", fft_bin_energies);
    }
    fn clear(&self) {
        // Do nothing
    }
}