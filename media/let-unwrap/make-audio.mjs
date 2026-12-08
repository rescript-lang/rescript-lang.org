/** Generate narration, its captions/timing data and an original synth pulse. */
import { readFile, writeFile } from "node:fs/promises";
import { execFileSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import { KokoroTTS } from "kokoro-js";

const path = (name) => fileURLToPath(new URL(name, import.meta.url));
const script = JSON.parse(await readFile(path("script.json"), "utf8"));
const voice = process.argv[2] ?? "af_heart";
const model = process.env.KOKORO_MODEL ?? "onnx-community/Kokoro-82M-v1.0-ONNX";
const tts = await KokoroTTS.from_pretrained(model, { dtype: "q8", device: "cpu" });
const rate = 24_000;
const parts = [];
const captions = [];
const cuts = [0];
let length = 0;
const add = (part) => {
  parts.push(part);
  length += part.length;
};
const silence = (seconds) => add(new Float32Array(Math.round(seconds * rate)));

for (const [i, scene] of script.entries()) {
  silence(i === 0 ? 0.34 : 0.25);
  for (const [say, caption] of scene) {
    const start = length / rate;
    const { audio, sampling_rate } = await tts.generate(say, { voice, speed: 1.04 });
    if (sampling_rate !== rate) throw new Error(`Unexpected sample rate: ${sampling_rate}`);
    // Trim model padding without cutting the natural pauses inside phrases.
    const first = audio.findIndex((value) => Math.abs(value) > 0.005);
    const last = audio.findLastIndex((value) => Math.abs(value) > 0.005);
    const trimmed = first < 0
      ? audio
      : audio.slice(Math.max(0, first - Math.round(0.045 * rate)), last + Math.round(0.09 * rate));
    add(trimmed.map((sample) => sample * 0.82));
    captions.push([start - 0.065, length / rate + 0.08, caption]);
    silence(0.15);
  }
  silence(i < script.length - 1 ? 0.32 : 0.8);
  cuts.push(length / rate);
}

const track = new Float32Array(length);
let offset = 0;
for (const part of parts) {
  track.set(part, offset);
  offset += part.length;
}
const beat = 60 / 136;
const scale = [130.813, 155.563, 195.998, 174.614];
const tail = length / rate;
const tau = 2 * Math.PI;
function addSound(at, duration, wave) {
  const offset = Math.floor(at * rate);
  const end = Math.min(length, offset + Math.floor(duration * rate));
  for (let i = offset; i < end; i++) {
    const t = (i - offset) / rate;
    const fade = Math.max(0, Math.min(1, (tail - i / rate) / 0.85));
    track[i] += wave(t) * fade;
  }
}
for (let i = 0, at = 0.03; at < tail; i++, at += beat) {
  const f = scale[Math.floor(i / 4) % scale.length];
  addSound(at, 0.34, (t) => {
    const rise = 1 - Math.exp(-t * 120);
    const tone = (Math.sin(tau * f * t) + 0.18 * Math.sin(tau * 2 * f * t))
      * 0.057 * rise * Math.exp(-t * 14);
    const kick = i % 4 === 0
      ? Math.sin(tau * 53 * t) * 0.095 * (1 - Math.exp(-t * 150)) * Math.exp(-t * 19)
      : 0;
    return tone + kick;
  });
}
for (const at of cuts.slice(1, -1)) {
  addSound(at, 0.18, (t) => Math.sin(tau * (325 * t + 760 * t * t)) * 0.066
    * Math.exp(-t * 24) * (1 - Math.exp(-t * 110)));
}

const wav = Buffer.alloc(44 + 2 * length);
wav.write("RIFF", 0);
wav.writeUInt32LE(wav.length - 8, 4);
wav.write("WAVEfmt ", 8);
wav.writeUInt32LE(16, 16);
wav.writeUInt16LE(1, 20);
wav.writeUInt16LE(1, 22);
wav.writeUInt32LE(rate, 24);
wav.writeUInt32LE(rate * 2, 28);
wav.writeUInt16LE(2, 32);
wav.writeUInt16LE(16, 34);
wav.write("data", 36);
wav.writeUInt32LE(2 * length, 40);
for (let i = 0; i < length; i++) {
  wav.writeInt16LE(Math.round(Math.tanh(1.05 * track[i]) * 0.94 * 32767), 44 + 2 * i);
}
execFileSync("ffmpeg", ["-v", "error", "-y", "-f", "wav", "-i", "pipe:0",
  "-ar", "44100", "-codec:a", "libmp3lame", "-b:a", "96k", path("media/voice-and-pulse.mp3")], { input: wav });

const timestamp = (seconds) => {
  const ms = Math.round(seconds * 1000);
  return new Date(ms).toISOString().slice(11, 23);
};
const vtt = "WEBVTT\n\n" + captions.map(([start, end, text]) =>
  `${timestamp(start)} --> ${timestamp(end)}\n${text}\n\n`).join("");
const rust = `pub const CUTS: [f32; ${cuts.length}] = [${cuts.map((n) => n.toFixed(3)).join(", ")}];\n`
  + "pub const CAPTIONS: &[(f32, f32, &str)] = &[\n"
  + captions.map(([start, end, text]) => `    (${start.toFixed(3)}, ${end.toFixed(3)}, ${JSON.stringify(text)}),\n`).join("")
  + "];\n";
await Promise.all([writeFile(path("captions.vtt"), vtt), writeFile(path("src/timings.rs"), rust)]);
console.log(`Rendered ${tail.toFixed(2)} seconds of narration across ${script.length} scenes.`);
