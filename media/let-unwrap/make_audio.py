"""Generate timed narration and a quiet, original synth pulse for the preview."""
import argparse, json, math, sys, wave
from pathlib import Path
import numpy as np
from piper import PiperVoice, SynthesisConfig
ROOT=Path(__file__).parent
def ts(ms):
 s, ms=divmod(ms,1000); m,s=divmod(s,60); h,m=divmod(m,60)
 return f"{h:02}:{m:02}:{s:02}.{ms:03}"
p=argparse.ArgumentParser()
p.add_argument("model",type=Path)
opts=p.parse_args()
voice=PiperVoice.load(opts.model)
rate=voice.config.sample_rate
cfg=SynthesisConfig(length_scale=.91, noise_scale=.6, noise_w_scale=.75)
script=json.loads((ROOT/"script.json").read_text())
sil=lambda seconds: np.zeros(round(seconds*rate))
parts=[]; captions=[]; scenes=[0.]
for i, scene in enumerate(script):
 parts.append(sil(.3 if i else .45))
 for say,caption in scene:
  start=sum(map(len,parts))/rate
  spoken=np.concatenate([a.audio_float_array for a in voice.synthesize(say,syn_config=cfg)])
  parts.append(spoken*.77)
  end=sum(map(len,parts))/rate
  captions.append((start-.065,end+.09,caption))
  parts.append(sil(.16))
 parts.append(sil(.32 if i<8 else .8))
 scenes.append(sum(map(len,parts))/rate)
x=np.concatenate(parts); t=np.arange(len(x))/rate
music=np.zeros(len(t))
scale=[130.813,155.563,195.998,174.614]
for k,sec in enumerate(np.arange(.03,scenes[-1],60/136)):
 j=int(sec*rate); u=np.arange(min(int(rate*.34),len(t)-j))/rate
 f=scale[(k//4)%4]
 env=(1-np.exp(-u*120))*np.exp(-u*14)
 music[j:j+len(u)]+=(np.sin(2*np.pi*f*u)+.18*np.sin(2*np.pi*2*f*u))*.057*env
 if k%4==0:
  music[j:j+len(u)]+=np.sin(2*np.pi*53*u)*.095*(1-np.exp(-u*150))*np.exp(-u*19)
for k,sec in enumerate(scenes[1:-1]):
 j=int(sec*rate); u=np.arange(min(int(rate*.18),len(t)-j))/rate
 music[j:j+len(u)]+=np.sin(2*np.pi*(325*u+760*u*u))*.066*np.exp(-u*24)*(1-np.exp(-u*110))
fade=np.clip((scenes[-1]-t)/.85,0,1)
a=np.tanh(1.05*(x+music*fade))*.94
with wave.open(str(ROOT/"mix.wav"),'wb') as out:
 out.setnchannels(1);out.setsampwidth(2);out.setframerate(rate)
 out.writeframes((a*32767).astype('<i2').tobytes())
vtt="WEBVTT\n\n"+''.join(f"{ts(round(s*1000))} --> {ts(round(e*1000))}\n{c}\n\n" for s,e,c in captions)
(ROOT/"captions.vtt").write_text(vtt)
esc=lambda s: json.dumps(s,ensure_ascii=False)
out= "pub const CUTS: [f32; 10] = ["+", ".join(f"{t:.3f}" for t in scenes)+"];\n"
out+="pub const CAPTIONS: &[(f32, f32, &str)] = &[\n"+ "".join(f"    ({s:.3f}, {e:.3f}, {esc(c)}),\n" for s,e,c in captions)+"];\n"
(ROOT/"src"/"timings.rs").write_text(out)
print("Scene cut seconds:",scenes)
