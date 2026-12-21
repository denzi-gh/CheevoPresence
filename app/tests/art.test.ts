import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { bindArt } from "../src/art";

let loading: EventTarget[];
let art: HTMLElement;

beforeEach(() => {
  loading = [];
  vi.stubGlobal(
    "Image",
    class extends EventTarget {
      src = "";
      constructor() {
        super();
        loading.push(this);
      }
    },
  );
  art = document.createElement("div");
  art.append(document.createElement("img"));
});

afterEach(() => vi.unstubAllGlobals());

function shown(): string {
  return art.querySelector("img")!.getAttribute("src")!;
}

function answer(index: number, type: "load" | "error"): void {
  loading[index]!.dispatchEvent(new Event(type));
}

it("shows the trophy until the picture is loaded", () => {
  const show = bindArt(art);
  show("a.png");
  expect(shown()).toContain("trophy");
  answer(0, "load");
  expect([shown(), art.dataset.empty]).toEqual(["a.png", "false"]);
});

it("keeps the trophy when the picture is missing and tries again later", () => {
  const show = bindArt(art);
  show("a.png");
  answer(0, "error");
  expect([shown().includes("trophy"), art.dataset.empty]).toEqual([true, "true"]);
  show("a.png");
  answer(1, "load");
  expect(shown()).toBe("a.png");
});

it("ignores a picture that comes too late", () => {
  const show = bindArt(art);
  show("a.png");
  show("b.png");
  answer(1, "load");
  answer(0, "load");
  expect(shown()).toBe("b.png");
});
