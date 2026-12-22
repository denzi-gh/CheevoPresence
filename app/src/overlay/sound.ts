import bell from "./snd/bell.wav";
import block from "./snd/block.wav";
import chime from "./snd/chime.wav";
import clack from "./snd/clack.wav";
import click from "./snd/click.wav";
import drum from "./snd/drum.wav";
import knock from "./snd/knock.wav";
import type { Cue, SampleName } from "./types";

const FILES: Record<SampleName, string> = { bell, block, chime, clack, click, drum, knock };
const START_DELAY = 0.03;
const READY_MS = 1500;

export type Clock = () => number;

export class Sound {
  #context = new AudioContext({ latencyHint: "interactive" });
  #samples = new Map<string, AudioBuffer>();
  #output = this.#chain();
  #loading: Promise<unknown> | undefined;

  async ready(): Promise<void> {
    this.#loading ??= Promise.all(
      Object.entries(FILES).map(async ([name, file]) => {
        const response = await fetch(file);
        const sample = await this.#context.decodeAudioData(await response.arrayBuffer());
        this.#samples.set(name, sample);
      }),
    );
    const late = new Promise((_, reject) =>
      setTimeout(() => reject(new Error("The sound is not ready")), READY_MS),
    );
    await Promise.race([Promise.all([this.#context.resume(), this.#loading]), late]);
  }

  play(cues: Cue[], volume: number): Clock {
    const context = this.#context;
    this.#output.gain.value = volume * volume * 1.5;
    const start = context.currentTime + START_DELAY;
    for (const { at, sample, gain, semitones = 0, loose = 0 } of cues) {
      const source = context.createBufferSource();
      const level = context.createGain();
      source.buffer = this.#samples.get(sample) ?? null;
      source.playbackRate.value = 2 ** ((semitones + (Math.random() - 0.5) * loose) / 12);
      level.gain.value = gain * (loose > 0 ? 0.92 + Math.random() * 0.16 : 1);
      source.connect(level).connect(this.#output);
      source.start(start + at);
    }
    const delay = context.outputLatency || context.baseLatency || 0;
    return () => context.currentTime - start - delay;
  }

  #chain(): GainNode {
    const context = this.#context;
    const output = context.createGain();
    const room = context.createConvolver();
    const wet = context.createGain();
    const limiter = context.createDynamicsCompressor();
    const trim = context.createGain();
    room.buffer = echo(context);
    wet.gain.value = 0.16;
    limiter.threshold.value = -16;
    limiter.ratio.value = 16;
    limiter.attack.value = 0.002;
    limiter.release.value = 0.12;
    trim.gain.value = 0.55;
    output.connect(limiter);
    output.connect(room).connect(wet).connect(limiter);
    limiter.connect(trim).connect(context.destination);
    return output;
  }
}

function echo(context: AudioContext): AudioBuffer {
  const length = Math.round(context.sampleRate * 0.7);
  const buffer = context.createBuffer(2, length, context.sampleRate);
  for (const side of [0, 1]) {
    const data = buffer.getChannelData(side);
    let last = 0;
    for (let index = 0; index < length; index += 1) {
      last += (Math.random() * 2 - 1 - last) * 0.35;
      data[index] = last * Math.exp((-7 * index) / length);
    }
  }
  return buffer;
}
