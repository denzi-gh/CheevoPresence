{
  const { core, event } = window.__TAURI__;
  const TOTAL = 59;
  const SAMPLES = [
    [["Schlüsselmoment", "Finde den Schlüssel im alten Turm", 5, 61.3, 0], ["Doppelt hält besser", "Sammle beide Herzen in Welt 2", 10, 48.7, 1], ["Pilzgericht", "Iss alle Pilze im Sumpf", 5, 57.9, 7]],
    [["Prost, Alchemist", "Braue jeden Trank vor Boss drei", 25, 8.4, 4], ["Knochenarbeit", "Räume die Gruft ohne Treffer", 25, 6.1, 5]],
    [["Wer braucht schon Licht", "Schaffe das Schloss ohne Fackel", 50, .7, 6], ["Splitterfrei", "Hol den Kristall in unter 90 Sekunden", 50, .9, 3]],
  ];
  const overlay = document.getElementById("overlay");
  let score = 12480;
  let count = 31;
  let turn = 0;
  let queue = [];
  let current = null;
  let running = false;
  let frames = 0;
  let begun = 0;

  const achievement = (tier, extra = {}) => {
    const [title, text, points, share, badge] = SAMPLES[tier][turn++ % SAMPLES[tier].length];
    const result = { tier, title, text, points, share, badge, total: TOTAL, count, streak: 0, hardcore: true, score, ...extra };
    score += points;
    count = extra.complete || count >= TOTAL - 2 ? 31 : count + 1;
    return result;
  };

  const batch = (kind) => {
    if (kind === 3) return [0, 1, 2, 3].map((streak) => achievement(streak === 3 ? 1 : 0, { streak, hurry: streak < 3 }));
    if (kind === 4) return [achievement(1, { complete: true, count: TOTAL - 1 })];
    return [achievement(kind)];
  };

  function next() {
    const a = queue.shift();
    overlay.replaceChildren();
    if (!a) {
      const rate = Math.round(frames * 1000 / (performance.now() - begun));
      core.invoke("report", { text: `Pop-up fertig, ${rate} Bilder pro Sekunde.` });
      current = null;
      running = false;
      return;
    }
    const root = document.createElement("div");
    root.className = "pop karte";
    overlay.append(root);
    current = { a, ui: POPUP.build(root, a), duration: POPUP.times(a).duration, time: Sound.play(POPUP.cues(a), 1, .7) };
  }

  function frame() {
    if (!current) return;
    frames++;
    const t = current.time();
    if (t >= current.duration) next();
    else POPUP.draw(Math.max(0, t), current.ui, current.a);
    requestAnimationFrame(frame);
  }

  event.listen("popup", async ({ payload: { kind, scale } }) => {
    try {
      await Sound.ready();
    } catch (error) {
      core.invoke("report", { text: `Ton startet nicht: ${error}` });
      return;
    }
    overlay.style.transform = `scale(${scale / devicePixelRatio})`;
    queue.push(...batch(kind));
    if (running) return;
    running = true;
    frames = 0;
    begun = performance.now();
    next();
    requestAnimationFrame(frame);
  });
}
