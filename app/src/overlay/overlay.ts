import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { Corner } from "../backend";
import { CardView } from "./card";
import { cuesOf } from "./cues";
import { PopupQueue } from "./queue";
import { Sound, type Clock } from "./sound";
import type { Message } from "./types";

export async function startOverlay(): Promise<void> {
  const stage = document.getElementById("stage")!;
  const reduced = matchMedia("(prefers-reduced-motion: reduce)");
  const queue = new PopupQueue();
  const sound = new Sound();
  const badges: HTMLImageElement[] = [];
  let volume = 0;
  let corner: Corner = "bottom_right";
  let playing = false;
  let shown = 0;

  const clock = async (view: CardView, cues: ReturnType<typeof cuesOf>): Promise<Clock> => {
    if (volume > 0) {
      try {
        await sound.ready();
        return sound.play(cues, volume);
      } catch (error) {
        console.warn("The pop-up plays without sound", view.times.duration, error);
      }
    }
    const start = performance.now();
    return () => (performance.now() - start) / 1000;
  };

  const play = async (): Promise<void> => {
    playing = true;
    for (let card = queue.next(performance.now()); card; card = queue.next(performance.now())) {
      stage.dataset.corner = corner;
      const view = new CardView(stage, card, corner.startsWith("top"));
      view.draw(0);
      const time = await clock(view, cuesOf(card));
      await new Promise<void>((resolve) => {
        const frame = (): void => {
          const now = time();
          if (now >= view.times.duration) {
            resolve();
            return;
          }
          view.draw(reduced.matches ? view.times.end - 0.05 : Math.max(0, now));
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
    volume = payload.volume / 100;
    corner = payload.corner;
    stage.style.transform = `scale(${payload.scale / devicePixelRatio})`;
    shown += 1;
    queue.add(payload.popup);
    if (!playing) {
      void play();
    }
  });
  await invoke("overlay_ready");
}
