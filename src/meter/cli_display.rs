use crate::meter::display::{FftMeterDisplay};
use crossterm::cursor::{Hide, MoveToColumn, RestorePosition, SavePosition};
use crossterm::queue;
use crossterm::style::Print;
use crossterm::terminal::{Clear, ClearType};
use std::io::stdout;
use std::io::Write;

pub const CLI_NUM_BANDS: usize = 8;

pub struct CliDisplay {
    pub n_bands: usize,
    bar_chars: Vec<char>,
}

impl CliDisplay {
    pub fn new(n_bands: usize, bar_char: &String) -> CliDisplay {
        let mut bar_chars = vec![' '; n_bands];
        for (i, c) in bar_char.chars().enumerate() {
            if i < n_bands {
                bar_chars[i] = c;
            }
        }
        CliDisplay { n_bands, bar_chars }
    }
}

impl Default for CliDisplay {
    fn default() -> Self {
        CliDisplay::new(CLI_NUM_BANDS, &String::from(" ▁▂▃▄▅▆▇"))
    }
}

impl FftMeterDisplay for CliDisplay {
    fn display(&self, fft_bin_energies: Vec<usize>) {
        let mut energy_chars = vec![' '; self.n_bands];
        for (i, &bin) in fft_bin_energies.iter().enumerate() {
            energy_chars[i] = self.bar_chars[bin];
        }
        let mut stdout = stdout();
        queue!(stdout, Hide).unwrap();
        queue!(stdout, Clear(ClearType::CurrentLine)).unwrap();
        queue!(stdout, MoveToColumn(0)).unwrap();
        queue!(stdout, SavePosition).unwrap();

        for char in energy_chars.iter() {
            queue!(stdout, Print(*char)).unwrap();
        }
        queue!(stdout, RestorePosition).unwrap();
        stdout.flush().unwrap();
    }
    fn clear(&self) {
        let mut stdout = stdout();
        queue!(stdout, Clear(ClearType::CurrentLine)).unwrap();
        queue!(stdout, MoveToColumn(0)).unwrap();
        stdout.flush().unwrap();
    }
}
