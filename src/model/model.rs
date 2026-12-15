use crate::APP_NAME;
use dirs::data_local_dir;
use enum_iter_derive::EnumIter;
use lazy_static::lazy_static;
use reqwest::blocking::get;
use sherpa_onnx::{
    OfflineMoonshineModelConfig, OfflineRecognizerConfig, OfflineTransducerModelConfig,
    OfflineWhisperModelConfig,
};
use std::fs;
use std::io::{self, BufWriter, Write};
use std::path::{Path, PathBuf};
use std::thread::available_parallelism;

const REPO_URL: &str = "https://huggingface.co";
pub const MODELS_FOLDER: &str = "models";

lazy_static! {
    pub static ref MODELDIR: PathBuf = data_local_dir()
        .expect("Failed to get local data dir")
        .as_path()
        .join(APP_NAME)
        .join(MODELS_FOLDER);
}

#[derive(Clone, Debug, clap::ValueEnum, PartialEq, EnumIter, Copy)]
pub enum Model {
    ParakeetTdtV2,
    ParakeetTdtV3,
    MoonshineBaseEn,
    WhisperBaseEn,
    WhisperSmallEn,
}

/// The ONNX files of one model, grouped by the architecture that reads them.
enum Layout {
    Transducer {
        encoder: &'static str,
        decoder: &'static str,
        joiner: &'static str,
        tokens: &'static str,
    },
    Moonshine {
        preprocessor: &'static str,
        encoder: &'static str,
        uncached_decoder: &'static str,
        cached_decoder: &'static str,
        tokens: &'static str,
    },
    Whisper {
        encoder: &'static str,
        decoder: &'static str,
        tokens: &'static str,
    },
}

const PARAKEET_LAYOUT: Layout = Layout::Transducer {
    encoder: "encoder.int8.onnx",
    decoder: "decoder.int8.onnx",
    joiner: "joiner.int8.onnx",
    tokens: "tokens.txt",
};

