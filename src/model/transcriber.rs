use crate::capture::SAMPLE_RATE;
use crate::model::Model;
use sherpa_onnx::OfflineRecognizer;
use std::io;

/// Speech-to-text for one model. Holds the loaded recognizer, so every
/// `Transcriber` is ready to use.
pub struct Transcriber {
    recognizer: OfflineRecognizer,
}

impl Transcriber {
    /// Downloads the model files if they are missing, then loads the model.
    pub fn load(model: Model) -> io::Result<Self> {
        if !model.is_downloaded() {
            println!("Model {} not found, downloading...", model.display_name());
            model.download()?;
        }
        let recognizer =
            OfflineRecognizer::create(&model.recognizer_config()).ok_or_else(|| {
                io::Error::other(format!("Failed to load model {}", model.display_name()))
            })?;
        Ok(Transcriber { recognizer })
    }

    /// Transcribes mono audio sampled at `SAMPLE_RATE`.
    pub fn transcribe(&self, samples: &[f32]) -> io::Result<String> {
        let stream = self.recognizer.create_stream();
        stream.accept_waveform(SAMPLE_RATE as i32, samples);
        self.recognizer.decode(&stream);
        stream
            .get_result()
            .map(|result| result.text.trim().to_string())
            .ok_or_else(|| io::Error::other("Failed to read the recognition result"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sherpa_onnx::Wave;
    use std::time::Instant;

    /// Downloads every model and transcribes the Parakeet sample clip.
    /// Run with `cargo test -- --ignored --nocapture` to compare latency.
    #[test]
    #[ignore = "downloads about 2 GB of models"]
    fn transcribes_sample_clip_with_every_model() {
        let clip_dir = std::env::temp_dir().join("mind_dump_test");
        std::fs::create_dir_all(&clip_dir).unwrap();
        let clip_path = clip_dir.join("0.wav");
        if !clip_path.exists() {
            let url = "https://huggingface.co/csukuangfj/sherpa-onnx-nemo-parakeet-tdt-0.6b-v2-int8/resolve/main/test_wavs/0.wav";
            let bytes = reqwest::blocking::get(url).unwrap().bytes().unwrap();
            std::fs::write(&clip_path, &bytes).unwrap();
        }
        let wave = Wave::read(clip_path.to_str().unwrap()).unwrap();
        assert_eq!(wave.sample_rate(), SAMPLE_RATE as i32);
        let clip_seconds = wave.samples().len() as f32 / SAMPLE_RATE as f32;

        for model in Model::iter() {
            let transcriber = Transcriber::load(model).unwrap();
            let start = Instant::now();
            let text = transcriber.transcribe(wave.samples()).unwrap();
            let elapsed = start.elapsed();
            println!(
                "{:<16} {:>6.0} ms for {clip_seconds:.1} s of audio: {text}",
                model.display_name(),
                elapsed.as_secs_f32() * 1000.0
            );
            assert!(!text.is_empty());
        }
    }
}
