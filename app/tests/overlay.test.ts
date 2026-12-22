import { describe, expect, it } from "vitest";
import { CardView, cellsFor, tilesFor, wheelAt } from "../src/overlay/card";
import { cuesOf } from "../src/overlay/cues";
import { PopupQueue } from "../src/overlay/queue";
import { timesOf } from "../src/overlay/timing";
import type { Card, Unlocked } from "../src/overlay/types";

const POPUP: Unlocked = {
  title: "Key Moment",
  text: "Find the key",
  hardcore: true,
  rarity: "common",
  percent: 61.3,
  badge: null,
  points: 5,
  score: 1000,
  earned: 30,
  total: 59,
  fresh: true,
  set: [],
};

function popup(changes: Partial<Unlocked> = {}): Unlocked {
  return { ...POPUP, ...changes };
}

function card(changes: Partial<Card> = {}): Card {
  return { ...POPUP, added: 1, streak: 0, hurry: false, ...changes };
}

function drawn(changes: Partial<Card>, at: "burst" | "done" | "end"): HTMLElement {
  const stage = document.createElement("div");
  const view = new CardView(stage, card(changes));
  view.draw(view.times[at]);
  return stage;
}

describe("the queue", () => {
  it("plays a few unlocks one after another and hurries while more wait", () => {
    const queue = new PopupQueue();
    queue.add(popup({ title: "One" }));
    queue.add(popup({ title: "Two" }));
    expect(queue.next(0)).toMatchObject({ title: "One", streak: 0, hurry: true });
    expect(queue.next(3000)).toMatchObject({ title: "Two", hurry: false });
    expect(queue.next(6000)).toBeUndefined();
  });

  it("builds a streak only from unlocks close together", () => {
    const queue = new PopupQueue();
    const streaks = [0, 5000, 10_000, 30_000].map((now) => {
      queue.add(popup());
      const streak = queue.next(now)!.streak;
      queue.next(now + 1000);
      return streak;
    });
    expect(streaks).toEqual([0, 1, 2, 0]);
  });

  it("gathers four or more waiting unlocks into one card", () => {
    const queue = new PopupQueue();
    queue.add(popup({ title: "A", points: 5, score: 1000, earned: 30 }));
    queue.add(popup({ title: "B", points: 10, score: 1005, earned: 31, rarity: "very-rare" }));
    queue.add(popup({ title: "C", points: 0, score: null, earned: 32, fresh: false }));
    queue.add(popup({ title: "D", points: 25, score: 1015, earned: 32 }));
    expect(queue.next(0)).toMatchObject({
      title: "4 achievements",
      text: "A, B, C, D",
      rarity: "very-rare",
      percent: null,
      points: 40,
      score: 1000,
      earned: 30,
      added: 3,
    });
    expect(queue.next(1)).toBeUndefined();
  });
});

describe("the card", () => {
  it("shows an unlock without details", () => {
    const stage = drawn(
      { text: "", percent: null, points: 0, score: null, earned: 0, total: 0, added: 0 },
      "done",
    );
    expect(stage.querySelector(".title")!.textContent).toBe("Key Moment");
    expect(stage.querySelector(".score, .coin, .cell")).toBeNull();
  });

  it.each([
    ["common", 61.3, "61% of players have this"],
    ["rare", 8.44, "Rare, only 8.4%"],
    ["very-rare", 0.02, "Very rare, only under 0.1%"],
  ] as const)("names a %s achievement", (rarity, percent, words) => {
    expect(drawn({ rarity, percent }, "burst").querySelector(".rarity")!.textContent).toBe(words);
  });

  it.each([
    [true, "Set mastered"],
    [false, "Set completed"],
  ])("celebrates the whole set, hardcore %s", (hardcore, title) => {
    const set = Array<null>(59).fill(null);
    const stage = drawn({ hardcore, set, earned: 58 }, "end");
    expect(stage.querySelector(".title")!.textContent).toBe(title);
    expect(stage.querySelector(".text")!.textContent).toBe("All 59 achievements");
    expect(stage.querySelectorAll(".big")).toHaveLength(59);
  });

  it("rolls the score up to the new total", () => {
    const stage = drawn({ score: 995, points: 10 }, "done");
    expect(stage.querySelector(".score-sum")!.getAttribute("aria-label")).toBe("1,005");
    const wheels = Array.from(stage.querySelectorAll<HTMLElement>(".reel"), (reel) =>
      Number(/, (-?\d+)px/.exec(reel.style.transform)?.[1] ?? 0) / -28,
    );
    expect(wheels.map(Math.abs)).toEqual([1, 0, 0, 5]);
  });

  it("moves a higher wheel only while the lower one turns over", () => {
    expect(wheelAt(1098, 1)).toBe(9);
    expect(wheelAt(1099.5, 1)).toBeCloseTo(9.5);
    expect(wheelAt(1100, 1)).toBe(0);
  });

  it.each([1, 59, 60, 213, 900])("keeps a set of %i inside the card", (total) => {
    const cells = cellsFor(total);
    expect(Math.ceil(total / cells.columns)).toBeLessThanOrEqual(2);
    expect(cells.size).toBeGreaterThan(0);
    const { columns, pitch } = tilesFor(total);
    expect(Math.ceil(total / columns) * pitch).toBeLessThanOrEqual(246);
  });
});

describe("the sound", () => {
  it("rises with the streak", () => {
    const chime = (streak: number): number =>
      cuesOf(card({ streak })).find(({ sample }) => sample === "chime")!.semitones!;
    expect(chime(1)).toBeGreaterThan(chime(0));
    expect(chime(9)).toBe(chime(4));
  });

  it("leaves the points out when none are counted", () => {
    expect(cuesOf(card({ score: null })).some(({ sample }) => sample === "click")).toBe(false);
  });

  it("ends before the card does", () => {
    const full = card({ set: Array<null>(59).fill(null), rarity: "very-rare", points: 100 });
    const { duration } = timesOf(full);
    expect(Math.max(...cuesOf(full).map(({ at }) => at))).toBeLessThan(duration);
  });
});
