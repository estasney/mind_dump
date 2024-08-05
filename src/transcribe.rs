use crate::capture::AudioCaptureState;
use crate::model::WhisperModel;
use lazy_static::lazy_static;
use std::collections::HashSet;
use std::sync::{Arc};
use whisper_rs::{FullParams, SamplingStrategy};

lazy_static! {
    static ref STOP_WORDS: HashSet<&'static str> = {
        let mut sw = HashSet::new();
        sw.insert(" [BLANK_AUDIO]");
        sw.insert(" [Silence]");
        sw
    };
}

pub fn transcribe_audio(
    audio_state: Arc<AudioCaptureState>,
    model: Arc<WhisperModel>,
    tx: std::sync::mpsc::Sender<Option<String>>,
) {
    let mut state = model
        .context()
        .create_state()
        .expect("Failed to create state from context");

    // Create a params object for running the model.
    // The number of past samples to consider defaults to 0.
    let params = FullParams::new(SamplingStrategy::Greedy { best_of: 1 });
    let audio_data = audio_state.get_captured_audio();

    match state.full(params, &audio_data[..]) {
        Ok(_) => {}
        Err(e) => {
            eprintln!("Failed to run model: {:?}", e);
            tx.send(None).unwrap();
        }
    }
    // Iterate through the segments of the transcript.
    let num_segments = state
        .full_n_segments()
        .expect("failed to get number of segments");

    let segments = (0..num_segments)
        .map(|i| {
            state
                .full_get_segment_text(i)
                .expect("failed to get segment")
        })
        .into_iter()
        .filter(|word| !STOP_WORDS.contains(word.as_str()))
        .collect::<Vec<String>>();
    if segments.len() == 0 {
        tx.send(None).unwrap();
    }
    tx.send(Some(segments.join(" "))).unwrap();
}
