const clamp = (x, low = 0, high = 1) => Math.min(high, Math.max(low, x));
const span = (t, from, to) => clamp((t - from) / (to - from));
const mix = (from, to, part) => `color-mix(in srgb, ${to} ${clamp(part) * 100}%, ${from})`;
const out = (x) => 1 - (1 - x) ** 4;
const inn = (x) => x * x * x;
const kick = (t, frequency = 38, damping = 13) => (t < 0 ? 0 : Math.exp(-damping * t) * Math.sin(frequency * t));
const move = (x, y, rest = "") => `translate(${x}px, ${y}px) ${rest}`;
const make = (parent, tag, name, style = {}) => {
  const node = document.createElement(tag);
  node.className = name;
  Object.assign(node.style, style);
  parent.append(node);
  return node;
};
const picture = (parent, index) => {
  const image = make(parent, "img", "");
  image.src = BADGES[index % BADGES.length];
  image.alt = "";
  return image;
};
const line = (parent, name, words) => {
  const inner = make(make(parent, "div", `line ${name}`), "i", "");
  inner.textContent = words;
  return inner;
};
const text = (parent, tag, name, words) => {
  const node = make(parent, tag, name);
  node.textContent = words;
  return node;
};
const percent = (value) => `${value.toLocaleString("de-DE")} %`;
const rarityText = (a) => [`${percent(a.share)} haben das`, `Selten, nur ${percent(a.share)}`, `Sehr selten, nur ${percent(a.share)}`][a.tier];
const number = (value) => value.toLocaleString("de-DE");
const rolled = (x) => 1 - (1 - x) ** 2.2;
const rolledAt = (part) => 1 - (1 - part) ** (1 / 2.2);
const ticks = (from, length, points, name, gain, rise) => {
  const list = [];
  let last = -1;
  for (let i = 1; i <= points; i++) {
    const time = from + length * rolledAt(i / points);
    if (time - last < .024) continue;
    list.push([time, name, gain * (1 + .6 * i / points), rise * i / points]);
    last = time;
  }
  return list;
};
const wheel = (value, place) => {
  const unit = 10 ** place;
  const whole = Math.floor(value / unit);
  return (whole + Math.max(0, (value / unit - whole - 1) * unit + 1)) % 10;
};

const UNLIT = { frame: "#4a4640", title: "#96918a", text: "#7d7871", points: "#6d6861", cell: "#3a3733" };
const FLICKER = [[[-.09, .35]], [[-.3, .4], [-.15, .6]], [[-.62, .35], [-.45, .45], [-.3, .6], [-.17, .75], [-.08, .9]]];

