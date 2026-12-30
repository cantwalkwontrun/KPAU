"use strict";
const $ = (id) => document.getElementById(id);
const esc = (s) =>
  String(s ?? "").replace(
    /[&<>"']/g,
    (c) =>
      ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[
        c
      ],
  );
const paths = {
  info: "M21 12a9 9 0 1 1-18 0 9 9 0 1 1 18 0M12 11v5m0-9v.3",
  arrow: "M4 12h16m-6-6 6 6-6 6",
  discover: "M21 12a9 9 0 1 1-18 0 9 9 0 1 1 18 0M16 8l-2.6 5.4L8 16l2.6-5.4Z",
  removed: "M4 5h16v4H4zM6 9v11h12V9M12 17v-5m-3 3 3-3 3 3",
  more: "M5 12a.7.7 0 1 1-1.4 0 .7.7 0 1 1 1.4 0m7.7 0a.7.7 0 1 1-1.4 0 .7.7 0 1 1 1.4 0m7.7 0a.7.7 0 1 1-1.4 0 .7.7 0 1 1 1.4 0",
  external: "M10 5H4v15h15v-6M13 4h7v7M20 4 9 15",
  trash: "M3 6h18M9 6V3h6v3M5 6l1 15h12l1-15M10 10v7m4-7v7",
  right: "m9 5 7 7-7 7",
  scan: "M3 18V5h7l3 3h8v4M3 18h6m10-2a3.5 3.5 0 1 1-7 0 3.5 3.5 0 0 1 7 0m-1 3 3 3",
  flash: "M14 2 4 14h7l-1 8 10-12h-7Z",
  keyboard:
    "M3 5h18v14H3zM7 9h.1m3 0h.1m3 0h.1m3 0h.1M7 12h.1m3 0h.1m3 0h.1m3 0h.1M9 15h6",
  plugins: "M4 4h6v6H4z M14 4h6v6h-6z M4 14h6v6H4z M14 14h6v6h-6z",
  updates:
    "M5 8a8 8 0 0 1 14-2l2 3m0-5v5h-5M19 16a8 8 0 0 1-14 2l-2-3m0 5v-5h5",
  history: "M3 11a9 9 0 1 1 2 7M3 5v6h6m3-4v6l4 2",
  settings:
    "M10 3h4l.7 2.5 2 .9 2.3-1.1 2 3.4-1.9 1.8v3L21 15.3l-2 3.4-2.3-1.1-2 .9L14 21h-4l-.7-2.5-2-.9L5 18.7l-2-3.4 1.9-1.8v-3L3 8.7l2-3.4 2.3 1.1 2-.9z M15 12a3 3 0 1 1-6 0 3 3 0 1 1 6 0",
  plus: "M12 4v16M4 12h16",
  search: "M17 10a7 7 0 1 1-14 0 7 7 0 1 1 14 0 M15 15l6 6",
  clock: "M21 12a9 9 0 1 1-18 0 9 9 0 0 1 18 0M12 7v5l4 2",
  go: "M12 3v12m-5-5 5 5 5-5M4 15v5h16v-5",
  check: "m5 12 5 5L20 6",
  folder: "M3 19V5h7l3 3h8v11zM3 10h18",
  cube: "M12 2l9 5v10l-9 5-9-5V7zM3 7l9 5 9-5M12 12v10M8 4l9 5",
  shield: "M12 2 4 5v6q0 7 8 11 8-4 8-11V5zM8 12l3 3 5-6",
  branch:
    "M6 8a2.5 2.5 0 1 1 .1 0M18 8a2.5 2.5 0 1 1 .1 0M6 21a2.5 2.5 0 1 1 .1 0M6 8v8M18 8q0 6-7 6H6",
  notes: "M6 3h9l4 4v14H6zM10 11h5M10 15h5",
  x: "M6 6l12 12M18 6 6 18",
  key: "M15 3a6 6 0 1 1-2 12l-2 2h-1v2H7v2H3v-4l6-6A6 6 0 0 1 15 3M16 8h1",
  bell: "M5 11a7 7 0 0 1 14 0v4l2 2H3l2-2zM10 20q2 2 4 0",
  alert: "M12 4 2 21h20zM12 10v4m0 3v.1",
  sun: "M17 12a5 5 0 1 1-10 0 5 5 0 1 1 10 0M12 2v2m0 16v2M2 12h2m16 0h2M5 5l1 1m12 12 1 1M5 19l1-1M18 6l1-1",
};
const ico = (k, n = 18) =>
  `<svg width="${n}" height="${n}" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="${paths[k]}"/></svg>`;
const btn = (id, text, icon = "", cls = "", tip = "") =>
  `<button data-do="${id}" class="${cls}" ${tip ? 'title="' + esc(tip) + '" aria-label="' + esc(tip) + '"' : ""}>${icon ? ico(icon, 17) : ""}${text}</button>`;
const opts = (list, value) =>
  list
    .map(
      ([v, n]) =>
        `<option value="${esc(v)}" ${String(v) === String(value) ? "selected" : ""}>${esc(n)}</option>`,
    )
    .join("");
const pluginNames = {
  "fluenttheme.dll": "Fluent Theme",
  "faviconextractor.dll": "Favicon Extractor",
  "keepasspluginupdates.dll": "KeePass Plugin Updates",
  "haveibeenpwnedplugin.dll": "Have I Been Pwned",
  "customicondashboarderplugin.dll": "Custom Icon Dashboarder",
  "qrcodegenerator.plgx": "QR Code Generator",
  "yetanotherfavicondownloader.plgx": "Yet Another Favicon Downloader",
};
const nameOf = (f) =>
  pluginNames[f.toLowerCase()] ||
  f
    .replace(/\.(dll|plgx)$/i, "")
    .replace(/([a-z])([A-Z])/g, "$1 $2")
    .replace("Kee Pass", "KeePass");
function tile(f, big = false) {
  const [i, c] = /qr|dashboard/i.test(f)
    ? ["plugins", /qr/i.test(f) ? "teal" : "gold"]
    : /favicon/i.test(f)
      ? ["go", ""]
      : /pwned/i.test(f)
        ? ["shield", "teal"]
        : /fluent|theme|color/i.test(f)
          ? ["theme", "purple"]
          : /otp|key|agent/i.test(f)
            ? ["key", "teal"]
            : /update/i.test(f)
              ? ["updates", ""]
              : /type/i.test(f)
                ? ["keyboard", "gold"]
                : /hello|pass/i.test(f)
                  ? ["shield", ""]
                  : ["cube", "gold"];
  const paint =
    '<svg viewBox="0 0 40 40" aria-hidden="true"><path fill="#362288" d="m10 25 9-10 8 7-8 10-13 3z"/><path fill="#fff" d="M15 18 29 5q3-3 6 0t0 6L23 26Z"/><path fill="#8beaff" d="m15 18 8 8-4 4-8-8z"/><path fill="#ffb5ec" d="M13 22q-5-1-6 6 0 4-4 5 12 3 16-5z"/><path fill="#fff" opacity=".68" d="M4 33q5-1 6-6t5-3l-2-2q-5-1-6 6 0 4-3 5Z"/></svg>';
  return `<span class="tile ${c} ${big ? "large" : ""}">${i === "theme" ? paint : ico(i, big ? 28 : 21)}</span>`;
}
const modes = { ask: "Ask first", auto: "Automatic", off: "Disabled" };
const rowKey = (x) => (x.folder ? x.folder + "\\" + x.file : x.file);
function status(x) {
  if (x.folder) {
    if (x.manual?.error) return ["Check failed", "bad"];
    if (x.bundle && x.newer) return ["Review ZIP", "info", "reviewBundle"];
    if (x.newer) return ["View update", "info", "openWebsite"];
    if (!x.manual) return ["In subfolder", ""];
    if (!x.manual.latest) return ["Not checked", ""];
    return x.current ? ["Up to date", "good"] : ["Check version", "warn"];
  }
  if (x.missing) return ["File missing", "bad"];
  if (!x.rule) return x.hint ? ["Recognised", "info"] : ["Not tracked", ""];
  if (x.rule.mode === "off") return ["Disabled", ""];
  if (x.changed) return ["Review file", "warn"];
  if (x.rule.error) return ["Check failed", "bad"];
  if (x.pending) return ["Update ready", "info", "update"];
  if (!x.rule.latest) return ["Not checked", ""];
  return ["Up to date", "good"];
}
const ver = (v) => esc(v?.replace(/^v(?=\d)/i, "") || "—");
const field = (k, v) =>
  `<div class="field"><span>${k}</span><strong class="clip" title="${esc(v)}">${esc(v || "—")}</strong></div>`;
