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
const cartridge = "/play/github.com/idy/music-video-games-gizlet/v0.1.7/";
const progress = "io.github.idy.pulse-parade.progress.v1";
const chart = JSON.parse(await readFile(new URL("../assets/charts/matter.json", import.meta.url), "utf8"));
const battle = JSON.parse(await readFile(new URL("../assets/tracks/004.json", import.meta.url), "utf8"));
const library = JSON.parse(await readFile(new URL("../assets/library.json", import.meta.url), "utf8"));
const systemOf = song => library.systems.findIndex((s, i) => i > 0 && s.tracks.includes(song));
const gates = chart.notes.slice(0, 2);
assert(gates.every(n => n.lane === 1), "The opening water gates changed");
const types = {
  ".html": "text/html; charset=utf-8",
  ".css": "text/css",
  ".js": "text/javascript",
  ".wasm": "application/wasm",
  ".data": "application/octet-stream",
};

// The player owns the keys, including custom X/Y bindings, and the save.
// Reloading the opaque frame exercises the full guest.ready handshake.
const player = `<!doctype html><meta charset="utf-8"><title>STEM Music Battle test player</title>
<style>html,body,iframe{display:block;width:100%;height:100%;margin:0;border:0}</style>
<iframe id="game" name="game" sandbox="allow-scripts allow-pointer-lock" allow="autoplay" tabindex="-1"></iframe>
<script type="module">
  import { connectFrame } from "/sdk/input/1.js";
  const frame = document.querySelector("#game");
  window.saved = Object.create(null);
  window.host = connectFrame(frame, {
    config: { version: 1, keyboard: { x: ["KeyV"], y: ["KeyN"] } },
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
  const bootTimeout = 150_000; // The whole offline music catalogue is preloaded.
  const page = await browser.newPage({
    viewport: hosted ? { width: 768, height: 432 } : { width: 560, height: 700 },
    deviceScaleFactor: hosted ? 1 : 2, hasTouch: true, locale: "en-US",
  });
  page.setDefaultTimeout(12_000);
  page.setDefaultNavigationTimeout(bootTimeout);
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
  const frame = () => hosted ? page.frame({ name: "game" }) : page.mainFrame();
  const state = () => canvas.evaluate(c => ({
    choice: Number(c.dataset.choice), offset: Number(c.dataset.offset),
    screen: c.dataset.screen, paused: c.dataset.paused, time: Number(c.dataset.time),
    score: Number(c.dataset.score), cursor: Number(c.dataset.cursor),
    mode: Number(c.dataset.mode), sorted: c.dataset.sorted, stars: Number(c.dataset.stars),
    system: Number(c.dataset.system), album: Number(c.dataset.album), preview: c.dataset.preview,
    previewPaused: c.dataset.previewPaused, previewTime: Number(c.dataset.previewTime),
  }));
  // Acknowledge the highlighted game, song, sort order and audition together.
  // A stale preview from the previous row cannot satisfy this check.
  const selected = (name, mode, album, { preview = false, paused = false, seconds = 0, sorted = false } = {}) =>
    frame().waitForFunction(expect => {
      const d = document.querySelector("#canvas").dataset;
      return d.screen === expect.name && Number(d.mode) === expect.mode &&
        Number(d.system) === expect.system && Number(d.album) === expect.album &&
        d.sorted === String(expect.sorted) && d.preview === String(expect.preview) &&
        d.previewPaused === String(expect.paused) &&
        (!expect.preview ? Number(d.previewTrack) === -1 :
          Number(d.previewTrack) === expect.album && Number(d.previewTime) >= expect.seconds);
    }, { name, mode, album, system: systemOf(album), preview, paused, seconds, sorted });
  const key = code => page.keyboard.press(code, { delay: 75 });
  const x = hosted ? "KeyV" : "KeyI";
  const y = hosted ? "KeyN" : "KeyU";
  // A timed keyup can land after menu repeat on a slow software renderer.
  // The SDK latches a same-tick press even after its source is released.
  const direction = code => {
    if (!hosted) return page.keyboard.press(code);
    const buttons = {
      ArrowUp: "up", ArrowDown: "down", ArrowLeft: "left", ArrowRight: "right",
      KeyQ: "l1", KeyE: "r1",
    };
    assert(buttons[code], `No host button for ${code}`);
    return page.evaluate(button => {
      window.host.press("menu-tap", button);
      window.host.release("menu-tap");
    }, buttons[code]);
  };
  const listen = (name, mode, album, seconds = 0.10, sorted = false) =>
    selected(name, mode, album, { preview: true, seconds, sorted });
  const select = async (code, name, mode, album, sorted = false) => {
    await direction(code);
    await listen(name, mode, album, 0.10, sorted);
  };
  const openSongs = async (mode, album) => {
    await key("Enter");
    await screen("Songs");
    await listen("Songs", mode, album);
  };
  const backHome = async (mode, album) => {
    await key("KeyJ");
    await selected("Home", mode, album);
  };
  const pauseResume = async (name, mode, album) => {
    await listen(name, mode, album, 0.55);
    await key(x);
    await selected(name, mode, album, { preview: true, paused: true });
    const pausedAt = (await state()).previewTime;
    assert(pausedAt >= 0.55, "Pausing reset the audition");
    await page.waitForTimeout(240);
    assert.equal((await state()).previewTime, pausedAt, "Audition advanced while paused");
    await key(x);
    await listen(name, mode, album, 0);
    assert((await state()).previewTime >= pausedAt, "Resuming restarted the song");
    await listen(name, mode, album, pausedAt + 0.12);
  };
  const checkSort = async (mode, album) => {
    const before = await state();
    assert(Number.isInteger(before.stars) && before.stars >= 1 && before.stars <= 5);
    await key(y);
    await listen("Songs", mode, album, 0.10, true);
    assert.equal((await state()).stars, before.stars, "Sorting changed the selected song's difficulty");
    // Move toward the middle to avoid wrapping at either end of the ranked list.
    const easier = before.stars > 1;
    await direction(easier ? "ArrowUp" : "ArrowDown");
    await frame().waitForFunction(old => {
      const d = document.querySelector("#canvas").dataset;
      return d.screen === "Songs" && d.sorted === "true" && Number(d.album) !== old &&
        d.previewTrack === d.album && Number(d.previewTime) >= 0.10;
    }, album);
    const next = await state();
    assert.equal(next.mode, mode);
    assert.equal(next.system, systemOf(next.album));
    assert(next.stars >= 1 && next.stars <= 5);
    assert(easier ? next.stars <= before.stars : next.stars >= before.stars,
      "The ranked list moved in the wrong direction");
    await select(easier ? "ArrowDown" : "ArrowUp", "Songs", mode, album, true);
    await key(y);
    await listen("Songs", mode, album);
  };
  // Wait for the actual highlighted row or calibration value before confirming.
  const move = async (code, attribute, value) => {
    await direction(code);
    await view.locator(`#canvas[data-${attribute}="${value}"]`).waitFor();
  };
  const exitSong = async (destination, mode, album) => {
    await key("KeyP");
    await screen("Pause");
    await move("ArrowUp", "choice", 2);
    await key("Space");
    if (destination === "Songs") await listen("Songs", mode, album);
    else await selected("Home", mode, album);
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
    console.log(`STEM Music Battle • ${label}`);
    await page.goto(origin + (hosted ? "/player.html" : standalone));
    await screen("Home", bootTimeout);
    await selected("Home", 0, 3);
    if (hosted) {
      assert.equal(await view.locator("html.hosted").count(), 1);
      assert.equal(await view.locator(".grip:visible").count(), 0);
      assert.equal(await frame().evaluate(() => self.origin), "null", "Game has a non-opaque origin");
      assert(await page.evaluate(() => document.hasFocus() && document.activeElement !== document.querySelector("#game")));
      await viewport(768, 432);
      await page.setViewportSize({ width: 640, height: 480 });
      await viewport(640, 480);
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
    await saved({ zh: true, planet: 0, system: 1, album: 3, picks: [3, 0, 1, 2] });
    await selected("Home", 0, 3);
    await key(x);
    await listen("Home", 0, 3);
    await key(y);
    await screen("Settings");
    assert.equal((await state()).preview, "false", "Audition continued in settings");
    await move("ArrowRight", "offset", 10);
    await key("KeyJ");
    await selected("Home", 0, 3);
    await saved({ zh: true, offset: 10 });

    // Each planet selects a game and auditions that game's remembered song.
    // Moving away while paused must start the next song unpaused.
    await select("ArrowRight", "Home", 1, 0);
    await pauseResume("Home", 1, 0);
    await select("ArrowDown", "Home", 2, 1);
    await key(x);
    await selected("Home", 2, 1, { preview: true, paused: true });
    await select("KeyE", "Home", 3, 2);
    await select("KeyQ", "Home", 2, 1);
    await openSongs(2, 1);
    await key("Enter");
    await selected("Guide", 2, 1);
    await direction("ArrowRight");
    await selected("Guide", 2, 1);
    await key(y);
    await until(0.3);
    await selected("Play", 2, 1);
    await exitSong("Songs", 2, 1);
    await backHome(2, 1);
    await select("ArrowUp", "Home", 1, 0);
    await select("ArrowLeft", "Home", 0, 3);

    await openSongs(0, 3);
    await select("ArrowRight", "Songs", 0, 26);
    await select("ArrowLeft", "Songs", 0, 3);
    await select("KeyE", "Songs", 0, 26);
    await select("KeyQ", "Songs", 0, 3);
    await select("ArrowDown", "Songs", 0, 4);
    await pauseResume("Songs", 0, 4);
    await checkSort(0, 4);
    await key("Enter");
    await selected("Guide", 0, 4);
    await key("KeyJ");
    await listen("Songs", 0, 4);
    await backHome(0, 4);

    // Persist a non-default planet and pick, independently of Battle's song.
    await select("ArrowLeft", "Home", 3, 2);
    await openSongs(3, 2);
    await select("ArrowDown", "Songs", 3, 48);
    await backHome(3, 48);
    const remembered = { offset: 10, planet: 3, system: 4, album: 48, picks: [4, 0, 1, 48] };
    await saved({ zh: true, ...remembered });

    if (hosted) {
      const navigation = page.waitForEvent("framenavigated", {
        predicate: f => f !== page.mainFrame(), timeout: bootTimeout,
      });
      await page.evaluate(() => { const f = document.querySelector("#game"); f.src = f.src; });
      await navigation;
    } else {
      await page.reload();
    }
    await screen("Home", bootTimeout);
    await selected("Home", 3, 48);
    if (!hosted) await canvas.click();
    await key("KeyO");
    await saved({ zh: false, ...remembered });
    console.log(`${label} • controls, previews, difficulty order and restored game/song/language/timing checked`);

    // A non-classic Penguin song and Battle's independent selection must
    // both survive the reload. Demo input comes from the selected game.
    await openSongs(3, 48);
    await key("Enter");
    await selected("Guide", 3, 48);
    await key(x);
    await listen("Guide", 3, 48);
    await key("Space");
    await listen("Guide", 3, 48);
    await key(x);
    await selected("Guide", 3, 48);
    await key(y);
    await until(0.12);
    await selected("Play", 3, 48);
    await exitSong("Songs", 3, 48);
    await backHome(3, 48);
    await select("ArrowRight", "Home", 0, 4);
    await openSongs(0, 4);
    await key("Enter");
    await selected("Guide", 0, 4);
    await key(x);
    await listen("Guide", 0, 4);
    await key("Space");
    await listen("Guide", 0, 4);
    await key(x);
    await selected("Guide", 0, 4);
    await key(y);
    await selected("Play", 0, 4);
    await until(battle.notes[0].t + 0.12);
    assert((await state()).score > 0, "The Battle demo missed its opening note");
    await exitSong("Songs", 0, 4);
    await backHome(0, 4);
    console.log(`${label} • adapted Penguin song, Battle demo and song selection checked`);

    await select("ArrowRight", "Home", 1, 0);
    await openSongs(1, 0);
    if (hosted) {
      await page.evaluate(() => window.host.press("player-pad", "a"));
      try { await screen("Guide"); }
      finally { await page.evaluate(() => window.host.release("player-pad")); }
    } else {
      await page.locator('[data-button="a"]').tap();
      await screen("Guide");
    }
    await selected("Guide", 1, 0);
    // Preview all four bodies. The actual run must still begin as water.
    for (const code of ["ArrowDown", "ArrowLeft", "ArrowUp", "ArrowRight"]) {
      await direction(code);
      await page.waitForTimeout(285);
      await selected("Guide", 1, 0);
    }
    await key("Enter");
    await selected("Play", 1, 0);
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
    await exitSong("Songs", 1, 0);
    await backHome(1, 0);
    await select("ArrowLeft", "Home", 0, 4);
    await key("KeyP");
    await screen("Film");
    await frame().waitForFunction(() => Number(document.querySelector("#canvas").dataset.time) > 0.3);
    const film = await state();
    assert.equal(film.preview, "false", "Audition continued into Lanterns");
    assert(film.cursor > 0, "Lanterns does not advance with its score");
    await key("KeyP");
    await screen("Play");
    await until(0.12);
    await exitSong("Home", 0, 4);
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
