import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { PopupSound } from "../backend";
import { popupCues } from "./cues";
import { Hud } from "./hud";
import { add, animate, stopwatch } from "./motion";
import { enqueue } from "./queue";
import { Sound } from "./sound";
import { messageTimes } from "./timing";
import type { Card, Clock, Cue, Message } from "./types";
import { cardTimes, viewOf } from "./views";

export async function startOverlay(): Promise<void> {
  const stage = document.getElementById("stage")!;
  const cards = add(stage, "cards");
  const waiting: Card[] = [];
  const sound = new Sound();
  const badges: HTMLImageElement[] = [];
  let style: PopupSound = "steam";
  let volume = 0;
  let playing = false;
  let shown = 0;

  const reportIdle = async (): Promise<void> => {
    if (!playing && hud.empty) {
      await invoke("overlay_finished", { shown });
    }
  };
  const hud = new Hud(stage, () => void reportIdle());

  const clock = async (cues: Cue[]): Promise<Clock> => {
    if (volume > 0) {
      try {
        await sound.ready();
        return sound.play(cues, volume);
      } catch (error) {
        console.warn("The pop-up plays without sound", error);
      }
    }
    return stopwatch();
  };

  const play = async (): Promise<void> => {
    playing = true;
    for (let popup = waiting.shift(); popup; popup = waiting.shift()) {
      const times = cardTimes(popup, waiting.length > 0);
      const view = viewOf(cards, popup, times);
      view.draw(0);
      const time = await clock(popupCues(popup, times, style));
      await animate(time, times.duration, (t) => view.draw(t));
      cards.replaceChildren();
    }
    playing = false;
    await reportIdle();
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
    if (payload.kind === "track") {
      hud.track(payload.id, payload.display);
      return;
    }
    const { popup } = payload;
    style = payload.sound;
    volume = payload.volume / 100;
    stage.dataset.corner = payload.corner;
    stage.style.transform = `scale(${payload.scale / devicePixelRatio})`;
    shown += 1;
    if (popup.kind === "progress" || popup.kind === "challenge" || popup.kind === "tracker") {
      const appeared = hud.show(popup);
      void reportIdle();
      const cues = appeared ? popupCues(popup, messageTimes(false), style) : [];
      if (cues.length > 0) {
        void clock(cues);
      }
      return;
    }
    enqueue(waiting, popup);
    if (!playing) {
      void play();
    }
  });
  await invoke("overlay_ready");
}
