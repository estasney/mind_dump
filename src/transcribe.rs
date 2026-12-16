use crate::capture::Recording;
use crate::model::Transcriber;
use std::sync::mpsc::{Receiver, Sender};
use std::sync::{mpsc, Arc};
use std::{io, thread};

pub type TranscribeThread = (Receiver<String>, thread::JoinHandle<Result<(), io::Error>>);
pub fn start_transcribe_thread(
    capture_rx: Receiver<Recording>,
    transcriber: Arc<Transcriber>,
) -> TranscribeThread {
    let (transcript_tx, transcript_rx): (Sender<String>, Receiver<String>) = mpsc::channel();
    let handle = thread::spawn(move || {
        let recording = capture_rx
            .recv()
            .map_err(|_| io::Error::other("Failed to receive audio data from capture thread"))?;
        if recording.samples.is_empty() {
            return Err(io::Error::other(
                "Received empty audio data from capture thread",
            ));
        }

        let transcript = transcriber.transcribe(&recording)?;
        if transcript.is_empty() {
            return Err(io::Error::other("No speech found in the recording"));
        }
        transcript_tx
            .send(transcript)
            .map_err(|_| io::Error::other("Transcript receiver was dropped"))
    });
    (transcript_rx, handle)
}
