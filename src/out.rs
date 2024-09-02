use crossterm::{
    queue,
    style::{Attribute, Color, SetForegroundColor},
    terminal::{Clear, ClearType},
};
use device_query::Keycode;
use rustfft::{num_complex::Complex, Fft, FftPlanner};
use std::io::{stdout, Write};
use std::iter::once;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use crossterm::cursor::{Hide, MoveToColumn, RestorePosition, SavePosition};
use crossterm::style::Print;

pub const FFT_SIZE: usize = 512;

pub const NUM_BANDS: usize = 8;
pub const FREQ_BANDS: [f32; NUM_BANDS] =
    [100.0, 200.0, 400.0, 800.0, 1600.0, 3200.0, 6400.0, 8000.0];
const BAR_CHARS: [char; NUM_BANDS] = [' ', '▁', '▂', '▃', '▄', '▅', '▆', '▇'];

pub struct Meter {
    band_edges: Vec<usize>,
    fft: Arc<dyn Fft<f32>>,
    sample_buffer: Mutex<Vec<f32>>,
    energies: Vec<char>,
    fft_valid: bool, // Whether the FFT calculated matches the current sample buffer
}

impl Meter {
    pub fn with_sample_rate(sample_rate: f32) -> Self {
        let band_edges = Meter::calculate_band_edges(sample_rate);
        let mut planner = FftPlanner::new();
        let fft = planner.plan_fft_forward(FFT_SIZE);
        let sample_buffer = Mutex::new(Vec::new());
        Meter {
            band_edges,
            fft,
            sample_buffer,
            energies: vec!['▁'; NUM_BANDS],
            fft_valid: false,
        }
    }

    fn calculate_band_edges(sample_rate: f32) -> Vec<usize> {
        once(0)
            .chain(
                FREQ_BANDS
                    .iter()
                    .map(|&freq| (freq / (sample_rate / 2.0) * FFT_SIZE as f32) as usize),
            )
            .collect()
    }
    pub fn add_samples(&mut self, samples: &[f32]) {
        self.sample_buffer.lock().unwrap().extend_from_slice(samples);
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
        let all_binds: Vec<f32> = input.iter().map(|x| x.norm()).collect();
        let mut band_energies: Vec<f32> = vec![0.0; NUM_BANDS];
        for i in 0..NUM_BANDS {
            let start = self.band_edges[i];
            let end = self.band_edges[i + 1];
            band_energies[i] = all_binds[start..end].iter().sum::<f32>()
        }
        let mut indices: Vec<usize> = (0..band_energies.len()).collect();
        indices.sort_by(|&i, &j| band_energies[i].partial_cmp(&band_energies[j]).unwrap());
        let energy_chars = indices.iter().map(|&i| BAR_CHARS[i]).collect();
        self.energies = energy_chars;
        self.fft_valid = true;
    }
}

pub fn preamble_cli(shortcut: &[Keycode], hold_duration: Duration) {
    print!(
        "Press and hold {}{}{:?}{}{}",
        Attribute::Bold,
        SetForegroundColor(Color::Green),
        shortcut
            .iter()
            .map(|key| key.to_string())
            .collect::<Vec<String>>()
            .join(" + "),
        SetForegroundColor(Color::Reset),
        Attribute::Reset
    );

    if hold_duration.as_millis() > 0 {
        println!(
            " for at least {}{}ms{}",
            Attribute::Bold,
            hold_duration.as_millis(),
            Attribute::Reset
        );
    } else {
        println!(" to start recording audio");
    }
}
