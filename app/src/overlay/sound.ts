import ps5_pop from "./snd/ps5_pop.wav";
import ps5_tick from "./snd/ps5_tick.wav";
import ps5_end from "./snd/ps5_end.wav";
import xbox_pop from "./snd/xbox_pop.wav";
import xbox_tick from "./snd/xbox_tick.wav";
import xbox_end from "./snd/xbox_end.wav";
import steam_pop from "./snd/steam_pop.wav";
import steam_tick from "./snd/steam_tick.wav";
import steam_end from "./snd/steam_end.wav";
import type { Clock, Cue, SampleName } from "./types";

const FILES: Record<SampleName, string> = {
  ps5_pop,
  ps5_tick,
  ps5_end,
  xbox_pop,
  xbox_tick,
  xbox_end,
  steam_pop,
  steam_tick,
  steam_end,
};
const START_DELAY = 0.03;
const READY_MS = 1500;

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
    for (const { at, sample, gain, rate = 1 } of cues) {
      const source = context.createBufferSource();
      const level = context.createGain();
      source.buffer = this.#samples.get(sample) ?? null;
      source.playbackRate.value = rate;
      level.gain.value = gain;
      source.connect(level).connect(this.#output);
      source.start(start + at);
    }
    const delay = context.outputLatency || context.baseLatency || 0;
    return () => context.currentTime - start - delay;
  }

  #chain(): GainNode {
    const context = this.#context;
    const output = context.createGain();
    const limiter = context.createDynamicsCompressor();
    const trim = context.createGain();
    limiter.threshold.value = -16;
    limiter.ratio.value = 16;
    limiter.attack.value = 0.002;
    limiter.release.value = 0.12;
    trim.gain.value = 0.55;
    output.connect(limiter).connect(trim).connect(context.destination);
    return output;
  }
}
