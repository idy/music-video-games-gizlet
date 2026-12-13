const canvas = document.querySelector("canvas");
const statusText = document.querySelector("#status");
var Module = {
  canvas,
  setStatus(message) {
    if (canvas.dataset.screen || !message) return;
    const counts = message.match(/([0-9]+)\/([0-9]+)/);
    const progress = counts && Number(counts[2]) ? "  " + Math.min(100, Math.floor(100 * Number(counts[1]) / Number(counts[2]))) + "%" : "";
    statusText.textContent = (navigator.language.startsWith("zh") ? "正在载入音乐宇宙" : "Loading STEM Music Battle") + progress;
  },
  onAbort(reason) {
    statusText.hidden = false;
    statusText.textContent = `Game could not start: ${reason}`;
  },
};
globalThis.pulseScreen = function (screen, paused = false) {
  if (screen !== "Play" && screen !== "Film" && screen !== "Songs" && screen !== "Home") audioGate.hidden = true;
  canvas.dataset.paused = String(paused);
  // Inside the gizlet.io player the player page keeps the focus and reads the keys.
  if (!canvas.dataset.screen && !globalThis.gizletInput?.hosted) canvas.focus();
  canvas.dataset.screen = screen;
  statusText.hidden = true;
};

// A sandboxed player can deliver gamepad events before the audio device
// receives a user gesture. Wait for permission without consuming any notes.
const audioGate = document.createElement("button");
audioGate.type = "button";
audioGate.id = "sound-gate";
audioGate.hidden = true;
canvas.parentNode.append(audioGate);
globalThis.pulseHideGate = () => { audioGate.hidden = true; };
const audioDevice = () => globalThis.miniaudio?.devices?.find(d => d?.webaudio)?.webaudio;
globalThis.pulseAudioReady = function (zh) {
  const ctx = audioDevice();
  const blocked = ctx && (ctx.state === "suspended" || ctx.state === "interrupted");
  if (blocked && audioGate.hidden) audioGate.textContent = zh ? "▶  点这里开启音乐" : "▶  Tap here for music";
  audioGate.hidden = !blocked;
  return !blocked;
};
audioGate.addEventListener("pointerdown", event => event.preventDefault());
audioGate.addEventListener("click", () => {
  const ctx = audioDevice();
  if (ctx) ctx.resume().then(() => { audioGate.hidden = true; });
});
