# mind_dump

Push-to-talk speech-to-text. Hold the shortcut key, speak, and release. The transcript goes to the clipboard.

Speech recognition runs locally through [sherpa-onnx](https://github.com/k2-fsa/sherpa-onnx).
The app downloads a model from Hugging Face the first time you use it.

## Models

| Model | Languages | Notes |
|---|---|---|
| `parakeet-tdt-v2` | English | Default. Fast and accurate. Punctuation included. |
| `parakeet-tdt-v3` | 25 European languages | Multilingual Parakeet. |
| `moonshine-base-en` | English | Smallest download. |
| `whisper-base-en` | English | Whisper fallback. |
| `whisper-small-en` | English | Whisper fallback. |

Select a model with `--model`, for example `--model parakeet-tdt-v3`.

## Microphone

The app records from the system default microphone.
Run `--list-devices` to see the microphones, and `--device <name>` to pick one.
The GUI has a microphone list.

## Releases

Pull requests that change the app run `cargo fmt --check`, `cargo clippy`, and `cargo test` on Linux and Windows.
Each run also uploads debug binaries for 7 days.
When a pull request that changes the app merges, a workflow bumps the version, tags it, and publishes a release.
Add the label `minor` or `major` to the pull request to choose the level. Without a label, the patch number goes up.

## Building on Linux

Install the audio and X11 development libraries:

```
sudo apt-get install libasound2-dev libx11-dev libxi-dev libxtst-dev
```

Then run `cargo build --release`.

## Building on Windows

Use the MSVC toolchain (`x86_64-pc-windows-msvc`). The sherpa-onnx prebuilt libraries do not support the GNU toolchain.

1. Install the Visual Studio Build Tools with the "Desktop development with C++" workload.
2. Install Rust with `rustup`. The default Windows toolchain is MSVC.
3. Run `cargo build --release`.

The build script downloads the sherpa-onnx static libraries from GitHub.
