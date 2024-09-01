use std::path::PathBuf;
use device_query::Keycode;
use std::str::FromStr;
use std::time::Duration;
use clap::Parser;
use dirs::data_local_dir;
use crate::{APP_NAME, MODELS_FOLDER};

#[derive(Parser, Debug)]                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                        
#[command()]
pub struct Args {
    /// Keyboard shortcut key to start recording audio
    #[arg(short, long, value_parser=parse_shortcut, default_value="F9")]
    pub shortcut: Vec<Keycode>,

    /// Which whisper model to use for transcription. (e.g. 'BaseEn')
    #[arg(short, long, value_enum, default_value = "base-en-q51")]
    pub model: Model,

    /// The duration (in ms) to hold the shortcut key(s) to start recording audio. (e.g. 200)
    #[arg(long, default_value = "200", value_parser=parse_duration)]
    pub hold_duration: Duration,
}

#[derive(Clone, Debug, clap::ValueEnum)]
pub enum Model {
    TinyEn,
    TinyQ51,
    TinyEnQ51,
    Base,
    BaseEn,
    BaseEnQ51,
    Small,
    SmallEn,
    SmallEnQ51,
    Medium,
    MediumEn,
    MediumQ50,
    MediumEnQ50,
    LargeV1,
    LargeV2,
    LargeV2Q50,
    LargeV3,
    LargeV3Q50,
}

const REPO_URL: &str = "https://huggingface.co/ggerganov/whisper.cpp/resolve/main";

impl Model {
    pub fn file_name(&self) -> &str {
        match self {
            Model::TinyEn => "ggml-tiny.en.bin",
            Model::TinyQ51 => "ggml-tiny-q5_1.bin",
            Model::TinyEnQ51 => "ggml-tiny.en-q5_1.bin",
            Model::Base => "ggml-base.bin",
            Model::BaseEn => "ggml-base.en.bin",
            Model::BaseEnQ51 => "ggml-base.en-q5_1.bin",
            Model::Small => "ggml-small.bin",
            Model::SmallEn => "ggml-small.en.bin",
            Model::SmallEnQ51 => "ggml-small.en-q5_1.bin",
            Model::Medium => "ggml-medium.bin",
            Model::MediumEn => "ggml-medium.en.bin",
            Model::MediumQ50 => "ggml-medium-q5_0.bin",
            Model::MediumEnQ50 => "ggml-medium.en-q5_0.bin",
            Model::LargeV1 => "ggml-large-v1.bin",
            Model::LargeV2 => "ggml-large-v2.bin",
            Model::LargeV2Q50 => "ggml-large-v2-q5_0.bin",
            Model::LargeV3 => "ggml-large-v3.bin",
            Model::LargeV3Q50 => "ggml-large-v3-q5_0.bin",
        }
    }

    pub fn url(&self) -> String {
        format!("{}/{}", REPO_URL, self.file_name())
    }

    pub fn file_path(&self) -> PathBuf {
        let data_dir = data_local_dir().unwrap();
        [
            data_dir.as_path().to_str().unwrap(),
            APP_NAME,
            MODELS_FOLDER,
            self.file_name(),
        ].iter()
        .collect()
    }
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