impl Layout {
    fn file_names(&self) -> Vec<&'static str> {
        match *self {
            Layout::Transducer {
                encoder,
                decoder,
                joiner,
                tokens,
            } => vec![encoder, decoder, joiner, tokens],
            Layout::Moonshine {
                preprocessor,
                encoder,
                uncached_decoder,
                cached_decoder,
                tokens,
            } => vec![
                preprocessor,
                encoder,
                uncached_decoder,
                cached_decoder,
                tokens,
            ],
            Layout::Whisper {
                encoder,
                decoder,
                tokens,
            } => vec![encoder, decoder, tokens],
        }
    }

    fn recognizer_config(&self, dir: &Path) -> OfflineRecognizerConfig {
        let path = |name: &str| Some(dir.join(name).to_string_lossy().into_owned());
        let mut config = OfflineRecognizerConfig::default();
        match *self {
            Layout::Transducer {
                encoder,
                decoder,
                joiner,
                tokens,
            } => {
                config.model_config.transducer = OfflineTransducerModelConfig {
                    encoder: path(encoder),
                    decoder: path(decoder),
                    joiner: path(joiner),
                };
                config.model_config.tokens = path(tokens);
            }
            Layout::Moonshine {
                preprocessor,
                encoder,
                uncached_decoder,
                cached_decoder,
                tokens,
            } => {
                config.model_config.moonshine = OfflineMoonshineModelConfig {
                    preprocessor: path(preprocessor),
                    encoder: path(encoder),
                    uncached_decoder: path(uncached_decoder),
                    cached_decoder: path(cached_decoder),
                    merged_decoder: None,
                };
                config.model_config.tokens = path(tokens);
            }
            Layout::Whisper {
                encoder,
                decoder,
                tokens,
            } => {
                config.model_config.whisper = OfflineWhisperModelConfig {
                    encoder: path(encoder),
                    decoder: path(decoder),
                    language: Some("en".to_string()),
                    task: Some("transcribe".to_string()),
                    ..Default::default()
                };
                config.model_config.tokens = path(tokens);
            }
        }
        config.model_config.num_threads = available_parallelism()
            .map(|count| count.get().min(8))
            .unwrap_or(1) as i32;
        config
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ModelFile {
    pub model: Model,
    pub downloaded: bool,
}

impl ModelFile {
    pub fn new(model: Model) -> Self {
        ModelFile {
            model,
            downloaded: model.is_downloaded(),
        }
    }

    pub fn set_downloaded(&mut self, downloaded: bool) {
        self.downloaded = downloaded;
    }

    pub fn display_name(&self) -> &str {
        self.model.display_name()
    }
}

pub fn scan_model_files() -> Vec<ModelFile> {
    Model::iter().map(ModelFile::new).collect()
}

impl Model {
    /// The Hugging Face repository that holds the sherpa-onnx export of this model.
    fn repo(&self) -> &'static str {
        match self {
            Model::ParakeetTdtV2 => "csukuangfj/sherpa-onnx-nemo-parakeet-tdt-0.6b-v2-int8",
            Model::ParakeetTdtV3 => "csukuangfj/sherpa-onnx-nemo-parakeet-tdt-0.6b-v3-int8",
            Model::MoonshineBaseEn => "csukuangfj/sherpa-onnx-moonshine-base-en-int8",
            Model::WhisperBaseEn => "csukuangfj/sherpa-onnx-whisper-base.en",
            Model::WhisperSmallEn => "csukuangfj/sherpa-onnx-whisper-small.en",
        }
    }

    fn layout(&self) -> Layout {
        match self {
            Model::ParakeetTdtV2 | Model::ParakeetTdtV3 => PARAKEET_LAYOUT,
            Model::MoonshineBaseEn => Layout::Moonshine {
                preprocessor: "preprocess.onnx",
                encoder: "encode.int8.onnx",
                uncached_decoder: "uncached_decode.int8.onnx",
                cached_decoder: "cached_decode.int8.onnx",
                tokens: "tokens.txt",
            },
            Model::WhisperBaseEn => Layout::Whisper {
                encoder: "base.en-encoder.int8.onnx",
                decoder: "base.en-decoder.int8.onnx",
                tokens: "base.en-tokens.txt",
            },
            Model::WhisperSmallEn => Layout::Whisper {
                encoder: "small.en-encoder.int8.onnx",
                decoder: "small.en-decoder.int8.onnx",
                tokens: "small.en-tokens.txt",
            },
        }
    }

    /// The folder that holds this model's files.
    pub fn dir(&self) -> PathBuf {
        MODELDIR.join(self.repo())
    }

    pub fn is_downloaded(&self) -> bool {
        self.layout()
            .file_names()
            .iter()
            .all(|name| self.dir().join(name).exists())
    }

    pub fn recognizer_config(&self) -> OfflineRecognizerConfig {
        self.layout().recognizer_config(&self.dir())
    }

    /// Downloads the files that are missing. Each file is written under a
    /// temporary name and renamed when complete, so an interrupted download
    /// never counts as present.
    pub fn download(&self) -> io::Result<()> {
        let dir = self.dir();
        fs::create_dir_all(&dir)?;
        for name in self.layout().file_names() {
            let path = dir.join(name);
            if path.exists() {
                continue;
            }
            let url = format!("{REPO_URL}/{}/resolve/main/{name}", self.repo());
            println!("Downloading {url}");
            let mut response = get(&url)
                .and_then(|response| response.error_for_status())
                .map_err(io::Error::other)?;
            let partial_path = path.with_extension("part");
            let mut writer = BufWriter::new(fs::File::create(&partial_path)?);
            io::copy(&mut response, &mut writer)?;
            writer.flush()?;
            fs::rename(&partial_path, &path)?;
        }
        println!("Model {} downloaded", self.display_name());
        Ok(())
    }
}
