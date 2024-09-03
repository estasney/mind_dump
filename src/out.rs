use crossterm::style::{Attribute, Color, SetForegroundColor};
use device_query::Keycode;
use std::time::Duration;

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
