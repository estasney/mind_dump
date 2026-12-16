use crate::capture::Recording;
use crate::model::Model;
use sherpa_onnx::{LinearResampler, OfflineRecognizer};
use std::borrow::Cow;
use std::io;

const MODEL_SAMPLE_RATE: u32 = 16000;

pub struct Transcriber {
    recognizer: OfflineRecognizer,
}

impl Transcriber {
    pub fn load(model: Model) -> io::Result<Self> {
        let name = model.display_name();
        if !model.is_downloaded() {
            println!("Model {name} not found, downloading...");
            model.download().map_err(|error| {
                io::Error::other(format!("Failed to download model {name}: {error}"))
            })?;
        }
        let recognizer =
            OfflineRecognizer::create(&model.recognizer_config()).ok_or_else(|| {
                io::Error::other(format!(
                    "Failed to load model {name} from {}. The terminal shows the reason. \
                 If the files are damaged, delete that folder to download them again.",
                    model.dir().display()
                ))
            })?;
        Ok(Transcriber { recognizer })
    }

    pub fn transcribe(&self, recording: &Recording) -> io::Result<String> {
        let samples = match recording.sample_rate {
            MODEL_SAMPLE_RATE => Cow::Borrowed(recording.samples.as_slice()),
            rate => {
                let resampler = LinearResampler::create(rate as i32, MODEL_SAMPLE_RATE as i32)
                    .ok_or_else(|| {
                        io::Error::other(format!("Failed to resample {rate} Hz audio"))
                    })?;
                Cow::Owned(resampler.resample(&recording.samples, true))
            }
        };
        let stream = self.recognizer.create_stream();
        stream.accept_waveform(MODEL_SAMPLE_RATE as i32, &samples);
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

    fn sample_clip() -> Recording {
        let clip_dir = std::env::temp_dir().join("mind_dump_test");
        std::fs::create_dir_all(&clip_dir).unwrap();
        let clip_path = clip_dir.join("0.wav");
        if !clip_path.exists() {
            let url = "https://huggingface.co/csukuangfj/sherpa-onnx-nemo-parakeet-tdt-0.6b-v2-int8/resolve/main/test_wavs/0.wav";
            let bytes = reqwest::blocking::get(url).unwrap().bytes().unwrap();
            std::fs::write(&clip_path, &bytes).unwrap();
        }
        let wave = Wave::read(clip_path.to_str().unwrap()).unwrap();
        Recording {
            samples: wave.samples().to_vec(),
            sample_rate: wave.sample_rate() as u32,
        }
    }

    /// Run with `-- --ignored --nocapture` to see latency.
    #[test]
    #[ignore = "downloads about 2 GB of models"]
    fn transcribes_sample_clip_with_every_model() {
        let clip = sample_clip();
        let clip_seconds = clip.samples.len() as f32 / clip.sample_rate as f32;

        for model in Model::iter() {
            let transcriber = Transcriber::load(model).unwrap();
            let start = Instant::now();
            let text = transcriber.transcribe(&clip).unwrap();
            let elapsed = start.elapsed();
            println!(
                "{:<16} {:>6.0} ms for {clip_seconds:.1} s of audio: {text}",
                model.display_name(),
                elapsed.as_secs_f32() * 1000.0
            );
            assert!(!text.is_empty());
        }
    }

    #[test]
    #[ignore = "downloads a model"]
    fn transcribes_48_khz_audio_like_16_khz_audio() {
        let clip = sample_clip();
        let upsampler = LinearResampler::create(clip.sample_rate as i32, 48000).unwrap();
        let clip_48_khz = Recording {
            samples: upsampler.resample(&clip.samples, true),
            sample_rate: 48000,
        };
        let transcriber = Transcriber::load(Model::ParakeetTdtV2).unwrap();

        assert_eq!(
            transcriber.transcribe(&clip_48_khz).unwrap(),
            transcriber.transcribe(&clip).unwrap()
        );
    }
}
