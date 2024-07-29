use std::sync::Mutex;
use lazy_static::lazy_static;
use whisper_rs::{WhisperContext, WhisperContextParameters};

lazy_static! {
    pub static ref WHISPER_MODEL: Mutex<WhisperContext> = Mutex::new(load_whisper_model());
}

fn load_whisper_model() -> WhisperContext {
    let mut context_param = WhisperContextParameters::default();
    context_param.dtw_parameters.mode = whisper_rs::DtwMode::ModelPreset {
        model_preset: whisper_rs::DtwModelPreset::TinyEn,
    };

    WhisperContext::new_with_params(
        "/home/eric/RustroverProjects/mind_dump/scripts/ggml-tiny.en-q5_1.bin",
        context_param,
    )
        .expect("Failed to create context")
}