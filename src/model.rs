use std::fs;
use std::io::{copy, BufWriter};
use std::path::PathBuf;

use reqwest::blocking::get;
use whisper_rs::{WhisperContext, WhisperContextParameters};

use crate::arg_parser::Model;


pub struct WhisperModel {
    pub model: Model,
    _context: Option<WhisperContext>,
}


impl WhisperModel {
    pub fn new() -> Self {
        WhisperModel {
            model: Model::BaseEnQ51,
            _context: None,
        }
    }
    
    pub fn with_model(model: Model) -> Self {
        WhisperModel {
            model,
            _context: None,
        }
    }

    fn file_path(&self) -> PathBuf {
        self.model.file_path()
    }
    fn url(&self) -> String {
        self.model.url()
    }

    fn dtw_preset(&self) -> whisper_rs::DtwModelPreset {
        match self.model {
            Model::TinyEn => whisper_rs::DtwModelPreset::TinyEn,
            Model::TinyQ51 => whisper_rs::DtwModelPreset::Tiny,
            Model::TinyEnQ51 => whisper_rs::DtwModelPreset::TinyEn,
            Model::Base => whisper_rs::DtwModelPreset::Base,
            Model::BaseEn => whisper_rs::DtwModelPreset::BaseEn,
            Model::BaseEnQ51 => whisper_rs::DtwModelPreset::BaseEn,
            Model::Small => whisper_rs::DtwModelPreset::Small,
            Model::SmallEn => whisper_rs::DtwModelPreset::SmallEn,
            Model::SmallEnQ51 => whisper_rs::DtwModelPreset::SmallEn,
            Model::Medium => whisper_rs::DtwModelPreset::Medium,
            Model::MediumEn => whisper_rs::DtwModelPreset::MediumEn,
            Model::MediumQ50 => whisper_rs::DtwModelPreset::Medium,
            Model::MediumEnQ50 => whisper_rs::DtwModelPreset::MediumEn,
            Model::LargeV1 => whisper_rs::DtwModelPreset::LargeV1,
            Model::LargeV2 => whisper_rs::DtwModelPreset::LargeV2,
            Model::LargeV2Q50 => whisper_rs::DtwModelPreset::LargeV2,
            Model::LargeV3 => whisper_rs::DtwModelPreset::LargeV3,
            Model::LargeV3Q50 => whisper_rs::DtwModelPreset::LargeV3,
        }
    }
    pub fn exists(&self) -> bool {
        self.file_path().exists()
    }

    pub fn load(mut self) -> Self{
        let mut context_param = WhisperContextParameters::default();
        context_param.dtw_parameters.mode = whisper_rs::DtwMode::ModelPreset {
            model_preset: self.dtw_preset(),
        };

        if !self.exists() {
            println!(
                "Model {:?} not found, downloading...",
                self.model.file_name()
            );
            self.download();
        }

        let ctx =
            WhisperContext::new_with_params(self.file_path().to_str().unwrap(), context_param)
                .expect("Failed to load model");

        self._context = Some(ctx);
        self
        
    }

    pub fn context(&self) -> &WhisperContext {
        self._context.as_ref().expect("Model not loaded")
    }

    pub fn download(&self) {
        let model_path = self.file_path();
        let model_url = self.url();
        println!("Downloading model to {:?} from {:?}", model_path, model_url);
        let response = get(model_url).unwrap_or_else(|_| panic!("Failed to download model"));
        let mut des = BufWriter::new(
            fs::File::create(model_path).unwrap_or_else(|_| panic!("Failed to create model file")),
        );
        copy(&mut response.bytes().unwrap().as_ref(), &mut des).unwrap();
        println!("Model {:?} downloaded successfully", self.model.file_name());
    }
    
    
}

impl Default for WhisperModel {
    fn default() -> Self {
        WhisperModel::new()
    }
}
