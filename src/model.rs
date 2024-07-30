use std::fs;
use std::io::{BufWriter, copy};
use std::path::PathBuf;
use std::sync::Mutex;

use dirs::data_local_dir;
use lazy_static::lazy_static;
use reqwest::blocking::get;
use whisper_rs::{WhisperContext, WhisperContextParameters};

const MODEL_URL: &str = "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-tiny.en-q5_1.bin";

lazy_static! {
    pub static ref WHISPER_MODEL: Mutex<WhisperContext> = Mutex::new(load_whisper_model());
}


fn load_whisper_model() -> WhisperContext {
    let mut context_param = WhisperContextParameters::default();
    context_param.dtw_parameters.mode = whisper_rs::DtwMode::ModelPreset {
        model_preset: whisper_rs::DtwModelPreset::TinyEn,
    };

    let actual_model_path = get_whisper_model_path();
    match actual_model_path.exists() {
        false => {
            make_mind_dump_dir();
            download_model();
        },
        _ => {}

    }

    WhisperContext::new_with_params(
        actual_model_path.to_str().unwrap(),
        context_param,
    )
    .expect("Failed to create context")
}

fn get_whisper_model_path() -> PathBuf {
    let data_dir = data_local_dir().unwrap();

    [
        data_dir.as_path().to_str().unwrap(),
        "mind_dump",
        "models",
        "ggml-tiny.en-q5_1.bin",
    ]
    .iter()
    .collect()
}

fn make_mind_dump_dir() -> PathBuf {
    let model_dir = get_whisper_model_path();
    let parent = model_dir.parent().unwrap();
    println!("Creating mind_dump directory at {:?}", parent);
    fs::create_dir_all(&parent).expect("Failed to create mind_dump directory");
    model_dir
}

fn download_model() {
    let model_path = get_whisper_model_path();
    make_mind_dump_dir();
    println!("Downloading model to {:?} {:?}", model_path, MODEL_URL);
    let response = get(MODEL_URL).unwrap();
    let mut des = BufWriter::new(fs::File::create(model_path).unwrap());
    copy(&mut response.bytes().unwrap().as_ref(), &mut des).unwrap();
    println!("Model downloaded successfully");
}