const POPUP = {
  times(a) {
    const enter = .02;
    const burst = [.72, .85, 1.25][a.tier];
    const plus = burst + 1.2;
    const roll = .35 + a.points * .012;
    const done = plus + roll;
    const set = done + .3;
    const end = a.complete ? set + 5.6 : a.hurry ? set + .75 : set + 2.9;
    return { enter, burst, launch: plus - .32, plus, roll, done, set, full: set + .5, end, duration: end + .5 };
  },
  cues(a) {
    const { steps, cues } = SOUND;
    return cues(this.times(a), a, steps[Math.min(a.streak, steps.length - 1)]);
  },
  build(root, a) {
    root.style.setProperty("--rim", a.hardcore ? "#e8b54a" : "#d9d3c6");
    const ui = { cells: [], big: [] };
    ui.halo = make(root, "div", "halo");
    ui.body = make(root, "div", "body");
    ui.face = make(ui.body, "div", "face");
    ui.wash = make(ui.face, "div", "wash");
    ui.t = line(ui.face, "t", a.title);
    ui.d = line(ui.face, "d", a.text);
    ui.r = line(ui.face, "r", rarityText(a));
    ui.p = text(ui.face, "div", "p", String(a.points));
    ui.score = make(ui.body, "div", "score");
    text(ui.score, "i", "kind", a.hardcore ? "Hardcore-Punkte" : "Softcore-Punkte");
    ui.sum = make(ui.score, "div", "sum");
    ui.sum.setAttribute("aria-label", number(a.score + a.points));
    ui.wheels = [];
    const digits = String(a.score + a.points).length;
    for (let place = digits - 1; place >= 0; place--) {
      const reel = make(make(ui.sum, "span", "digit"), "span", "reel");
      reel.textContent = "0 1 2 3 4 5 6 7 8 9 0".replaceAll(" ", "\n");
      ui.wheels.push({ reel, place });
      if (place && place % 3 === 0) text(ui.sum, "span", "dot", ".");
    }
    for (let i = 0; i < a.total; i++) {
      ui.cells.push(make(ui.body, "div", "cell", { left: `${i % 30 * 13.65}px`, top: `${92 + Math.floor(i / 30) * 14}px` }));
    }
    ui.bloom = make(ui.body, "div", "bloom");
    picture(ui.bloom, a.badge);
    ui.tile = make(ui.body, "div", "tile");
    ui.grey = picture(ui.tile, a.badge);
    ui.grey.className = "grey";
    ui.lit = picture(ui.tile, a.badge);
    ui.coin = text(ui.body, "div", "coin", String(a.points));
    if (a.complete) {
      for (let i = 0; i < a.total; i++) {
        const node = make(root, "div", "big", { left: `${i % 10 * 41}px`, top: `${-304 + Math.floor(i / 10) * 41}px`, visibility: "hidden" });
        picture(node, i * 5 + 3).className = "grey";
        ui.big.push({ node, lit: picture(node, i * 5 + 3), order: (9 - i % 10) * .35 + (5 - Math.floor(i / 10)) });
      }
    }
    return ui;
  },
  draw(t, ui, a) {
    const { burst, launch, plus, roll, done, set, full, end } = this.times(a);
    const force = 1 + a.tier * .3;
    const since = t - burst;
    const lit = since >= 0;
    const leave = inn(span(t, end, end + .3));
    ui.body.style.transform = move(0, 190 * (1 - out(span(t, 0, .34))) + 190 * leave);

    let spark = 0;
    for (const [at, strength] of FLICKER[a.tier]) {
      if (since >= at && since < 0) spark = Math.max(spark, strength * Math.exp(-(since - at) * 22));
    }
    const flare = lit ? Math.exp(-since * 3.4) : spark * .5;
    const rest = lit ? .3 + .06 * Math.sin(since * 2.6) : 0;
    const glow = Math.max(flare, rest);
    const spread = lit ? out(span(since, 0, .42)) * 130 : 0;
    const mask = `radial-gradient(circle at 50% 50%, #000 ${spread - 25}%, transparent ${spread}%)`;
    ui.lit.style.opacity = lit ? 1 : spark;
    ui.lit.style.maskImage = lit && spread < 128 ? mask : "none";
    ui.lit.style.filter = `brightness(${1 + flare * 1.5 * force}) saturate(${1 + flare * .4})`;
    ui.tile.style.background = lit ? mix("var(--rim)", "#fff8e2", flare * 1.3) : mix(UNLIT.frame, "var(--rim)", spark);
    ui.tile.style.transform = `scale(${1 + kick(since, 15, 7) * .17 * force})`;
    ui.bloom.style.opacity = Math.min(1, glow * 1.25);
    ui.bloom.style.transform = `scale(${1 + .3 * force * (lit ? flare : spark * .4)})`;
    ui.halo.style.opacity = (lit ? Math.exp(-since * 2.6) * .62 : spark * .22) * (.75 + a.tier * .2);

    const front = lit ? span(since, .05, .5) * 440 - 60 : -100;
    ui.wash.style.transform = move(front, 0);
    ui.wash.style.opacity = lit && front < 370 ? 1 - .5 * span(front, 0, 360) : 0;
    const reached = (x) => (lit ? span(front, x, x + 90) : spark * .3);
    ui.t.style.color = mix(UNLIT.title, "#fff", reached(0));
    ui.d.style.color = mix(UNLIT.text, "#c3bdb3", reached(20));
    ui.r.style.color = mix(UNLIT.text, a.tier ? "var(--rim)" : "#b1aba2", reached(40));
    const turned = a.complete && t > full + .92;
    ui.t.textContent = turned ? (a.hardcore ? "Set gemeistert" : "Set abgeschlossen") : a.title;
    ui.d.textContent = turned ? `Alle ${a.total} Achievements` : a.text;
    const arrived = reached(230);
    ui.p.style.color = t < launch ? mix(UNLIT.points, "var(--rim)", arrived) : "#4b4741";
    ui.p.style.transform = `scale(${1 + .3 * Math.sin(Math.PI * arrived)})`;

    const raised = out(span(since, .5, .74));
    const struck = kick(t - plus, 30, 11);
    const heat = t < plus ? 0 : Math.exp(-(t - plus) * 5) + (t < done ? 0 : .5 * Math.exp(-(t - done) * 5));
    ui.score.style.visibility = raised ? "visible" : "hidden";
    ui.score.style.clipPath = `inset(-60px -60px ${100 - raised * 100}% -60px)`;
    ui.score.style.transform = move(0, 42 * (1 - raised) + struck * 8 * force);
    ui.score.style.background = mix("#1d1c1a", "var(--rim)", heat * .55);
    ui.score.style.boxShadow = `0 0 ${34 * clamp(heat)}px color-mix(in srgb, var(--rim) ${clamp(heat) * 75}%, transparent)`;
    ui.sum.style.color = t >= plus ? mix("var(--rim)", "#fff", heat) : "#eeebe6";
    const value = a.score + a.points * rolled(span(t, plus, plus + roll));
    for (const { reel, place } of ui.wheels) {
      reel.style.transform = move(0, -28 * wheel(Math.min(value, a.score + a.points), place));
    }
    const flying = t >= launch && t < plus;
    ui.coin.style.visibility = flying ? "visible" : "hidden";
    if (flying) {
      const way = span(t, launch, plus);
      const back = Math.sin(Math.PI * clamp(way / .3)) * 9;
      const go = inn(span(way, .22, 1));
      const size = 1 + .55 * Math.sin(Math.PI * span(way, .1, 1)) - .25 * go;
      ui.coin.style.transform = move(-114 * go + back * .4, -66 * go + back - 58 * Math.sin(Math.PI * go), `rotate(${-14 * Math.sin(Math.PI * go)}deg) scale(${size})`);
    }

    const landed = t - set;
    ui.cells.forEach((node, i) => {
      const column = i % 30;
      if (i === a.count) {
        const heat = landed < 0 ? 0 : Math.exp(-landed * 3);
        node.style.background = landed < 0 ? UNLIT.cell : mix("var(--rim)", "#fff", heat);
        node.style.boxShadow = landed < 0 ? "none" : `0 0 ${6 + 20 * heat}px ${2 + 5 * heat}px color-mix(in srgb, var(--rim) ${35 + 60 * heat}%, transparent)`;
        node.style.transform = `scale(${1 + Math.max(0, kick(landed, 16, 7))})`;
        node.style.zIndex = 2;
        return;
      }
      const done = i < a.count;
      const distance = Math.hypot(column - a.count % 30, Math.floor(i / 30) - Math.floor(a.count / 30));
      const ripple = landed < 0 ? 0 : Math.exp(-(((landed * 34 - distance) / 2.2) ** 2)) * .8;
      const base = done ? mix("#625d55", "var(--rim)", (lit ? span(front, column * 13 - 60, column * 13 + 20) : 0) * .8) : UNLIT.cell;
      node.style.background = done && ripple > .01 ? mix(base, "#fff", ripple) : base;
    });

    for (const { node, lit: colour, order } of ui.big) {
      const appear = out(span(t, full - .5 + order * .03, full - .2 + order * .03));
      const own = t - (full + .92 + order * .1);
      node.style.visibility = appear ? "visible" : "hidden";
      node.style.opacity = appear * (1 - span(t, end + (8 - order) * .02, end + .2 + (8 - order) * .02));
      const heat = own < 0 ? 0 : Math.exp(-own * 3.5);
      colour.style.opacity = own < 0 ? 0 : 1;
      colour.style.filter = heat > .02 ? `brightness(${1 + heat * 1.8})` : "none";
      node.style.boxShadow = heat > .02 ? `0 0 ${26 * heat}px ${6 * heat}px color-mix(in srgb, var(--rim) ${80 * heat}%, transparent)` : "none";
      node.style.transform = `scale(${1 + Math.max(0, kick(own, 16, 7)) * .3})`;
    }
  },
};
