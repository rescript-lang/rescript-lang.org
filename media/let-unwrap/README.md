# ReScript `let?` video pilot

Editable fframes 1.4.4 project for the [draft `let?` blog post](https://github.com/rescript-lang/rescript-lang.org/pull/1093). The video is an editorial preview using the brief's assumption that the feature has graduated. It does not announce a release or change the blog post.

## Render

Install stable Rust, a C toolchain and the [fframes prerequisites](https://github.com/dmtrKovalenko/fframes/tree/v1.4.4#requirements). Nothing needs a hosted model at render time: fonts and the audio mix are in `media/`.

```sh
cargo run --locked --release -- render -o let-unwrap.mp4
```

On macOS, the same composition can use Skia/Metal for drawing. This is a separate build, and the x264 encoder remains a separate step. With Xcode command-line tools and the x264 development library (Homebrew: `brew install x264`), use:

```sh
LIBRARY_PATH="$(brew --prefix x264)/lib${LIBRARY_PATH:+:$LIBRARY_PATH}" \
  cargo run --locked --release --features metal -- render -o let-unwrap.mp4
```

For faster iteration, render a frame or a selected excerpt before a full export. The CPU build was tested on Linux x64; the Metal build has not been run on a Mac. If a prebuilt FFmpeg archive was compiled against a different x264 ABI, use its matching development library, or rebuild FFmpeg against the locally installed x264 per the upstream docs. On Linux, ensure Clang development headers and a writable FFmpeg cache are available. No GPU is required for the default build.

```sh
cargo run --locked --release -- frame 15s -o frames
cargo run --locked --release -- render 12s..20s --draft -o clip.mp4
```

## Edit

- `src/main.rs`: shots, SVG animation, palette, and on-screen code.
- `script.json`: narration and caption copy. The video already burns in captions; `captions.vtt` is the optional separate track.
- `src/timings.rs`: cuts and caption cues. `make_audio.py` regenerates these and the WAV mix if the script changes. It takes the path to the Piper `en_US-ljspeech-medium.onnx` model (and its adjacent JSON config); install `piper-tts` and `numpy` to run it. Encode the WAV to `media/voice-and-pulse.mp3` with FFmpeg using `ffmpeg -i mix.wav -ar 44100 -b:a 96k media/voice-and-pulse.mp3`.
- `demo/`: the ReScript example and JS checks. Verified both Result and Option paths against a compiler preview. The JS panel is an excerpt of that compiler's actual output.
- Palette and mark from [rescript-lang.org](https://rescript-lang.org/). Inter, DM Sans, and JetBrains Mono font licenses and the Piper model card are in `licenses/`. The pulse and transitions were synthesized for this project.

Do not commit the rendered MP4 or build output. The source project is independent of the docs build.
