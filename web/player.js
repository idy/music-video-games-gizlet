const canvas = document.querySelector("canvas");
const statusText = document.querySelector("#status");
var Module = {
  canvas,
  onAbort(reason) {
    statusText.hidden = false;
    statusText.textContent = `Game could not start: ${reason}`;
  },
};
globalThis.pulseScreen = function (screen, paused = false) {
  if (screen !== "Play" && screen !== "Film") audioGate.hidden = true;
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
