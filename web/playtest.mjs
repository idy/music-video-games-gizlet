// Run with ./scripts/dev.sh test-web after building dist/web. Both runs use
// the shipped WebAssembly, audio, charts and Cargo's pinned gizlet-input SDK.
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { createServer } from "node:http";
import { extname, join } from "node:path";
import { chromium } from "playwright";

const sdk = process.env.GIZLET_INPUT_SDK;
if (!sdk) throw Error("Use ./scripts/dev.sh test-web or set GIZLET_INPUT_SDK to device-input/web/src");
const web = new URL("../dist/web/", import.meta.url);
const standalone = "/pulse-parade/";
const cartridge = "/play/github.com/idy/music-video-games-gizlet/v0.1.1/";
const progress = "io.github.idy.pulse-parade.progress.v1";
const chart = JSON.parse(await readFile(new URL("../assets/charts/matter.json", import.meta.url), "utf8"));
const gates = chart.notes.slice(0, 2);
assert(gates.every(n => n.lane === 1), "The opening water gates changed");
const types = {
  ".html": "text/html; charset=utf-8",
  ".css": "text/css",
  ".js": "text/javascript",
  ".wasm": "application/wasm",
  ".data": "application/octet-stream",
};

// The player owns the keys, including a custom X binding, and the save.
// Reloading the opaque frame exercises the full guest.ready handshake.
const player = `<!doctype html><meta charset="utf-8"><title>Pulse Parade test player</title>
<style>html,body,iframe{display:block;width:100%;height:100%;margin:0;border:0}</style>
<iframe id="game" name="game" sandbox="allow-scripts allow-pointer-lock" allow="autoplay" tabindex="-1"></iframe>
<script type="module">
  import { connectFrame } from "/sdk/input/1.js";
  const frame = document.querySelector("#game");
  window.saved = Object.create(null);
  window.host = connectFrame(frame, {
    config: { version: 1, keyboard: { x: ["KeyV"] } },
    storage: {
      load: () => window.saved,
      save(key, value) {
        if (value === null) delete window.saved[key];
        else window.saved[key] = value;
      },
    },
  });
  frame.src = "${cartridge}";
</script>`;

const server = createServer(async (req, res) => {
  const origin = `http://${req.headers.host}`;
  const path = new URL(req.url, origin).pathname;
  const send = (bytes, type, headers = {}) => {
    res.writeHead(200, { "Content-Type": type, "Access-Control-Allow-Origin": "*", ...headers });
    res.end(bytes);
  };
  if (path === "/player.html") return send(player, types[".html"]);
  if (path === "/favicon.ico") return res.writeHead(204).end();
  try {
    const module = /^\/sdk\/input\/(?:\d+\.\d+\.\d+\/)?([\w.-]+\.js)$/.exec(path)?.[1];
    if (module) {
      return send(await readFile(join(sdk, module === "1.js" ? "index.js" : module)), types[".js"]);
    }
    const prefix = [standalone, cartridge].find(p => path.startsWith(p));
    const file = prefix && (path.slice(prefix.length) || "index.html");
    if (file && /^[\w.-]+$/.test(file) && types[extname(file)]) {
      const headers = {};
      if (prefix === cartridge && file === "index.html") {
        headers["Content-Security-Policy"] =
          `sandbox allow-scripts allow-pointer-lock; default-src ${origin} data: blob:; ` +
          `script-src ${origin} blob: 'unsafe-inline' 'unsafe-eval' 'wasm-unsafe-eval'; ` +
          `style-src ${origin} 'unsafe-inline'; base-uri 'none'; form-action 'none'`;
      }
      return send(await readFile(new URL(file, web)), types[extname(file)], headers);
    }
  } catch (error) {
    console.error(error.message);
  }
  res.writeHead(404).end();
});

