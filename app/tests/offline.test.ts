// @vitest-environment node
import { expect, it } from "vitest";
import { build } from "vite";

it("loads nothing from the network", async () => {
  const result = await build({ logLevel: "silent", build: { write: false } });
  if (Array.isArray(result) || !("output" in result)) {
    throw new Error("expected a single build result");
  }
  const text = result.output
    .map((file) => (file.type === "chunk" ? file.code : file.source))
    .filter((source) => typeof source === "string")
    .join("\n");

  expect(result.output.some((file) => file.fileName.endsWith(".woff2"))).toBe(true);
  expect(text).toContain("@font-face");
  expect(text.match(/(?:https?:)?\/\/[\w-]+\.[^\s"')]+/g) ?? []).toEqual([]);
});
