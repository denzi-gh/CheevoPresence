import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { Corner, PopupSound } from "../backend";
import { CardView } from "./card";
import { cuesOf } from "./cues";
import { Sound, type Clock } from "./sound";
import { timesOf } from "./timing";
import type { Cue, Message, Unlocked } from "./types";

export async function startOverlay(): Promise<void> {
  const stage = document.getElementById("stage")!;
  const reduced = matchMedia("(prefers-reduced-motion: reduce)");
  const waiting: Unlocked[] = [];
  const sound = new Sound();
  const badges: HTMLImageElement[] = [];
  let style: PopupSound = "ps5";
  let volume = 0;
  let corner: Corner = "bottom_right";
  let playing = false;
  let shown = 0;

  const clock = async (cues: Cue[]): Promise<Clock> => {
    if (volume > 0) {
      try {
        await sound.ready();
        return sound.play(cues, volume);
      } catch (error) {
        console.warn("The pop-up plays without sound", error);
      }
    }
    const start = performance.now();
    return () => (performance.now() - start) / 1000;
  };

  const play = async (): Promise<void> => {
    playing = true;
    for (let popup = waiting.shift(); popup; popup = waiting.shift()) {
      const times = timesOf(popup, waiting.length > 0);
      const view = new CardView(stage, popup, times);
      stage.dataset.corner = corner;
      view.draw(0);
      const time = await clock(cuesOf(popup, times, style));
      await new Promise<void>((resolve) => {
        const frame = (): void => {
          const now = time();
          if (now >= times.duration) {
            resolve();
            return;
          }
          view.draw(reduced.matches ? times.end : Math.max(0, now));
          requestAnimationFrame(frame);
        };
        requestAnimationFrame(frame);
      });
      stage.replaceChildren();
    }
    playing = false;
    await invoke("overlay_finished", { shown });
  };

  await listen<Message>("overlay", ({ payload }) => {
    if (payload.kind === "prepare") {
      badges.length = 0;
      for (const url of payload.badges) {
        if (url) {
          const image = new Image();
          image.src = url;
          badges.push(image);
        }
      }
      return;
    }
    style = payload.sound;
    volume = payload.volume / 100;
    corner = payload.corner;
    stage.style.transform = `scale(${payload.scale / devicePixelRatio})`;
    shown += 1;
    waiting.push(payload.popup);
    if (!playing) {
      void play();
    }
  });
  await invoke("overlay_ready");
}
