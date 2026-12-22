import { execFileSync, spawn } from "node:child_process";
import {
  chmodSync,
  cpSync,
  existsSync,
  mkdirSync,
  readFileSync,
  readdirSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { createServer } from "node:http";
import { homedir } from "node:os";
import { join, resolve } from "node:path";

const PORT = 8417;
const NAME = "CheevoPresence Dev";
const NEXT = "99.0.0";
const APP = resolve(import.meta.dirname, "..");
const TARGET = resolve(APP, "../target");
const OUT = join(TARGET, "update-test");
const KEY = join(OUT, "throwaway.key");

const PLATFORMS = {
  win32: {
    key: "windows-x86_64",
    build: ["--bundles", "nsis"],
    bundles: "release/bundle/nsis",
    download: (version) => `${NAME}_${version}_x64-setup.exe`,
    install(folder, download) {
      execFileSync(join(folder, download), ["/S"]);
      return join(process.env.LOCALAPPDATA, NAME, "CheevoPresence.exe");
    },
  },
  darwin: {
    key: "darwin-aarch64",
    build: ["--bundles", "app", "--target", "aarch64-apple-darwin"],
    bundles: "aarch64-apple-darwin/release/bundle/macos",
    download: () => `${NAME}.app.tar.gz`,
    install(folder) {
      const app = join(homedir(), "Applications", `${NAME}.app`);
      rmSync(app, { recursive: true, force: true });
      cpSync(join(folder, `${NAME}.app`), app, { recursive: true, verbatimSymlinks: true });
      return join(app, "Contents/MacOS/CheevoPresence");
    },
  },
  linux: {
    key: "linux-x86_64",
    build: ["--bundles", "appimage"],
    bundles: "release/bundle/appimage",
    download: (version) => `${NAME}_${version}_amd64.AppImage`,
    install(folder, download) {
      const app = join(OUT, "CheevoPresence.AppImage");
      cpSync(join(folder, download), app);
      chmodSync(app, 0o755);
      return app;
    },
  },
};
const platform = PLATFORMS[process.platform];

function tauri(...args) {
  const cli = join(APP, "node_modules/@tauri-apps/cli/tauri.js");
  execFileSync(process.execPath, [cli, ...args], { cwd: APP, stdio: "inherit" });
}

function build(name, version) {
  const config = {
    version,
    plugins: {
      updater: {
        pubkey: readFileSync(`${KEY}.pub`, "utf8"),
        endpoints: [`http://127.0.0.1:${PORT}/latest.json?from={{current_version}}`],
        dangerousInsecureTransportProtocol: true,
      },
    },
  };
  const bundles = join(TARGET, platform.bundles);
  rmSync(bundles, { recursive: true, force: true });
  const dev = "src-tauri/tauri.dev.conf.json";
  tauri("build", ...platform.build, "--config", dev, "--config", JSON.stringify(config));
  cpSync(bundles, join(OUT, name), { recursive: true, verbatimSymlinks: true });
}

function release(version) {
  const folder = join(OUT, "next");
  if (process.platform === "darwin") {
    execFileSync("tar", ["-czf", platform.download(), `${NAME}.app`], { cwd: folder });
  }
  const name = platform.download(version);
  const file = join(folder, name);
  tauri("signer", "sign", "-f", KEY, "-p", "", "--app-version", version, file);
  const signature = readFileSync(`${file}.sig`, "utf8");
  const url = `http://127.0.0.1:${PORT}/${encodeURIComponent(name)}`;
  const manifest = { version, platforms: { [platform.key]: { signature, url } } };
  writeFileSync(join(folder, "latest.json"), JSON.stringify(manifest));
  return folder;
}

function serve(folder) {
  const state = { tampered: false, asked: [], onAsk: () => {} };
  const server = createServer((request, response) => {
    const { pathname, searchParams } = new URL(request.url, `http://127.0.0.1:${PORT}`);
    const content = readFileSync(join(folder, decodeURIComponent(pathname)));
    if (pathname !== "/latest.json") {
      if (state.tampered) {
        content[content.length >> 1] ^= 1;
      }
      response.end(content);
      return;
    }
    response.end(content);
    state.asked.push(searchParams.get("from"));
    state.onAsk();
  });
  return new Promise((done) => {
    server.listen(PORT, "127.0.0.1", () => done({ server, state }));
  });
}

function start(app) {
  const child = spawn(app, ["--smoke-update"], { stdio: ["ignore", "pipe", "pipe"] });
  let output = "";
  child.stdout.on("data", (data) => (output += data));
  child.stderr.on("data", (data) => (output += data));
  return new Promise((done, failed) => {
    child.on("error", failed);
    child.on("exit", (code) => done({ code, output }));
  });
}

function expect(ok, what, details) {
  if (!ok) {
    console.error(`failed: ${what}`, details);
    process.exit(1);
  }
  console.log(`ok: ${what}`);
}

function asksAs(state, version, seconds) {
  return new Promise((done) => {
    const answer = () => state.asked.includes(version) && done(true);
    state.onAsk = answer;
    answer();
    setTimeout(() => done(false), seconds * 1000);
  });
}

rmSync(OUT, { recursive: true, force: true });
mkdirSync(OUT, { recursive: true });
const current = /^version = "(.+)"$/m.exec(readFileSync(join(APP, "../Cargo.toml"), "utf8"))[1];
tauri("signer", "generate", "--ci", "-p", "", "-w", KEY);
build("current", current);
build("next", NEXT);
const folder = release(NEXT);

const app = platform.install(join(OUT, "current"), platform.download(current));
expect(existsSync(app), `${current} is installed`, readdirSync(join(OUT, "current")));
const { server, state } = await serve(folder);

state.tampered = true;
const rejected = await start(app);
expect(
  rejected.code === 1 && rejected.output.includes("WrongSignature"),
  "a changed download is rejected",
  rejected,
);
expect(state.asked.join() === current, `${current} is still installed`, state.asked);

state.tampered = false;
const updating = start(app);
const updated = await asksAs(state, NEXT, 90);
expect(updated, `${NEXT} is installed and started again`, [state.asked, await updating]);
server.close();
process.exit(0);
