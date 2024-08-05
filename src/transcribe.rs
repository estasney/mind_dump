use std::collections::{HashSet};
use std::sync::{Arc, Mutex};
use whisper_rs::{FullParams, SamplingStrategy};
use lazy_static::lazy_static;

use crate::model::{WhisperModel};

lazy_static! {
    static ref STOP_WORDS: HashSet<&'static str> = {
        let mut sw = HashSet::new();
        sw.insert(" [BLANK_AUDIO]");
        sw.insert(" [Silence]");
        sw
    };
}


pub fn transcribe_audio(captured_audio: Arc<Mutex<Vec<f32>>>, model: &WhisperModel) -> Option<String> {


    let mut state = model.context().create_state().expect("Failed to create state from context");

    // Create a params object for running the model.
    // The number of past samples to consider defaults to 0.
    let params = FullParams::new(SamplingStrategy::Greedy { best_of: 1 });
    let audio_data = captured_audio.lock().unwrap();

    match 
    state.full(params, &audio_data[..]) {
        Ok(_) => {}
        Err(e) => {
            eprintln!("Failed to run model: {:?}", e);
            return None;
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

    println!("{:?}", segments);
    if segments.is_empty() {
        None
    } else {
        let result = segments.join("");
        println!("{}", result);
        Some(result)
    }
}