async function play(browser, origin, hosted) {
  const label = hosted ? "sandboxed player" : "standalone";
  const page = await browser.newPage({
    viewport: hosted ? { width: 768, height: 432 } : { width: 560, height: 700 },
    deviceScaleFactor: hosted ? 1 : 2, hasTouch: true, locale: "en-US",
  });
  page.setDefaultTimeout(12_000);
  const errors = [];
  page.on("pageerror", e => errors.push(e.message));
  page.on("response", r => { if (r.status() >= 400) errors.push(`${r.status()} ${r.url()}`); });
  await page.route("**/*", route => {
    const url = new URL(route.request().url());
    if (url.origin === origin || ["data:", "blob:"].includes(url.protocol)) return route.continue();
    errors.push(`Unexpected external request ${url}`);
    return route.abort();
  });

  const view = hosted ? page.frameLocator("#game") : page;
  const canvas = view.locator("#canvas");
  const screen = (name, timeout = 12_000) =>
    view.locator(`#canvas[data-screen="${name}"]`).waitFor({ timeout });
  const state = () => canvas.evaluate(c => ({
    screen: c.dataset.screen, paused: c.dataset.paused, time: Number(c.dataset.time),
    score: Number(c.dataset.score), cursor: Number(c.dataset.cursor),
  }));
  const frame = () => hosted ? page.frame({ name: "game" }) : page.mainFrame();
  const key = code => page.keyboard.press(code, { delay: 75 });
  // Let the SDK deliver a direction before confirming an unlabelled menu row.
  const move = async direction => {
    await key(direction);
    await frame().evaluate(() => new Promise(done => requestAnimationFrame(() => requestAnimationFrame(done))));
  };
  const until = time => frame().waitForFunction(t => {
    const data = document.querySelector("#canvas").dataset;
    return data.screen === "Play" && Number(data.time) >= t;
  }, time, { timeout: 30_000 });
  const saved = async expected => {
    await page.waitForFunction(({ hosted, progress, expected }) => {
      const data = JSON.parse(hosted ? window.saved[progress] ?? "null" : localStorage.getItem(progress));
      return data && Object.entries(expected).every(([k, v]) => JSON.stringify(data[k]) === JSON.stringify(v));
    }, { hosted, progress, expected });
  };
  const viewport = async (width, height) => {
    await frame().waitForFunction(([w, h]) => {
      const canvas = document.getElementById("canvas");
      const rect = canvas.getBoundingClientRect();
      const viewport = window.gizletViewport;
      return Math.abs(rect.width - w) < 1 && Math.abs(rect.height - h) < 1 &&
        viewport.pixelWidth === Math.round(rect.width * devicePixelRatio) &&
        viewport.pixelHeight === Math.round(rect.height * devicePixelRatio) &&
        canvas.width === viewport.pixelWidth && canvas.height === viewport.pixelHeight;
    }, [width, height]);
  };

  try {
    console.log(`Pulse Parade • ${label}`);
    await page.goto(origin + (hosted ? "/player.html" : standalone));
    await screen("Home", 60_000);
    if (hosted) {
      assert.equal(await view.locator("html.hosted").count(), 1);
      assert.equal(await view.locator(".grip:visible").count(), 0);
      assert.equal(await frame().evaluate(() => self.origin), "null", "Game has a non-opaque origin");
      assert(await page.evaluate(() => document.hasFocus() && document.activeElement !== document.querySelector("#game")));
      await viewport(768, 432);
    } else {
      await viewport(512, 288);
      await page.locator("#key-labels").click();
      assert.equal(await page.locator("[data-button] kbd:visible").count(), 12);
      await page.locator("#key-labels").click();
      await page.setViewportSize({ width: 420, height: 525 });
      await viewport(384, 216);
      await canvas.click();
    }

    await key("KeyO");
    await saved({ zh: true, album: 0 });
    await key(hosted ? "KeyV" : "KeyI");
    await screen("Settings");
    await move("ArrowRight");
    await key("KeyJ");
    await screen("Home");
    await saved({ zh: true, offset: 10 });
    if (hosted) {
      const navigation = page.waitForEvent("framenavigated", f => f !== page.mainFrame());
      await page.evaluate(() => { const f = document.querySelector("#game"); f.src = f.src; });
      await navigation;
    } else {
      await page.reload();
    }
    await screen("Home", 60_000);
    if (!hosted) await canvas.click();
    await key("KeyO");
    await saved({ zh: false, offset: 10 });
    console.log(`${label} • viewport, controls and restored language/timing checked`);

    if (hosted) {
      await page.evaluate(() => window.host.press("player-pad", "a"));
      try { await screen("Guide"); }
      finally { await page.evaluate(() => window.host.release("player-pad")); }
    } else {
      await page.locator('[data-button="a"]').tap();
      await screen("Guide");
    }
    await key("Enter");
    await screen("Play");
    assert.equal((await state()).score, 0);
    // The song clock, not a wall-clock sleep, decides when to tap. A second
    // water gate is available if a slow software renderer skipped the first.
    for (const gate of gates) {
      await until(gate.t - 0.34);
      await key("Space");
      await until(gate.t + 0.33);
      if ((await state()).score > 0) break;
    }
    const hit = await state();
    assert(hit.score > 0, "Neither water gate responded to the A button");
    if (!hosted) assert(hit.cursor > 0, "The standalone audio callback never advanced");
    console.log(`${label} • scored ${hit.score}, audio cursor ${hit.cursor} at ${hit.time.toFixed(2)}s`);

    await key("KeyP");
    await screen("Pause");
    const paused = await state();
    assert.equal(paused.paused, "true");
    await page.waitForTimeout(240);
    assert.deepEqual(await state(), paused, "The clock or audio continued during pause");
    await key("KeyJ");
    await screen("Play");
    await until(paused.time + 0.16);

    // Missing the following gates ends a real round without a replay flag.
    await screen("Results", 90_000);
    await saved({ best: [hit.score, 0, 0] });
    await key("Enter");
    await screen("Play");
    await until(0.12);
    assert.equal((await state()).score, 0, "Restart carried the old score");
    await key("KeyP");
    await screen("Pause");
    await move("ArrowUp");
    await key("Space");
    await screen("Home");
    await key("KeyP");
    await screen("Film");
    await frame().waitForFunction(() => Number(document.querySelector("#canvas").dataset.time) > 0.3);
    const film = await state();
    assert(film.cursor > 0, "Lanterns does not advance with its score");
    await key("KeyP");
    await screen("Play");
    await until(0.12);
    await key("KeyP");
    await screen("Pause");
    await move("ArrowUp");
    await key("Space");
    await screen("Home");
    console.log(`${label} • Lanterns, skip, play, pause and exit checked`);
    assert.deepEqual(errors, []);
    console.log(`${label} • pause, resume, results, best score, restart and exit checked`);
  } catch (error) {
    console.error(label, await state().catch(() => "Canvas unavailable"), errors);
    throw error;
  } finally {
    await page.close();
  }
}

await new Promise(resolve => server.listen(0, "127.0.0.1", resolve));
let browser;
try {
  const origin = `http://127.0.0.1:${server.address().port}`;
  browser = await chromium.launch({ args: ["--use-gl=angle", "--use-angle=swiftshader", "--enable-unsafe-swiftshader"] });
  await play(browser, origin, false);
  await play(browser, origin, true);
} finally {
  await browser?.close();
  server.close();
}
