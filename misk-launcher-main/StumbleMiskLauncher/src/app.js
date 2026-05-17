// Tauri 2 globals injected by the runtime.
const { invoke } = window.__TAURI__.core;
const { getCurrentWindow } = window.__TAURI__.window;
const { listen } = window.__TAURI__.event;

const win = getCurrentWindow();

const GITHUB_URL = "https://github.com/wirtea";
const DISCORD_URL = "https://discord.gg/mysora";
const CHANGELOG_URL = "https://github.com/wirtea/misk-loader-files/releases";

const $ = (id) => document.getElementById(id);

document.addEventListener("DOMContentLoaded", () => {
  // Linux-specific tweaks
  const ua = navigator.userAgent || "";
  const isLinux = /Linux|X11/i.test(ua) && !/Windows/i.test(ua);
  if (isLinux) {
    const pill = $("btn-platform");
    if (pill) pill.textContent = "Linux";
    const meta = $("meta-platform");
    if (meta) meta.textContent = "Linux";
    // WebKitGTK won't composite onto a transparent window, so add an opaque
    // backing layer BEHIND the wallpaper video (z-index lower than -2 so the
    // video still shows in front of it). Also drop the rounded corners since
    // the window itself isn't really transparent on Linux.
    const back = document.createElement("div");
    back.style.cssText =
      "position:fixed;inset:0;background:#0a0d14 url('wallpaper.jpg') center/cover no-repeat;z-index:-3;pointer-events:none;";
    document.body.insertBefore(back, document.body.firstChild);
    document.body.style.borderRadius = "0";
    // Some WebKitGTK builds ignore autoplay even when muted — kick it manually.
    const v = document.getElementById("bg-video");
    if (v) {
      v.muted = true;
      const tryPlay = () => v.play().catch(() => {});
      tryPlay();
      v.addEventListener("loadeddata", tryPlay);
      v.addEventListener("canplay", tryPlay);
    }
  }

  // Window controls
  $("btn-min").addEventListener("click", () => win.minimize());
  $("btn-close").addEventListener("click", () => win.close());

  // External links — route through Tauri so they open in the user's default browser.
  const openExt = (url) => invoke("open_url", { url }).catch(() => {});
  $("brand-link").addEventListener("click", () => openExt(GITHUB_URL));
  $("link-github").addEventListener("click", () => openExt(GITHUB_URL));
  $("link-discord").addEventListener("click", () => openExt(DISCORD_URL));
  $("footer-github").addEventListener("click", () => openExt(GITHUB_URL));
  $("footer-discord").addEventListener("click", () => openExt(DISCORD_URL));
  $("btn-changelog").addEventListener("click", () => openExt(CHANGELOG_URL));
  $("btn-discord").addEventListener("click", () => openExt(DISCORD_URL));

  // Live status events from Rust
  const statusEl = $("status");
  const statusText = $("status-text");
  const fill = $("status-fill");

  const STAGES = { download: 25, steam: 50, wait: 65, detect: 70, inject: 90, done: 100, error: 100 };

  listen("status", (event) => {
    const { stage, message, level } = event.payload;
    statusEl.classList.remove("hidden", "is-ok", "is-error");
    if (level === "ok" && stage === "done") statusEl.classList.add("is-ok");
    if (level === "error") statusEl.classList.add("is-error");
    statusText.textContent = message;
    const pct = STAGES[stage] ?? 10;
    fill.style.width = pct + "%";
  });

  // Launch button
  const btn = $("btn-launch");
  btn.addEventListener("click", async () => {
    btn.setAttribute("disabled", "true");
    statusEl.classList.remove("hidden", "is-ok", "is-error");
    statusText.textContent = "Starting…";
    fill.style.width = "5%";
    try {
      await invoke("launch");
      // success → Rust will close the window after ~2s
    } catch (err) {
      statusEl.classList.add("is-error");
      statusText.textContent = String(err);
      btn.removeAttribute("disabled");
    }
  });
});
