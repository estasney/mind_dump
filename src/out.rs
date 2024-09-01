use crossterm::{queue, style::{
    Attribute, Color, SetForegroundColor
}, terminal::{Clear, ClearType}, ExecutableCommand};

use device_query::Keycode;
use std::io::{stdout, Write};
use std::time::Duration;

use crossterm::cursor::{MoveToColumn, RestorePosition, SavePosition};
use crossterm::style::Print;
use rand::prelude::*;

const NUM_BANDS: usize = 7;
const BAR_CHARS: [char; 9] = [' ', '▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'];

pub struct Meter {
    levels: [usize; NUM_BANDS],

}

impl Meter {
    pub fn new() -> Self {
        let levels = {
            let mut levels = [0; NUM_BANDS];
            let mut rng = thread_rng();
            for level in levels.iter_mut() {
                *level = rng.gen_range(0..BAR_CHARS.len());
            }
            levels
        };
        Self { levels }
    }

    pub fn update(&mut self) {
        self.levels.rotate_right(1);
        self.display();
    }

    fn display(&self) {
        let mut stdout = stdout();
        stdout.execute(Clear(ClearType::CurrentLine)).unwrap().execute(MoveToColumn(0)).unwrap();
        
        queue!(stdout, SavePosition).unwrap();

        for i in 0..NUM_BANDS {
            let level = self.levels[i];
            let bar_char = BAR_CHARS[level];
            queue!(stdout, Print(bar_char)).unwrap();
        }

        stdout.flush().unwrap();
        stdout.execute(RestorePosition).unwrap();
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
