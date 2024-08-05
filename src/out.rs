use device_query::Keycode;
use std::time::Duration;
use termion::color;

pub fn preamble_cli(shortcut: Vec<Keycode>, hold_duration: Duration) {
    print!(
        "Press and hold {}{}{:?}{}",
        termion::style::Bold,
        termion::color::Fg(color::Green),
        shortcut
            .iter()
            .map(|key| key.to_string())
            .collect::<Vec<String>>()
            .join(" + "),
        termion::style::Reset
    );

    if hold_duration.as_millis() > 0 {
        println!(
            " for at least {}{}ms{}",
            termion::style::Bold,
            hold_duration.as_millis(),
            termion::style::Reset
        );
    } else {
        println!(" to start recording audio");
    }
}

pub fn print_transcribing() {
    println!(
        "{}{}Transcribing audio",
        termion::cursor::Up(1),
        termion::clear::CurrentLine
    );
}