import { describe, expect, it } from "vitest";
import { CardView, wheelAt } from "../src/overlay/card";
import type { PopupSound } from "../src/backend";
import { cuesOf } from "../src/overlay/cues";
import { timesOf, type Times } from "../src/overlay/timing";
import type { Unlocked } from "../src/overlay/types";

function popup(changes: Partial<Unlocked> = {}): Unlocked {
  return {
    title: "Key Moment",
    text: "Find the key",
    hardcore: true,
    badge: null,
    points: 5,
    score: 1000,
    ...changes,
  };
}

function drawn(changes: Partial<Unlocked>, at: keyof Times): HTMLElement {
  const stage = document.createElement("div");
  const shown = popup(changes);
  const times = timesOf(shown, false);
  new CardView(stage, shown, times).draw(times[at]);
  return stage;
}

function score(stage: HTMLElement): string {
  return Array.from(stage.querySelectorAll<HTMLElement>(".reel"))
    .filter(({ style }) => style.visibility === "visible")
    .map(({ style }) => Math.abs(parseFloat(style.transform.slice("translateY(".length)) / 28))
    .join("");
}

describe("the card", () => {
  it("shows an unlock without details", () => {
    const stage = drawn({ text: "", points: 0, score: null }, "done");
    expect(stage.querySelector(".title")!.textContent).toBe("Key Moment");
    expect(stage.querySelector(".points")!.textContent).toBe("");
    expect(stage.querySelector(".score, .coin")).toBeNull();
  });

  it.each([
    [true, "Hardcore points"],
    [false, "Softcore points"],
  ])("counts into the right score, hardcore %s", (hardcore, words) => {
    expect(drawn({ hardcore }, "pop").querySelector(".score-kind")!.textContent).toBe(words);
  });

  it("rolls the score up to the new total", () => {
    const changes = { score: 995, points: 10 };
    expect(score(drawn(changes, "land"))).toBe("995");
    const done = drawn(changes, "done");
    expect(score(done)).toBe("1005");
    expect(done.querySelector(".score-sum")!.getAttribute("aria-label")).toBe("1,005");
  });

  it("starts from an empty score", () => {
    const changes = { score: 0, points: 10 };
    expect(score(drawn(changes, "land"))).toBe("0");
    expect(score(drawn(changes, "done"))).toBe("10");
  });

  it("lights the logo up when the points land", () => {
    const glow = (at: keyof Times, changes = {}): number =>
      Number(drawn(changes, at).querySelector<HTMLElement>(".card")!.style.getPropertyValue("--glow"));
    expect(glow("fly")).toBe(0);
    expect(glow("land")).toBeGreaterThan(0.5);
    expect(glow("done")).toBe(1);
    expect(glow("end")).toBeLessThan(0.01);
    expect(glow("done", { score: null })).toBe(0);
  });

  it("moves a higher wheel only while the lower one turns over", () => {
    expect(wheelAt(1098, 1)).toBe(9);
    expect(wheelAt(1099.5, 1)).toBeCloseTo(9.5);
    expect(wheelAt(1100, 1)).toBe(0);
  });
});

describe("the timing", () => {
  it("is shorter while more unlocks wait", () => {
    expect(timesOf(popup(), true).duration).toBeLessThan(timesOf(popup(), false).duration);
  });
});

describe("the sound", () => {
  it("only pops up when no points are counted", () => {
    const silent = popup({ score: null });
    const cues = cuesOf(silent, timesOf(silent, false), "xbox");
    expect(cues.map(({ sample }) => sample)).toEqual(["xbox_pop"]);
  });

  it.each(["ps5", "xbox", "steam"] as PopupSound[])("counts the points in the %s style", (sound) => {
    const samples = cuesOf(popup(), timesOf(popup(), false), sound).map(({ sample }) => sample);
    expect(samples[0]).toBe(`${sound}_pop`);
    expect(samples.at(-1)).toBe(`${sound}_end`);
    expect(new Set(samples.slice(1, -1))).toEqual(new Set([`${sound}_tick`]));
  });

  it("ends before the card does", () => {
    const big = popup({ points: 100 });
    const times = timesOf(big, true);
    expect(Math.max(...cuesOf(big, times, "ps5").map(({ at }) => at))).toBeLessThan(times.duration);
  });
});
