use crossterm::{queue, style::{
    Attribute, Color, SetForegroundColor
}, terminal::{Clear, ClearType}, ExecutableCommand, QueueableCommand};

use device_query::Keycode;
use std::time::Duration;
use std::io::{Result, Write, stdout};

use crossterm::cursor::{MoveDown, MoveRight, MoveTo, MoveToColumn, RestorePosition, SavePosition};
use crossterm::style::{Print, PrintStyledContent};

const METER_WIDTH: usize = 50;
const METER_HEIGHT: usize = 8;
const NUM_BANDS: usize = 7;
const BAR_CHARS: [char; 9] = [' ', '▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'];

pub struct Meter {
    levels: [f32; NUM_BANDS],
    has_printed: bool,
}

impl Meter {
    pub fn new() -> Self {
        Meter {
            levels: [0.0; NUM_BANDS],
            has_printed: false,
        }
    }

    pub fn update(&mut self, levels: &[f32]) {
        for (i, &level) in levels.iter().enumerate() {
            if i < NUM_BANDS {
                self.levels[i] = level.clamp(0.0, 1.0);
            }
        }
    }

    fn display(&self) {
        let mut stdout = stdout();
        stdout.execute(Clear(ClearType::CurrentLine)).unwrap().execute(MoveToColumn(0)).unwrap();
        
        queue!(stdout, SavePosition).unwrap();


        // Display frequency labels
        for i in 0..NUM_BANDS {
            // write!(stdout, "{:5} ", 100 * 2_usize.pow(i as u32)).unwrap();
            queue!(stdout, Print(format!("{:5} ", 100 * 2_usize.pow(i as u32)))).unwrap();
        }
        // writeln!(stdout, "Hz").unwrap();
        queue!(stdout, Print("Hz")).unwrap();
        stdout.flush().unwrap();
        queue!(stdout, MoveDown(1)).unwrap();
        
        for row in (0..METER_HEIGHT).rev() {
            queue!(stdout, MoveTo(0, row as u16)).unwrap();
            for &level in &self.levels {
                let char_index = ((level * METER_HEIGHT as f32).round() as usize)
                    .saturating_sub(row)
                    .min(BAR_CHARS.len() - 1);
                
                let color = match char_index {
                    0 => Color::DarkGrey,
                    1..=3 => Color::Green,
                    4..=6 => Color::Yellow,
                    _ => Color::Red,
                };
                let char = BAR_CHARS[char_index];
                queue!(stdout, SetForegroundColor(color), Print(char), SetForegroundColor(Color::Reset), MoveRight(1)).unwrap();
            }
        }
        
        queue!(stdout, RestorePosition).unwrap();
        
        stdout.flush().unwrap();
        
        
        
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
