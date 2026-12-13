addToLibrary({
  pulse_audio_ready(zh) { return globalThis.pulseAudioReady(zh) ? 1 : 0; },
  pulse_zh() { return navigator.language.startsWith("zh") ? 1 : 0; },
  pulse_active() { return globalThis.gizletInput.active() ? 1 : 0; },
  pulse_state(name, time, score, cursor, system, album, preview, previewTrack, previewPaused, previewTime, choice, offset, mode, sorted, stars) {
    const game = Module.canvas;
    game.dataset.mode=String(mode);game.dataset.sorted=String(!!sorted);game.dataset.stars=String(stars);
    game.dataset.system=String(system); game.dataset.album=String(album); game.dataset.preview=String(!!preview);
    game.dataset.choice = String(choice); game.dataset.offset = String(offset);
    game.dataset.previewTrack = String(previewTrack);
    if (previewTrack < 0 && (game.dataset.screen === "Home" || game.dataset.screen === "Songs")) globalThis.pulseHideGate();
    game.dataset.previewPaused = String(!!previewPaused); game.dataset.previewTime = String(previewTime);
    game.dataset.time = String(time); game.dataset.score = String(score); game.dataset.cursor = String(cursor);
    const value = UTF8ToString(name);
    if (game.dataset.screen !== value) globalThis.pulseScreen(value, value === "Pause" || value === "Hold");
  },
  pulse_screen_pixels(axis) {
    const viewport = globalThis.gizletViewport;
    if (viewport) return axis === 0 ? viewport.pixelWidth : viewport.pixelHeight;
    const canvas = document.querySelector("#canvas");
    const size = axis === 0 ? canvas.clientWidth : canvas.clientHeight;
    return Math.max(1, Math.round(size * (globalThis.devicePixelRatio || 1)));
  },
  pulse_restore_save__deps: ["$FS"],
  pulse_restore_save() {
    try {
      // gizlet-input keeps saves: in the gizlet.io player, which holds them for the sandboxed game, or in localStorage.
      const progress = globalThis.gizletInput.storage.getItem("io.github.idy.pulse-parade.progress.v1");
      if (progress !== null) {
        FS.mkdirTree("/save");
        FS.writeFile("/save/progress.txt", progress);
      }
    } catch (error) { console.warn("Could not restore Pulse Parade progress", error.message); }
  },
  pulse_flush_save__deps: ["$FS"],
  pulse_flush_save() {
    try {
      globalThis.gizletInput.storage.setItem("io.github.idy.pulse-parade.progress.v1", FS.readFile("/save/progress.txt", { encoding: "utf8" }));
      return 1;
    } catch { return 0; }
  }
});
