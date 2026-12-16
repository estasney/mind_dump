use clap::Parser;
use device_query::Keycode;
use std::str::FromStr;
use std::time::Duration;
use crate::model::Model;

#[derive(Parser, Debug)]
#[command()]
pub struct Args {
    /// Keyboard shortcut key to start recording audio
    #[arg(short, long, value_parser=parse_shortcut, default_value="F9")]
    pub shortcut: Vec<Keycode>,

    /// Which speech-to-text model to use for transcription. (e.g. 'parakeet-tdt-v2')
    #[arg(short, long, value_enum, default_value = "parakeet-tdt-v2")]
    pub model: Model,

    /// The duration (in ms) to hold the shortcut key(s) to start recording audio. (e.g. 200)
    #[arg(long, default_value = "200", value_parser=parse_duration)]
    pub hold_duration: Duration,

    /// Microphone to record from, as `--list-devices` shows it. Default: the system default.
    #[arg(short, long)]
    pub device: Option<String>,

    /// List the microphones and exit
    #[arg(long)]
    pub list_devices: bool,

    /// Render in a GUI rather than the terminal
    #[cfg(feature = "gui")]
    #[arg(short, long, default_value = "false")]
    pub gui: bool,
}

fn parse_shortcut(s: &str) -> Result<Keycode, String> {
    // This is called for each shortcut key
    Keycode::from_str(s).map_err(|_| format!("Invalid key: {}", s))
}
fn parse_duration(s: &str) -> Result<Duration, String> {
    s.parse::<u64>()
        .ok()
        .map(Duration::from_millis)
        .ok_or_else(|| "Invalid duration".to_string())
}
