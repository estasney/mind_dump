use crate::model::Transcriber;
use std::sync::mpsc::{Receiver, Sender};
use std::sync::{mpsc, Arc};
use std::{io, thread};

pub type TranscribeThread = (Receiver<String>, thread::JoinHandle<Result<(), io::Error>>);
pub fn start_transcribe_thread(
    capture_rx: Receiver<Vec<f32>>,
    transcriber: Arc<Transcriber>,
) -> TranscribeThread {
    let (transcript_tx, transcript_rx): (Sender<String>, Receiver<String>) = mpsc::channel();
    let handle = thread::spawn(move || {
        let audio_data = capture_rx
            .recv()
            .map_err(|_| io::Error::other("Failed to receive audio data from capture thread"))?;
        if audio_data.is_empty() {
            return Err(io::Error::other(
                "Received empty audio data from capture thread",
            ));
        }

        let transcript = transcriber.transcribe(&audio_data)?;
        if transcript.is_empty() {
            return Err(io::Error::other("No speech found in the recording"));
        }
        transcript_tx
            .send(transcript)
            .map_err(|_| io::Error::other("Transcript receiver was dropped"))
    });
    (transcript_rx, handle)
}
