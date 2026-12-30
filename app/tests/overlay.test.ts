import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { CardView } from "../src/overlay/card";
import { wheelAt } from "../src/overlay/reels";
import type { PopupSound } from "../src/backend";
import { cuesOf, popupCues } from "../src/overlay/cues";
import { Hud } from "../src/overlay/hud";
import { enqueue } from "../src/overlay/queue";
import { timesOf, type Times } from "../src/overlay/timing";
import type { Card, Indicator, Unlocked } from "../src/overlay/types";
import { cardTimes, viewOf } from "../src/overlay/views";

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

function cardAt(card: Card, at: keyof Times): HTMLElement {
  const stage = document.createElement("div");
  const times = cardTimes(card, false);
  viewOf(stage, card, times).draw(times[at]);
  return stage;
}

const words = (stage: HTMLElement, name: string): string | undefined =>
  stage.querySelector(`.${name}`)?.textContent;

function score(stage: HTMLElement): string {
  return Array.from(stage.querySelectorAll<HTMLElement>(".digit:not(.empty)"))
    .map(({ style }) => style.getPropertyValue("--digit"))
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

describe("the challenge card", () => {
  it("crosses the badge out and turns it grey", () => {
    const failed: Card = {
      kind: "challenge_failed",
      title: "Untouchable",
      text: "Take no damage",
      badge: null,
    };
    const grey = (stage: HTMLElement): string =>
      stage.querySelector<HTMLElement>(".crossed")!.style.getPropertyValue("--grey");
    const before = cardAt(failed, "pop");
    expect(words(before, "kind")).toBe("Challenge failed");
    expect(words(before, "title")).toBe("Untouchable");
    expect([before.querySelectorAll(".sprite path").length, grey(before)]).toEqual([0, "0.00"]);
    const after = cardAt(failed, "done");
    expect(after.querySelectorAll(".sprite path").length).toBeGreaterThan(1);
    expect(grey(after)).toBe("1.00");
  });
});

describe("the leaderboard cards", () => {
  const submitted: Card = {
    kind: "leaderboard_submitted",
    id: 1,
    title: "Speedrun",
    score: "1:23.45",
    rank: { before: 1020, now: 987, entries: 1204 },
  };

  it.each([
    [{ kind: "leaderboard_started", id: 1, title: "Speedrun", text: "Be fast" }, "Leaderboard started"],
    [{ kind: "leaderboard_failed", id: 1, title: "Speedrun" }, "Leaderboard failed"],
    [submitted, "Leaderboard submitted"],
  ] as [Card, string][])("names the leaderboard and what happened", (card, kind) => {
    const stage = cardAt(card, "done");
    expect(words(stage, "kind")).toBe(kind);
    expect(words(stage, "title")).toBe("Speedrun");
    expect(stage.querySelectorAll(".sprite path").length).toBeGreaterThan(1);
  });

  it("rolls the rank to the new one next to the score", () => {
    expect(score(cardAt(submitted, "land"))).toBe("1020");
    const stage = cardAt(submitted, "done");
    expect(score(stage)).toBe("987");
    expect(words(stage, "score-sum")).toBe("1:23.45");
    expect(words(stage, "entries")).toBe("of 1,204");
  });

  it("shows only the score while the rank is unknown", () => {
    const stage = cardAt({ ...submitted, rank: null }, "done");
    expect(words(stage, "score-sum")).toBe("1:23.45");
    expect(stage.querySelector(".rank")).toBeNull();
  });
});

describe("what stays on screen", () => {
  beforeEach(() => void vi.useFakeTimers());
  afterEach(() => void vi.useRealTimers());

  const challenge = { kind: "challenge", id: 1, badge: null } as const;

  function openHud(): { stage: HTMLElement; hud: Hud; emptied: ReturnType<typeof vi.fn> } {
    const stage = document.createElement("div");
    const emptied = vi.fn();
    return { stage, hud: new Hud(stage, emptied), emptied };
  }

  it("keeps badges and trackers until each is gone", async () => {
    const { stage, hud, emptied } = openHud();
    hud.show({ ...challenge, state: "active" });
    hud.show({ ...challenge, state: "active" });
    hud.show({ kind: "tracker", id: 1, display: "0:00.00" });
    hud.track(1, "0:01.50");
    hud.track(2, "9:99.99");
    expect(stage.querySelectorAll(".challenge")).toHaveLength(1);
    expect(words(stage, "value")).toBe("0:01.50");

    hud.show({ ...challenge, state: "earned" });
    await vi.advanceTimersByTimeAsync(200);
    expect(stage.querySelector(".challenge")).toBeNull();
    expect([hud.empty, stage.classList.contains("has-hud")]).toEqual([false, true]);
    expect(emptied).not.toHaveBeenCalled();

    hud.track(1, null);
    await vi.advanceTimersByTimeAsync(200);
    expect([hud.empty, stage.classList.contains("has-hud")]).toEqual([true, false]);
    expect(emptied).toHaveBeenCalledOnce();
  });

  it("crosses a failed challenge out before it goes", async () => {
    const { stage, hud, emptied } = openHud();
    hud.show({ ...challenge, state: "active" });
    expect(stage.querySelector(".challenge path")).toBeNull();
    hud.show({ ...challenge, state: "failed" });
    await vi.advanceTimersByTimeAsync(1000);
    expect(stage.querySelector(".challenge path")).not.toBeNull();
    expect(
      stage.querySelector<HTMLElement>(".crossed")!.style.getPropertyValue("--grey"),
    ).toBe("1.00");
    await vi.advanceTimersByTimeAsync(1000);
    expect(hud.empty).toBe(true);
    expect(emptied).toHaveBeenCalledOnce();
  });

  const enemies = (now: number, id = 1): Indicator => ({
    kind: "progress",
    id,
    task: `Defeat 10 enemies ${id}`,
    badge: null,
    before: now - 1,
    now,
    target: 10,
  });

  it("counts on in the same place for as long as the task moves on", async () => {
    const { stage, hud, emptied } = openHud();
    expect(hud.show(enemies(4))).toBe(true);
    expect(words(stage, "count")).toBe("3/10");
    for (const now of [5, 6, 7]) {
      await vi.advanceTimersByTimeAsync(2500);
      expect(words(stage, "count")).toBe(`${now - 1}/10`);
      expect(hud.show(enemies(now))).toBe(false);
    }
    await vi.advanceTimersByTimeAsync(2500);
    expect(words(stage, "count")).toBe("7/10");
    expect(stage.querySelector<HTMLElement>(".done")!.style.transform).toBe("scaleX(0.7)");
    expect(emptied).not.toHaveBeenCalled();
    await vi.advanceTimersByTimeAsync(1000);
    expect(hud.empty).toBe(true);
    expect(emptied).toHaveBeenCalledOnce();
  });

  it("gives its place to another task that moves on", async () => {
    const { stage, hud } = openHud();
    hud.show(enemies(4));
    await vi.advanceTimersByTimeAsync(2500);
    hud.show(enemies(8, 2));
    await vi.advanceTimersByTimeAsync(2500);
    expect(stage.querySelectorAll(".progress")).toHaveLength(1);
    expect(words(stage, "title")).toBe("Defeat 10 enemies 2");
    expect(words(stage, "count")).toBe("8/10");
  });

  it("splits only a short bar into steps", () => {
    const { stage, hud } = openHud();
    hud.show(enemies(4));
    expect(stage.querySelector(".steps")).not.toBeNull();
    hud.show({ ...enemies(4, 2), target: 100 } as Indicator);
    expect(stage.querySelector(".steps")).toBeNull();
  });

  it("ignores the end of a challenge that isn't shown", async () => {
    const { hud, emptied } = openHud();
    hud.show({ ...challenge, state: "failed" });
    await vi.advanceTimersByTimeAsync(2000);
    expect([hud.empty, emptied.mock.calls.length]).toEqual([true, 0]);
  });
});

describe("the queue", () => {
  it("shows only the latest news of a leaderboard that waits", () => {
    const started = (id: number): Card => ({ kind: "leaderboard_started", id, title: "", text: "" });
    const failed = (id: number): Card => ({ kind: "leaderboard_failed", id, title: "" });
    const waiting: Card[] = [];
    for (const card of [started(1), started(2), failed(1), { kind: "unlocked", ...popup() }]) {
      enqueue(waiting, card as Card);
    }
    expect(waiting.map(({ kind }) => kind)).toEqual([
      "leaderboard_started",
      "leaderboard_failed",
      "unlocked",
    ]);
    expect(waiting.slice(0, 2)).toMatchObject([{ id: 2 }, { id: 1 }]);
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

  it("stays silent for a tracker and for a badge that goes", () => {
    const times = timesOf(popup(), false);
    const challenge = { kind: "challenge", id: 1, badge: null } as const;
    expect(popupCues({ kind: "tracker", id: 1, display: "0" }, times, "ps5")).toEqual([]);
    expect(popupCues({ ...challenge, state: "failed" }, times, "ps5")).toEqual([]);
    expect(popupCues({ ...challenge, state: "active" }, times, "ps5")).toHaveLength(1);
  });

  it("ends before the card does", () => {
    const big = popup({ points: 100 });
    const times = timesOf(big, true);
    expect(Math.max(...cuesOf(big, times, "ps5").map(({ at }) => at))).toBeLessThan(times.duration);
  });
});
