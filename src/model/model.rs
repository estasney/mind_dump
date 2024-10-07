use crate::APP_NAME;
use dirs::data_local_dir;
use enum_iter_derive::EnumIter;
use lazy_static::lazy_static;
use reqwest::blocking::get;
use std::fs;
use std::io::{copy, BufWriter};
use std::path::PathBuf;

const REPO_URL: &str = "https://huggingface.co/ggerganov/whisper.cpp/resolve/main";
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

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ModelFile {
    pub model: Model,
    pub downloaded: bool,
}

impl ModelFile {
    pub fn new(model: Model) -> Self {
        let downloaded = model.file_path().exists();
        ModelFile { model, downloaded }
    }

    pub fn set_downloaded(&mut self, downloaded: bool) {
        self.downloaded = downloaded;
    }

    pub fn display_name(&self) -> &str {
        self.model.display_name()
    }

    pub fn url(&self) -> String {
        self.model.url()
    }

    pub fn file_path(&self) -> PathBuf {
        self.model.file_path()
    }

    pub fn download(self) {
        let model_path = self.file_path();
        if model_path.exists() {
            println!("Model {:?} already exists", self.model.file_name());
            return;
        }
        let model_url = self.url();
        println!("Downloading model to {:?} from {:?}", model_path, model_url);
        let response = get(model_url).unwrap_or_else(|_| panic!("Failed to download model"));
        let mut des = BufWriter::new(
            fs::File::create(model_path).unwrap_or_else(|_| panic!("Failed to create model file")),
        );
        copy(&mut response.bytes().unwrap().as_ref(), &mut des).unwrap();
        println!("Model {:?} downloaded successfully", self.model.file_name());
    }

    // pub fn download(&self) {
    //     let model_path = self.file_path();
    //     let model_url = self.url();
    //     println!("Downloading model to {:?} from {:?}", model_path, model_url);
    //     let response = get(model_url).unwrap_or_else(|_| panic!("Failed to download model"));
    //     let mut des = BufWriter::new(
    //         fs::File::create(model_path).unwrap_or_else(|_| panic!("Failed to create model file")),
    //     );
    //     copy(&mut response.bytes().unwrap().as_ref(), &mut des).unwrap();
    //     println!("Model {:?} downloaded successfully", self.model.file_name());
    // }
}

impl Default for ModelFile {
    fn default() -> Self {
        ModelFile::new(Model::BaseEn)
    }
}

pub fn scan_model_files() -> Vec<ModelFile> {
    Model::iter().map(|model| ModelFile::new(model)).collect()
}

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
        MODELDIR.join(self.file_name()).iter().collect()
    }
}
