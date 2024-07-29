use std::sync::{Arc, Mutex};

use whisper_rs::{FullParams, SamplingStrategy};

use crate::model::WHISPER_MODEL;

pub fn transcribe_audio(captured_audio: Arc<Mutex<Vec<f32>>>) -> String {
    let ctx = WHISPER_MODEL.lock().unwrap();
    println!("Model loaded");
    let mut state = ctx.create_state().expect("failed to create key");

    // Create a params object for running the model.
    // The number of past samples to consider defaults to 0.
    let params = FullParams::new(SamplingStrategy::Greedy { best_of: 0 });
    let audio_data = captured_audio.lock().unwrap();

    state
        .full(params, &audio_data[..])
        .expect("failed to run model");

    // Iterate through the segments of the transcript.
    let num_segments = state
        .full_n_segments()
        .expect("failed to get number of segments");
    
    let segments = (0..num_segments)
        .map(|i| state.full_get_segment_text(i).expect("failed to get segment"))
        .collect::<Vec<String>>();
    
    println!("{:?}", segments);
    
    segments.join(" ")
    // for i in 0..num_segments {
    //     // Get the transcribed text and timestamps for the current segment.
    //     let segment = state
    //         .full_get_segment_text(i)
    //         .expect("failed to get segment");
    // 
    //     println!("{}", segment);
    // }
    
}