use device_query::Keycode;
use std::time::Duration;
use crossterm::{cursor};
use crossterm::style::{Attribute, Color, SetForegroundColor};
use crossterm::terminal::{Clear, ClearType};

pub fn preamble_cli(shortcut: &Vec<Keycode>, hold_duration: Duration) {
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

pub fn print_transcribing() {
    println!(
        "{}{}Transcribing audio",
        cursor::MoveUp(1),
        Clear(ClearType::CurrentLine)
    );
}