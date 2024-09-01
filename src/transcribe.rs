use crate::model::WhisperModel;
use lazy_static::lazy_static;
use std::collections::HashSet;
use std::sync::mpsc::{Receiver, Sender};
use std::sync::{mpsc, Arc};
use std::{io, thread};
use whisper_rs::{FullParams, SamplingStrategy};


lazy_static! {
    static ref STOP_WORDS: HashSet<&'static str> = {
        let mut sw = HashSet::new();
        sw.insert("[BLANK_AUDIO]");
        sw.insert("[Silence]");
        sw
    };
}

pub fn start_transcribe_thread(
    capture_rx: Receiver<Vec<f32>>,
    model: Arc<WhisperModel>,
) -> (Receiver<String>, thread::JoinHandle<Result<(), io::Error>>) {
    let (transcript_tx, transcript_rx): (Sender<String>, Receiver<String>) = mpsc::channel();
    let handle = thread::spawn(move || {
        let mut state = model
            .context()
            .create_state()
            .expect("Failed to create state from context");

        // Create a params object for running the model.
        // The number of past samples to consider defaults to 0.
        let params = FullParams::new(SamplingStrategy::Greedy { best_of: 1 });
        let audio_data = {
            if let Ok(data) = capture_rx.recv() {
                if data.is_empty() {
                    return Err(io::Error::new(
                        io::ErrorKind::Other,
                        "Received empty audio data from capture thread",
                    ));
                }
                data
            } else {
                return Err(io::Error::new(
                    io::ErrorKind::Other,
                    "Failed to receive audio data from capture thread",
                ));
            }
        };
        
        match state.full(params, &audio_data[..]) {
            Ok(_) => {
                println!("Model run successfully");
            }
            Err(e) => {
                eprintln!("Failed to run model: {:?}", e);
                return Err(io::Error::new(io::ErrorKind::Other, "Failed to run model"));
            }
        }

        // Iterate through the segments of the transcript.
        let num_segments = state.full_n_segments().expect("Failed to get number of segments");

        let segments = (0..num_segments)
            .map(|i| {
                state
                    .full_get_segment_text(i)
                    .expect("failed to get segment")
            })
            .filter(|word| !STOP_WORDS.contains(word.as_str()))
            .collect::<Vec<String>>();
        if segments.is_empty() {
            return Err(io::Error::new(
                io::ErrorKind::Other,
                "No segments found in the transcript",
            ));
        };
        
      let transcript = segments.iter().filter_map(|chunk| {
            let chunk = chunk.trim();
            if !STOP_WORDS.contains(chunk) {
                Some(chunk.trim())
            } else {
                None
            }
        }).collect::<Vec<&str>>().join(" ");
        
        
        transcript_tx
            .send(transcript)
            .expect("Failed to send transcript to main thread");
        Ok(())
    });
    (transcript_rx, handle)
}
        

