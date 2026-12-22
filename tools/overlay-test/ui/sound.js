const Sound = (() => {
  const NAMES = ["bell", "chime", "knock", "block", "click", "clack", "drum"];
  const buffers = {};
  let context;
  let output;
  let playing = [];

  async function load(target) {
    await Promise.all(NAMES.map(async (name) => {
      const response = await fetch(`snd/${name}.wav`);
      buffers[name] = await target.decodeAudioData(await response.arrayBuffer());
    }));
  }

  function chain(target) {
    const master = target.createGain();
    const room = target.createConvolver();
    const wet = target.createGain();
    const limiter = target.createDynamicsCompressor();
    const length = Math.round(target.sampleRate * .7);
    const impulse = target.createBuffer(2, length, target.sampleRate);
    for (const side of [0, 1]) {
      const data = impulse.getChannelData(side);
      let last = 0;
      for (let i = 0; i < length; i++) {
        last += ((Math.random() * 2 - 1) - last) * .35;
        data[i] = last * Math.exp(-7 * i / length);
      }
    }
    room.buffer = impulse;
    wet.gain.value = .16;
    limiter.threshold.value = -16;
    limiter.ratio.value = 16;
    limiter.attack.value = .002;
    limiter.release.value = .12;
    master.connect(limiter);
    master.connect(room).connect(wet).connect(limiter);
    const trim = target.createGain();
    trim.gain.value = .55;
    limiter.connect(trim).connect(target.destination);
    return master;
  }

  function schedule(target, master, cues, start, speed) {
    return cues.map(([time, name, gain = 1, semitones = 0, loose = 0]) => {
      const source = target.createBufferSource();
      const level = target.createGain();
      source.buffer = buffers[name];
      source.playbackRate.value = 2 ** ((semitones + (Math.random() - .5) * loose) / 12);
      level.gain.value = gain * (loose ? .92 + Math.random() * .16 : 1);
      source.connect(level).connect(master);
      source.start(start + time / speed);
      return { source, level };
    });
  }

  async function ready() {
    if (!context) {
      context = new AudioContext({ latencyHint: "interactive" });
      output = chain(context);
      context.loading = load(context);
    }
    await Promise.all([context.resume(), context.loading]);
  }

  function play(cues, speed, volume) {
    stop();
    output.gain.value = volume * volume * 1.5;
    const start = context.currentTime + .03;
    playing = schedule(context, output, cues, start, speed);
    const delay = (context.outputLatency || context.baseLatency || 0);
    return () => (context.currentTime - start - delay) * speed;
  }

  function stop() {
    for (const { source, level } of playing) {
      level.gain.setTargetAtTime(0, context.currentTime, .03);
      source.stop(context.currentTime + .2);
    }
    playing = [];
  }

  async function render(cues, seconds) {
    const offline = new OfflineAudioContext(2, 44100 * seconds, 44100);
    await load(offline);
    const master = chain(offline);
    master.gain.value = 1.5;
    schedule(offline, master, cues, .03, 1);
    return offline.startRendering();
  }

  return { ready, play, stop, render };
})();
