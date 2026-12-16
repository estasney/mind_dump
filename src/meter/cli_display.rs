use crate::meter::display::FftMeterDisplay;
use crossterm::cursor::{Hide, MoveToColumn, RestorePosition, SavePosition};
use crossterm::queue;
use crossterm::style::Print;
use crossterm::terminal::{Clear, ClearType};
use std::io::stdout;
use std::io::Write;

pub struct CliDisplay {
    bar_chars: Vec<char>,
}

impl Default for CliDisplay {
    fn default() -> Self {
        CliDisplay {
            bar_chars: " ▁▂▃▄▅▆▇".chars().collect(),
        }
    }
}

impl FftMeterDisplay for CliDisplay {
    fn display(&self, levels: Vec<f32>) {
        let top = (self.bar_chars.len() - 1) as f32;
        let mut stdout = stdout();
        queue!(stdout, Hide).unwrap();
        queue!(stdout, Clear(ClearType::CurrentLine)).unwrap();
        queue!(stdout, MoveToColumn(0)).unwrap();
        queue!(stdout, SavePosition).unwrap();
        for level in levels {
            let char = self.bar_chars[(level * top).round() as usize];
            queue!(stdout, Print(char)).unwrap();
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
