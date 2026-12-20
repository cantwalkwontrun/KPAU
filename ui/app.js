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
  release: "M13 3.6A8.7 8.7 0 1 0 20.4 12M11.7 16V8.5m-3.3 3.3 3.3-3.3 3.3 3.3",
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
let pendingOp,
  draft,
  checkedApp = false,
  partial = false;
let S,
  page = "plugins",
  selected = "",
  query = "",
  filter = "all",
  working = false,
  callback,
  timer;
let dialog = $("modal"),
  scheme = matchMedia("(prefers-color-scheme: dark)");
let checkTimer;
function scheduleNext() {
  clearTimeout(checkTimer);
  if (
    !S.hours ||
    (S.service !== "running" && !["missing", "ready"].includes(S.task)) ||
    !S.items.some((x) => x.rule && x.rule.mode !== "off")
  )
    return;
  const seconds =
    S.task === "ready"
      ? S.hours * 3600
      : Math.max(5, S.due_in ?? S.hours * 3600);
  checkTimer = setTimeout(
    checkWhileOpen,
    S.service === "running" ? 60000 : seconds * 1000,
  );
}
function checkWhileOpen() {
  if (
    working ||
    draft ||
    dialog.open ||
    !menu.hidden ||
    document.activeElement?.matches("input,select,textarea")
  ) {
    checkTimer = setTimeout(checkWhileOpen, 60000);
    return;
  }
  send("foreground", { service: S.service, last_report: S.last_report });
}
function send(op, extra = {}, done) {
  if (working) return;
  working = true;
  const quiet = op === "foreground" && S.service === "running";
  if (!quiet) $("main").inert = true;
  callback = done;
  pendingOp = op;
  $("toast").textContent = "";
  const tip =
    {
      prepareBundle: "Verifying the ZIP and installed folder…",
      exitForBundle: "Asking KeePass to close…",
      installBundle: "Updating the plugin folder…",
      prepareInstall: "Downloading and checking the release…",
      installPlugin: "Installing and setting up updates…",
      exitForInstall: "Asking KeePass to close…",
      prepareRecovery: "Checking recovery source…",
      recoverPlugin: "Verifying and installing…",
      catalogue: "Loading the KeePass directory…",
      openEntry: "Opening the KeePass listing…",
      prepareUpdate: "Checking KeePass…",
      closeKeePass: "Asking KeePass to exit…",
      openPlugins: "Opening Plugins folder…",
      openWebsite: "Opening website…",
      removePlugin: "Moving plugin to the recovery folder…",
      check: "Checking releases…",
      foreground: "Checking plugin releases…",
      update: "Verifying and installing…",
      restore: "Restoring backup…",
      probe: "Looking up releases…",
      rule: "Saving source…",
      appCheck: "Checking for KPAU updates…",
      appInstall: "Verifying and installing KPAU…",
    }[op] || "Working…";
  if (dialog.open && op !== "exitStatus") {
    $("error").textContent = "";
    $("progress").textContent = tip;
    $("progress").className = "load muted";
    dialog.querySelectorAll("button").forEach((b) => (b.disabled = true));
  } else if (!dialog.open) {
    $("busy").hidden = quiet;
    $("busy").textContent = tip;
  }
  const message = JSON.stringify({ op, ...extra });
  if (new TextEncoder().encode(message).length >= 60000)
    return window.receive({ error: "Request too large. Shorten the input." });
  window.ipc.postMessage(message);
}
function toast(t, error = false) {
  clearTimeout(timer);
  const box = $("toast");
  box.classList.toggle("problem", error);
  box.innerHTML = ico(error ? "alert" : "bell", 18);
  box.append(document.createTextNode(t));
  timer = setTimeout(() => ($("toast").textContent = ""), 5200);
}
window.receive = (r) => {
  working = false;
  $("main").inert = false;
  $("busy").hidden = true;
  if (dialog.open) {
    $("progress").textContent = "";
    $("progress").className = "";
    dialog.querySelectorAll("button").forEach((b) => (b.disabled = false));
  }
  const op = pendingOp;
  pendingOp = null;
  const done = callback;
  callback = null;
  if (op === "exitStatus" && (!waiting || !dialog.open)) {
    refreshPartial();
    return;
  }
  if (r.unchanged) {
    scheduleNext();
    return;
  }
  if (r.history) S.history = r.history;
  if (r.error) {
    if (op === "openPlugins") window.ipc.postMessage("tray:show");
    if (op === "foreground") checkTimer = setTimeout(checkWhileOpen, 60000);
    if (op === "settings" && page === "settings") {
      const partial =
        r.saved && Object.keys(r.saved).some((k) => S[k] !== r.saved[k]);
      if (r.saved) {
        Object.assign(S, r.saved);
        scheduleNext();
        render();
      }
      $("saveError").textContent =
        (partial
          ? "Some options were switched off. Review the remaining changes. "
          : "Could not save settings. ") + r.error;
      $("saveError").focus();
      return;
    }
    if (op === "exitStatus") {
      retryAfterWait();
    }
    if (dialog.open && $("installList")) {
      const retry = dialog.querySelector("[data-do=install]");
      if (retry) retry.textContent = "Retry";
    }
    if (dialog.open) {
      $("error").textContent = r.error;
      $("error").scrollIntoView({ block: "nearest" });
    } else if (!S) {
      $("main").innerHTML =
        `<div class="center"><p class="error">${esc(r.error)}</p>${btn("refresh", "Try again")}</div>`;
    } else toast(r.error, true);
    return;
  }
  if (r.preferences) {
    Object.assign(S, r.preferences);
    scheduleNext();
    syncDraft(null);
    render();
    $("settingsTitle")?.focus();
  }
  if (op === "appCheck" && r.appUpdate) return showAppUpdate(r.appUpdate);
  if (r.state) {
    const entriesScroll = $("entries")?.scrollTop;
    const scroll = $("prefsBody")?.scrollTop;
    S = r.state;
    scheduleNext();
    render();
    if (entriesScroll && $("entries")) $("entries").scrollTop = entriesScroll;
    if (scroll && $("prefsBody")) $("prefsBody").scrollTop = scroll;
    if (!checkedApp) {
      checkedApp = true;
      if (S.auto_app) send("appCheck");
    }
  }
  if (done) done(r);
  else if (dialog.open) dialog.close();
  if (r.message && !working) toast(r.message);
};
function colors() {
  const dark = S.theme === "dark" || (S.theme === "system" && scheme.matches);
  const el = document.documentElement;
  el.classList.toggle("dark", dark);
  el.style.setProperty("--accent", dark ? "#80ceff" : "#0866bc");
  if (/^#[\da-f]{6}$/i.test(S.accent)) {
    const rgb = S.accent
      .slice(1)
      .match(/../g)
      .map((v) => parseInt(v, 16));
    const luminance = () =>
      rgb
        .map((c) => c / 255)
        .map((c) =>
          c <= 0.04045 ? c / 12.92 : Math.pow((c + 0.055) / 1.055, 2.4),
        )
        .reduce((n, c, i) => n + c * [0.2126, 0.7152, 0.0722][i], 0);
    for (
      let i = 0;
      i < 24 && (dark ? luminance() < 0.51 : luminance() > 0.14);
      i++
    )
      rgb.forEach(
        (c, j) => (rgb[j] = Math.round(dark ? c + (255 - c) * 0.12 : c * 0.88)),
      );
    el.style.setProperty("--accent", "rgb(" + rgb.join(",") + ")");
  }
}
scheme.onchange = () => {
  if (S) colors();
};
const hours = () =>
  S.hours === 24
    ? "Daily"
    : S.hours === 1
      ? "Hourly"
      : S.hours
        ? "Every " + S.hours + " hours"
        : "Manual checks";
function renderFooter() {
  $("foot").innerHTML =
    `${ico("folder", 15)}<span class="clip" title="${esc(S.root)}">${S.root && !S.issue ? "KeePass " + esc(S.kp) + (S.running ? "  •  Running" : "  •  Closed") : "No installation selected"}</span><span class="spacer"></span>${S.checked ? "Last check  " + esc(S.checked) : "No checks yet"}`;
}
function isTracked(item) {
  return item.rule && item.rule.mode !== "off" && !item.missing;
}
function canCheckPlugins() {
  return S.root && !S.issue && S.items.some((i) => i.manual || isTracked(i));
}
function render() {
  hideMenu();
  colors();
  const ready = S.items.filter((i) => i.pending).length;
  const count = ready + S.items.filter((i) => i.newer).length;
  const canTrack = S.items.some((i) => !i.folder && !i.missing);
  const nav = (id, n, v) =>
    `<button data-do="${id}" class="nav ${page === id ? "active" : ""}" ${page === id ? 'aria-current="page"' : ""}>${ico(id, 19)}${n}${v != null ? `<span class="counter">${v}</span>` : ""}</button>`;
  $("nav").innerHTML =
    nav("plugins", "Plugins", S.items.length) +
    nav("updates", "Updates", count || null) +
    nav("discover", "Discover") +
    nav("removed", "Removed", S.removed?.length || null) +
    nav("history", "Activity");
  $("sched").innerHTML =
    `<button data-do="settings" class="schedule"><span class="savedLabel">${scheduleLabel()}</span><span class="row">${ico("clock", 16)}${S.hours && S.service !== "running" && !["ready", "missing"].includes(S.task) ? "Paused" : hours()}<span class="spacer"></span>${ico("right", 14)}</span><small>${activeSummary()}</small></button>`;
  $("preferences").innerHTML = nav("settings", "Settings");
  syncDraft(draft);
  renderFooter();
  if (page === "discover") return discover();
  if (page === "removed") return removedPage();
  if (page === "settings") {
    settings();
    return;
  }
  if (page === "history") {
    historyPage();
    return;
  }
  if (!S.root || S.issue || !S.items.length) {
    empty();
    return;
  }
  const updates = page === "updates";
  const failed = S.items.filter(
    (x) =>
      x.missing ||
      x.manual?.error ||
      (x.rule && x.rule.mode !== "off" && (x.rule.error || x.changed)),
  ).length;
  const tracked = S.items.filter(isTracked).length;
  const single = !updates && S.items.length === 1 && !S.items[0].folder;
  const sub = updates
    ? count
      ? count +
        (ready === count
          ? " ready to install"
          : " available · " + (count - ready) + " for review")
      : "Check your tracked plugins"
    : S.items.length +
      (S.items.some((x) => x.missing) ? " listed" : " installed") +
      "   ·   " +
      tracked +
      " tracked";
  const warning = failed
    ? `<div class="line warning">${ico("alert", 17)}${failed} ${failed === 1 ? "plugin needs" : "plugins need"} attention.${btn("history", "View activity", "right", "link")}</div>`
    : "";
  const head = `<header><div><h1>${updates ? "Updates" : "Plugins"}</h1><small>${sub}</small></div><div class="tools">${!updates ? folderButton() : ""}${single ? btn("refresh", "Rescan folder", "scan") : ""}${!updates && !single && canTrack ? btn("add", "Track plugin", "plus") : ""}${canCheckPlugins() ? btn("check", "Check for updates", "updates", updates && ready ? "" : "primary") : ""}${updates && ready ? btn("all", ready === count ? "Update all" : "Update ready plugins", "go", "primary") : updates && !tracked && !count ? btn("plugins", "View plugins", "plugins", "primary") : ""}</div></header>`;
  if (single) {
    selected = S.items[0].file;
    $("main").innerHTML =
      head + '<section class="detail single" id="detail"></section>';
    detail();
    return;
  }

  $("main").innerHTML = `${head}${warning}
 <section class="box list"><div class="head"><div class="search">${ico("search", 16)}<input type="search" aria-label="Search plugins" placeholder="Search plugins" value="${esc(query)}" id="query"></div><div class="spacer"></div>
 <select aria-label="Filter plugins" id="filter">${opts(
   [
     ["all", "All plugins"],
     ["auto", "Automatic"],
     ["ask", "Ask first"],
     ["off", "Disabled"],
     ["none", "Not tracked"],
   ],
   filter,
 )}</select>${btn("refresh", "", "scan", "tool", "Rescan folder")}</div>
 <div class="scroll" id="table"></div></section><section id="detail" class="detail"></section>`;
  $("query").oninput = (e) => {
    query = e.target.value;
    rows();
  };
  $("filter").onchange = (e) => {
    filter = e.target.value;
    rows();
  };
  rows();
}
function matching() {
  return S.items
    .map((x, i) => ({ ...x, i }))
    .filter(
      (x) =>
        (page === "plugins" || x.pending || x.newer) &&
        (filter === "all" ||
          (x.bundle ? "ask" : x.rule?.mode || "none") === filter) &&
        (rowKey(x) + " " + nameOf(x.file))
          .toLowerCase()
          .includes(query.toLowerCase()),
    );
}
function rows() {
  const list = matching();
  const all = document.querySelector('[data-do="all"]');
  if (all) all.disabled = !list.some((x) => x.pending);
  if (!list.length) {
    $("table").innerHTML =
      `<div class="center">${ico(query || filter !== "all" ? "search" : document.querySelector(".warning") ? "alert" : "updates", 30)}<h3>${query || filter !== "all" ? "No matching plugins" : document.querySelector(".warning") ? "Resolve the issues above and check again" : !canCheckPlugins() ? "Track a plugin to check for updates" : S.checked ? "No pending updates" : "Check for updates to get started"}</h3></div>`;
    $("detail").innerHTML = "";
    return;
  }
  if (!list.some((i) => rowKey(i) === selected)) selected = rowKey(list[0]);
  $("table").innerHTML =
    `<table aria-label="KeePass plugins"><colgroup><col style="width:32%"><col style="width:13%"><col style="width:13%"><col style="width:20%"><col style="width:22%"></colgroup><thead><tr><th>Plugin</th><th>Installed</th><th>Latest</th><th>Update mode</th><th>Status</th></tr></thead><tbody>${list
      .map((x) => {
        return `<tr data-i="${x.i}" tabindex="${selected === rowKey(x) ? 0 : -1}" aria-selected="${selected === rowKey(x)}" class="${selected === rowKey(x) ? "selected" : ""}"><td><div class="item">${tile(x.file)}<div class="clip"><div class="name clip" title="${esc(nameOf(x.file))}">${esc(nameOf(x.file))}</div><small class="clip" title="${esc(rowKey(x))}">${esc(x.file)}</small></div></div></td><td>${ver(x.current)}</td><td><span class="${x.pending || x.newer ? "newver" : ""}">${ver(x.manual?.latest || x.rule?.latest?.tag)}</span></td><td>${modeText(x)}</td><td>${badge(x)}</td></tr>`;
      })
      .join("")}</tbody></table>`;
  detail();
}
function current() {
  return S?.items.find((x) => rowKey(x) === selected);
}
function modeText(x) {
  if (x.bundle) return "Ask first";
  if (x.folder) return "Manual";
  if (
    x.rule?.mode === "auto" &&
    x.signature !== "Verified" &&
    S.hours &&
    S.auto_plugins
  )
    return "Approval needed";
  return x.rule?.mode === "auto" && !(S.hours && S.auto_plugins)
    ? "Auto paused"
    : x.rule?.mode === "auto" && S.writable === false
      ? "Approval needed"
      : x.rule?.mode === "auto" && (S.task !== "ready" || S.writable !== true)
        ? "Auto paused"
        : modes[x.rule?.mode] || "—";
}
function badge(x) {
  const [label, tone, command] = status(x);
  if (command === "reviewBundle") {
    return btn(
      command,
      label,
      "go",
      "badge " + tone,
      "Review ZIP update for " + nameOf(x.file),
    );
  }
  if (command === "openWebsite") {
    return btn(
      command,
      label,
      "external",
      "badge " + tone,
      "View update for " + nameOf(x.file) + " on GitHub",
    );
  }
  if (command === "update") {
    const name = esc(nameOf(x.file));
    return `<button type="button" data-do="update" class="badge ${tone}" aria-label="Update ready for ${name}" title="Review update for ${name}">${ico("go", 14)}${label}</button>`;
  }
  const icon = { good: "check", bad: "alert", warn: "alert", info: "plus" }[
    tone
  ];
  return `<span class="badge ${tone}">${icon ? ico(icon, 14) : ""}${label}</span>`;
}
function detail() {
  const x = current();
  if (!x) return;
  const r = x.rule,
    f = r?.feed,
    single = $("detail").classList.contains("single");
  const error =
    x.manual?.error ||
    (x.missing
      ? "File unavailable. Check the Plugins folder or stop tracking this file."
      : x.changed
        ? "Local file changed. Review the version and source before saving again."
        : r?.error);
  const artwork = `<svg class="waves" viewBox="0 0 580 162" preserveAspectRatio="none" aria-hidden="true"><defs><linearGradient id="ribbon" x2="1" y2=".2"><stop stop-color="#704cfa" stop-opacity="0"/><stop offset=".48" stop-color="#8051ee"/><stop offset=".8" stop-color="#4485ff"/><stop offset="1" stop-color="#15ceed"/></linearGradient></defs><path d="M0 170 C160 184 240 67 370 81 S505 87 600 -10 V180H0" fill="url(#ribbon)" opacity=".35"/><path d="M0 170 C225 194 252 91 400 109 S510 90 600 33 V180H0" fill="url(#ribbon)" opacity=".5"/><path d="M0 170 C200 180 320 104 408 132 S527 121 600 65 V180H0" fill="url(#ribbon)" opacity=".75"/></svg>`;
  $("detail").innerHTML = `<div class="box summary">
 <div class="feature">${artwork}<div class="row">${tile(x.file, true)}<div class="clip"><div class="row"><h2 class="clip" title="${esc(nameOf(x.file))}">${esc(nameOf(x.file))}</h2>${single ? badge(x) : ""}</div><small class="clip">${single ? esc(x.file) + "   ·   " + (r ? modeText(x) : "Not tracked") : x.pending ? `Installed ${ver(x.current)} &nbsp; → &nbsp; Latest ${ver(r.latest.tag)}` : esc(rowKey(x))}</small></div>
 ${single ? "" : actions()}</div></div>
 ${single ? `<div class="stats"><div>Installed<strong>${ver(x.current)}</strong></div><div>Latest release<strong>${ver(r?.latest?.tag)}</strong></div><div>Last checked<strong>${esc(r?.checked || "Never")}</strong></div></div><div class="singleActions row">${!r ? "<p>Choose a trusted source<small>Confirm where to get updates and when to install them.</small></p>" : ""}${actions()}</div>` : ""}
 ${error ? `<div class="error">${esc(error)}</div>` : ""}
 ${
   x.folder
     ? bundleDetails(x)
     : `<div class="cards">
 <div class="card"><h3 class="row">${ico("branch")}Update source</h3>
 ${field(f?.url ? "Download" : r ? "Repository" : "Suggested", f?.repo || f?.url || x.hint || "Choose a source")}
 ${field("Channel", r ? (f.repo ? (f.beta ? "Include previews" : "Stable") : "Pinned download") : "Not set")}
 ${field("Release file", f?.asset || x.file)}</div>
 <div class="card"><h3 class="row">${ico("shield")}File protection</h3>
 ${field("Signature", x.signature)}${field("Download check", r?.latest?.digest ? "SHA-256 required" : "Not configured")}
 ${field("Rollback", x.backup ? "Available · " + (r.previous || "previous file") : "No backup yet")}</div></div>`
 }</div>
`;
  function actions() {
    const more =
      '<button data-do="more" aria-haspopup="menu" aria-controls="pluginMenu" aria-expanded="false" aria-label="More plugin actions" title="More plugin actions (Shift+F10)">' +
      ico("more") +
      "</button>";
    if (x.folder)
      return `<div class="tools">${x.bundle && x.newer ? btn("reviewBundle", "Review ZIP", "go", "primary") : x.website ? btn("openWebsite", "View releases", "external", x.newer ? "primary" : "") : btn("openPlugins", "Open Plugins folder", "folder")}${more}</div>`;
    if (x.missing)
      return `<div class="tools">${btn("remove", "Stop tracking", "x")}${more}</div>`;
    return `<div class="tools">${r?.latest ? btn("notes", "Release notes", "notes", "flat") : ""}${x.backup ? btn("restore", "", "history", "", "Restore previous version") : ""}${r ? btn("edit", "Manage", "settings") : btn("edit", "Set up updates", "plus", "primary")}${x.pending && !r?.error ? btn("update", "Update", "go", "primary") : ""}${more}</div>`;
  }
}
function bundleDetails(x) {
  return `<div class="cards"><div class="card"><h3 class="row">${ico("folder")}Plugin folder</h3>
    ${field("Location", "Plugins\\" + x.folder)}
    ${field("Installed", x.current)}
    </div><div class="card"><h3 class="row">${ico("updates")}${x.bundle ? "ZIP updates" : "Manual updates"}</h3>
    <span>${x.bundle ? "Review the full ZIP before updating. KPAU keeps the previous folder in KPAU Backups." : "Keep the plugin and its supporting files together. Follow the publisher’s installation instructions."}</span>
    ${x.manual ? field("Last checked", x.manual.checked || "Never") : ""}</div></div>`;
}
function folderButton() {
  return S.root && !S.issue
    ? '<button class="openFolder" data-do="openPlugins" aria-label="Open Plugins folder" title="Open Plugins folder">' +
        ico("folder") +
        "<span>Open Plugins folder</span></button>"
    : "";
}
function empty() {
  $("main").innerHTML =
    `<header><h1>Plugins</h1>${folderButton()}</header><div class="box list"><div class="center">
 <svg class="hero" viewBox="0 0 116 100" fill="none"><path fill="#efaa27" d="M6 22Q6 15 14 15H47L58 26H99Q108 26 108 35V80H6Z"/><rect x="13" y="31" width="86" height="46" rx="5" fill="#fff4d2"/><path d="M4 46Q3 40 10 40H107Q114 40 113 47L108 80Q107 87 99 87H18Q10 87 9 80Z" fill="#ffcd58"/><circle cx="87" cy="71" r="25" fill="#1681dc"/><path d="M87 60V82M76 71H98" stroke="white" stroke-width="5" stroke-linecap="round"/></svg>
 <h2>${S.root && !S.issue ? "No plugin files found" : "Connect KeePass"}</h2>
 <p>${S.root && !S.issue ? "Install a DLL or PLGX directly in your KeePass Plugins folder, then rescan." : "Select the folder containing KeePass.exe. KPAU reads installed plugin files without opening your password database."}</p>
 ${S.issue ? `<div class="error">${esc(S.issue)}</div>` : ""}
 <div class="row">${btn("choose", "Choose KeePass folder", "folder", "primary")}

 ${S.root ? btn("refresh", "Rescan", "updates") : ""}</div></div></div>`;
}
function scheduleLabel() {
  if (!S.hours) return "Update checks";
  if (S.service === "running") return "Background service";
  if (S.task === "missing") return "While KPAU is open";
  if (S.task === "ready") return "Windows schedule";
  return "Scheduled checks";
}
const scheduleIssues = {
  disabled: "Task disabled",
  mismatch: "Task mismatch",
  inactive: "No next run",
  unknown: "Status unavailable",
};
function activeSummary() {
  if (!S.hours) return "Auto-install off";
  if (S.service === "running") return "Fluent Theme only";
  if (!["ready", "missing"].includes(S.task))
    return scheduleIssues[S.task] || "Status unavailable";
  if (!S.items.some((x) => x.rule && x.rule.mode !== "off"))
    return "No active rules";
  if (S.task === "missing" || !S.auto_plugins) return "Checks only";
  if (S.writable === false) return "Approval required";
  if (S.writable !== true) return "Access unknown";
  if (!S.items.some((x) => !x.missing && x.rule?.mode === "auto"))
    return "No automatic rules";
  if (
    !S.items.some((x) => x.rule?.mode === "auto" && x.signature === "Verified")
  )
    return "Approval required";
  return S.running ? "KeePass is open" : "Auto-install on";
}
function scheduleHint(h) {
  if (!h) return "Check manually from the Plugins page.";
  if ($("background")?.checked && S.service !== "stopped")
    return "The service checks Fluent Theme. Other plugins follow the app schedule.";
  if (S.task === "ready") return "Windows runs checks while you’re signed in.";
  if (S.task === "off") return "Checks will run while KPAU is open.";
  if (S.task === "missing")
    return "Windows task missing. Checks run only while KPAU is open.";
  return (
    (scheduleIssues[S.task] || "Status unavailable") +
    ". Scheduled checks are paused. Press F5 to recheck."
  );
}
function syncDraft(value) {
  const wasDirty = !!draft;
  draft = value;
  if (wasDirty !== !!draft)
    window.ipc.postMessage(draft ? "draft:on" : "draft:off");
  const nav = $("preferences").querySelector("button");
  if (nav) {
    nav.classList.toggle("unsaved", !!draft);
    nav.setAttribute(
      "aria-label",
      draft ? "Settings, unsaved changes" : "Settings",
    );
  }
}
let appSource;
function settings() {
  const v = draft || S;
  if (!draft) {
    appSource =
      S.app_feed === S.github_feed ? "github" : S.app_feed ? "https" : "local";
  }
  const glyph = (k) => `<span class="settingIcon ${k}">${ico(k, 18)}</span>`;
  const toggle = (id, name, description, icon) =>
    `<label class="line toggle" for="${id}">${glyph(icon)}<span><span id="${id}Name">${name}</span><small id="${id}Hint">${description}</small></span><input type="checkbox" role="switch" id="${id}" aria-labelledby="${id}Name" aria-describedby="${id}Hint" ${v[id] ? "checked" : ""}></label>`;
  $("main").innerHTML =
    `<header class="settingsHeader"><div><h1 tabindex="-1" id="settingsTitle">Settings</h1><small>KPAU ${esc(S.build)}</small></div><div class="tools"><span id="dirty" role="status" class="muted"></span>${btn("discard", "Discard", "", "flat")}${btn("saveSettings", "Save changes", "check", "primary")}</div></header>
 <div id="prefsBody">
 <div class="error" id="saveError" role="alert" tabindex="-1"></div>
 <section class="section"><h2>Plugin updates</h2><div class="box">
 <div class="line">${glyph("clock")}<div><label for="hours">Scheduled checks</label><small id="scheduleHint"></small></div><div class="tools">${S.hours ? btn("refresh", "", "updates", "tool", "Recheck Windows task and permissions") : ""}<select id="hours" aria-describedby="scheduleHint">${opts(
   [
     [0, "Off"],
     [1, "Hourly"],
     [6, "Every 6 hours"],
     [12, "Every 12 hours"],
     [24, "Daily"],
   ],
   v.hours,
 )}</select></div></div>
 ${S.service && S.service !== "absent" ? toggle("background", "Check Fluent Theme in the background", "", "updates") : ""}
 ${toggle("auto_plugins", "Install plugin updates automatically", "", "flash")}
 ${toggle("notify", "Windows notifications", "Show new results and errors when KPAU receives them.", "bell")}
 </div></section>
 <section class="section"><div class="appUpdateHeading"><h2>Application updates</h2>${btn("checkApp", "Check now", "updates", "link")}</div><div class="box">
 ${toggle("auto_app", "Check for KPAU updates on launch", "Review what’s new and choose when to install.", "updates")}
 <div id="sourceLine" class="line">${glyph("branch")}<div><label for="sourceKind">Update source</label><small id="sourceHint"></small></div><select id="sourceKind" aria-describedby="sourceHint">${opts(
   [
     ["github", "GitHub Releases"],
     ["local", "Local folder"],
     ["https", "Custom HTTPS"],
   ],
   appSource,
 )}</select></div>
 <div class="line feed" id="feedLine"><div class="stack"><label for="app_feed">Release folder URL</label><input type="url" id="app_feed" spellcheck="false" autocomplete="off" aria-describedby="sourceHint feedError" maxlength="512" value="${esc(v.app_feed === S.github_feed ? "" : v.app_feed)}"><small id="feedError" role="alert"></small></div></div>
 </div></section>
 <section class="section"><h2>General</h2><div class="box">
 <div class="line">${glyph("folder")}<p>KeePass folder<small class="data">${esc(S.root || "None selected")}</small></p><div class="tools">${btn("choose", "Browse")}</div></div>
 <div class="line">${glyph("branch")}<p>Plugin sources<small>Imported sources stay off until you approve them.</small></p><div class="tools">${btn("import", "Import")}${btn("export", "Export")}</div></div>
 <div class="line">${glyph("sun")}<label for="theme">Colour mode</label><select id="theme">${opts(
   [
     ["system", "System default"],
     ["light", "Light"],
     ["dark", "Dark"],
   ],
   v.theme,
 )}</select></div></div></section>
 </div><div id="announce" class="srOnly" role="status"></div>`;
  function update(event) {
    let message = "";
    const plugins = $("auto_plugins");
    const bg = $("background");
    if (bg) {
      const tracking = S.items.some(
        (x) =>
          x.file.toLowerCase() === "fluenttheme.dll" &&
          x.rule &&
          x.rule.mode !== "off",
      );
      bg.disabled = !tracking && !bg.checked;
      if (event?.target === bg && bg.checked && !+$("hours").value)
        $("hours").value = "24";
      if (!+$("hours").value) bg.checked = false;
      $("backgroundHint").textContent = !tracking
        ? "Enable a Fluent Theme source to use the service."
        : S.service === "stopped"
          ? "Service unavailable. Check Windows Services, then press F5."
          : !bg.checked
            ? "Background checks are off."
            : S.service === "mismatch"
              ? "Check the saved interval and Fluent Theme rule."
              : "Works when KPAU is closed. Open KPAU to review updates. Unsigned releases need approval.";
    }
    if (event?.target === plugins && plugins.checked && !+$("hours").value) {
      $("hours").value = "24";
      message = "Scheduled checks changed to Daily.";
    }
    if (!+$("hours").value && plugins.checked) {
      plugins.checked = false;
      message = "Automatic plugin installation switched off.";
    }
    $("announce").textContent = message;
    $("scheduleHint").textContent = scheduleHint(+$("hours").value);
    const eligible = S.items.some((x) => !x.missing && x.rule?.mode === "auto");
    $("auto_pluginsHint").textContent = !plugins.checked
      ? +$("hours").value
        ? "You choose which updates to install."
        : "Turning this on selects daily checks. You can change the schedule above."
      : S.writable === false
        ? "Paused. This folder requires Windows approval for each installation."
        : S.task !== "ready"
          ? "Paused. Checks inside KPAU can report updates only."
          : S.writable !== true
            ? "Folder access could not be verified."
            : !eligible
              ? "Set a plugin to Automatic in Manage to enable installation."
              : S.running
                ? "KeePass is open. Automatic plugins can update at a later check after you exit."
                : "Only plugins set to Automatic can update, and only when KeePass is closed.";
    const enabled = $("auto_app").checked;
    appSource = $("sourceKind").value;
    $("sourceLine").hidden = !enabled;
    $("feedLine").hidden = !enabled || appSource !== "https";
    $("sourceHint").textContent = {
      github:
        "Checks the latest signed release from cantwalkwontrun/KPAU on GitHub.",
      local: "Checks the Updates folder beside KPAU.exe. No internet check.",
      https:
        "Use a public HTTPS address ending in / with no credentials or query.",
    }[appSource];
    if (event) {
      $("feedError").textContent = "";
      $("app_feed").removeAttribute("aria-invalid");
      $("saveError").textContent = "";
    }
    const next = {
      theme: $("theme").value,
      hours: +$("hours").value,
      notify: $("notify").checked,
      ...(bg ? { background: bg.checked } : {}),
      auto_plugins: plugins.checked,
      auto_app: enabled,
      app_feed: !enabled
        ? S.app_feed
        : appSource === "github"
          ? S.github_feed
          : appSource === "https"
            ? $("app_feed").value.trim()
            : "",
    };
    const changed =
      Object.entries(next).some(([k, val]) => S[k] !== val) ||
      (enabled && appSource === "https" && !next.app_feed);
    syncDraft(changed ? next : null);
    $("dirty").textContent = draft ? "Unsaved changes" : "";
    const command = (name) =>
      $("main").querySelector('[data-do="' + name + '"]');
    command("checkApp").disabled = !!draft;
    command("checkApp").title = draft
      ? "Save or discard your settings first"
      : "Check the saved source for KPAU updates";
    command("discard").hidden = !draft;
    command("saveSettings").disabled = !draft;
  }
  $("prefsBody")
    .querySelectorAll("input,select")
    .forEach((el) => (el.oninput = update));
  update();
}
function feedValid() {
  if (!draft?.auto_app || appSource !== "https") return true;
  const value = draft.app_feed;
  try {
    const u = new URL(value);
    if (
      u.protocol === "https:" &&
      !u.port &&
      !u.username &&
      !u.password &&
      u.hostname.includes(".") &&
      !/^[\d.]+$/.test(u.hostname) &&
      !/\.(local|localhost)$/.test(u.hostname) &&
      !/[?#]/.test(value) &&
      value.endsWith("/")
    )
      return true;
  } catch {}
  $("feedError").textContent =
    "Enter a public HTTPS folder ending in / or choose Local folder.";
  $("app_feed").setAttribute("aria-invalid", "true");
  $("app_feed").focus();
  return false;
}
window.trayAction = (id) => {
  if (working || dialog.open || !S) {
    if (id === "openPlugins") window.ipc.postMessage("tray:show");
    if (dialog.open) dialog.focus();
    else if (working) toast("Please wait for KPAU to finish this operation.");
    return;
  }
  if (id === "openPlugins") {
    action("openPlugins");
    return;
  }
  if (id === "settings") {
    if (page !== "settings") action("settings");
    return;
  }
  if (id !== "updates" && id !== "check") return;
  if (draft) {
    toast("Save or discard your settings before continuing.");
    return;
  }
  action("updates");
  if (id === "check" && canCheckPlugins()) action("check");
};
window.confirmClose = () => {
  if (dialog.open) {
    dialog.focus();
    return;
  }
  confirmAction(
    "Discard unsaved settings?",
    "<p>Closing KPAU will discard your edits. Your saved settings will stay in effect.</p>",
    "exit",
    "Discard and close",
  );
  dialog.querySelector(".dialogfoot [data-do=cancel]").textContent =
    "Keep editing";
  dialog.querySelector("[data-do=exit]").className = "danger";
};

// Keep display preferences separate from plugin permissions and update settings.
const discoverKey = "discover.filters";
let savedFilters = { direct: false, hide: false };
try {
  const value = JSON.parse(localStorage.getItem(discoverKey));
  savedFilters = { direct: value?.direct === true, hide: value?.hide === true };
} catch {
  /* Storage may be unavailable in an embedded browser. */
}
let directoryFilters = savedFilters;
function saveFilters(direct, hide) {
  savedFilters = directoryFilters = { direct, hide };
  try {
    localStorage.setItem(discoverKey, JSON.stringify(savedFilters));
  } catch {
    /* Keep the session preference. */
  }
}
let directory,
  directoryStatus = "",
  group = "",
  generation = "v2",
  recoveryRequest;
const normalise = (s) => s.toLowerCase().replace(/[^a-z0-9\u00c0-\uffff]/g, "");
function loadDirectory(refresh = false) {
  send("catalogue", { refresh }, (r) => {
    if (r.catalogue) directory = r.catalogue;
    directoryStatus =
      r.directoryError ||
      (r.offline
        ? "Refresh failed. Showing the saved directory."
        : r.cacheFailed
          ? "Could not save an offline copy."
          : "");
    discover();
    $("query")?.focus();
  });
}
function discover() {
  const entries = directory?.entries || [];
  const groups = [...new Set(entries.map((x) => x.group))].sort();
  if (!groups.includes(group)) group = "";
  const stamp = directory
    ? new Date(directory.updated * 1000).toLocaleString("en-GB", {
        dateStyle: "medium",
        timeStyle: "short",
      })
    : "";
  $("main").innerHTML =
    `<header><div><h1>Discover plugins</h1><small>KeePass directory ${stamp ? " · " + esc(stamp) : ""}</small></div>
  <div class="tools">${btn("reloadCatalogue", "Refresh", "updates")}</div></header>
  ${directoryStatus ? '<div class="line warning">' + esc(directoryStatus) + "</div>" : ""}
  ${
    !directory
      ? '<div class="center">' +
        ico("search", 30) +
        "<p>" +
        (directoryStatus
          ? "Connect to the internet and try again."
          : "Loading the KeePass directory…") +
        "</p></div>"
      : '<section class="box list discovery"><div class="head"><div class="search">' +
        ico("search", 16) +
        '<input type="search" aria-label="Search directory" placeholder="Search by name or feature" id="query" value="' +
        esc(query) +
        '"></div><select id="group" aria-label="Function">' +
        opts([["", "All categories"], ...groups.map((g) => [g, g])], group) +
        '</select><select id="generation" aria-label="KeePass version">' +
        opts(
          [
            ["v2", "KeePass 2.x"],
            ["v1", "KeePass 1.x"],
            ["all", "All versions"],
          ],
          generation,
        ) +
        '</select></div><div class="directoryOptions" role="group" aria-label="Installation filters">' +
        '<label class="choice" title="Show only entries with an Install button. KPAU checks the release when you select Install."><input type="checkbox" id="directOnly">Direct install only</label>' +
        '<label class="choice"><input type="checkbox" id="hideInstalled">Hide installed</label>' +
        '<span id="results" role="status"></span></div><div id="entries" class="scroll"></div></section>'
  }`;
  if (!directory) return;
  $("directOnly").checked = directoryFilters.direct;
  $("hideInstalled").checked = directoryFilters.hide;
  const installedKey = (file) =>
    normalise(nameOf(file).replace(/[-_ ]v?\d+(?:\.\d+){1,3}$/i, ""));
  const presentFiles = S.items.filter((x) => !x.missing);
  const installed = new Set(presentFiles.map((x) => installedKey(x.file)));
  const nested = new Set((S.nestedFiles || []).map(installedKey));
  const tracked = new Set(
    presentFiles.map((x) => x.rule?.feed?.repo?.toLowerCase()).filter(Boolean),
  );
  function present(x) {
    const key = normalise(x.name);
    return (
      installed.has(key) ||
      nested.has(key) ||
      !!(x.project && tracked.has(x.project.toLowerCase()))
    );
  }
  function eligible(x) {
    return (
      x.project &&
      x.v2 &&
      generation !== "v1" &&
      !x.obsolete &&
      !present(x) &&
      S.root &&
      !S.issue
    );
  }
  function list() {
    const terms = query.trim().split(/\s+/).map(normalise).filter(Boolean);
    const matches = entries
      .flatMap((x, i) => {
        if (
          (group && group !== x.group) ||
          (generation !== "all" && !x[generation]) ||
          (directoryFilters.direct && !eligible(x)) ||
          (directoryFilters.hide && present(x))
        )
          return [];
        const name = normalise(x.name);
        const haystack = normalise(
          [x.name, x.group, x.summary, x.details].join(" "),
        );
        if (!terms.every((q) => haystack.includes(q))) return [];
        return [
          {
            x,
            i,
            name,
            rank: terms.length && terms.every((t) => name.includes(t)) ? 0 : 1,
          },
        ];
      })
      .sort((a, b) => a.rank - b.rank || a.name.localeCompare(b.name));
    $("results").textContent =
      matches.length +
      " " +
      (matches.length === 1 ? "entry" : "entries") +
      (group ? " in " + group : "");
    $("entries").innerHTML =
      matches
        .map(
          ({
            x,
            i,
          }) => `<div class="directoryRow"><button class="entry" data-entry="${i}">
      ${tile(x.name)}<span class="entryBody"><strong>${esc(x.name)}</strong><small>${esc(x.summary)}</small></span>
      <span class="entryMeta">${present(x) ? '<span class="badge good">Installed</span>' : ""}
      ${x.obsolete ? '<span class="badge warn">Retired</span>' : ""}
      <small>${esc(x.group)}</small></span>${ico("right", 16)}</button>${eligible(x) ? '<button class="getPlugin" data-get="' + i + '" aria-label="Install ' + esc(x.name) + '" title="Download and review before installing">' + ico("go", 16) + "Install</button>" : ""}</div>`,
        )
        .join("") ||
      '<div class="center">' +
        ico("search", 28) +
        "<h3>No matches</h3>" +
        (directoryFilters.direct && generation === "v1"
          ? "<p>Direct installation is available for KeePass 2.x only.</p>"
          : "") +
        btn("resetDirectory", "Clear filters") +
        "</div>";
    $("entries").scrollTop = 0;
  }
  $("query").oninput = (e) => {
    query = e.target.value;
    list();
  };
  $("group").onchange = (e) => {
    group = e.target.value;
    list();
  };
  $("generation").onchange = (e) => {
    generation = e.target.value;
    list();
  };
  $("directOnly").onchange = $("hideInstalled").onchange = () => {
    saveFilters($("directOnly").checked, $("hideInstalled").checked);
    list();
  };
  $("entries").onclick = (e) => {
    const get = e.target.closest("[data-get]");
    if (get) return previewInstall(entries[Number(get.dataset.get)]);
    const b = e.target.closest("[data-entry]");
    if (!b || working) return;
    const x = entries[Number(b.dataset.entry)];
    const canInstall = eligible(x);
    const help = present(x)
      ? nested.has(normalise(x.name))
        ? "Installed in a Plugins subfolder. Follow the publisher’s update instructions."
        : "Already installed. Manage updates on the Plugins page."
      : canInstall
        ? "KPAU will download the release for review. You approve the installation."
        : !x.v2 || generation === "v1"
          ? "KPAU installs KeePass 2 plugins only."
          : !S.root || S.issue
            ? "Choose a valid KeePass installation in Settings."
            : "Manual installation · Follow the instructions on KeePass.";

    show(
      x.name,
      `<div class="row">${tile(x.name)}<div>${esc(x.group)}<small>KeePass ${[x.v1 && "1.x", x.v2 && "2.x"].filter(Boolean).join(" and ")}${x.obsolete ? " · Retired" : ""}</small></div></div>
       <p class="data">${esc(x.summary)}</p>${x.details ? '<div class="hint data">' + esc(x.details) + "</div>" : ""}<small>${esc(help)}</small>`,
      btn("cancel", "Close") +
        '<button id="listing">' +
        ico("external", 16) +
        "Open on KeePass</button>" +
        (canInstall
          ? '<button class="primary" id="getListing">' +
            ico("go", 16) +
            "Install</button>"
          : ""),
    );
    $("listing").onclick = () => send("openEntry", { id: x.id }, () => {});
    if (canInstall) $("getListing").onclick = () => previewInstall(x);
  };
  list();
}
let newPlugin = null;
function previewInstall(x) {
  if (working) return;
  show(
    "Install " + x.name + "?",
    '<div class="hint data">' +
      esc(x.project) +
      "</div><p>KPAU checks the latest stable release before asking you to approve the installation.</p>",
    cancel() +
      '<button id="publisher">' +
      ico("external", 16) +
      "Open on KeePass</button>",
  );
  $("publisher").onclick = () => send("openEntry", { id: x.id }, () => {});
  send(
    "prepareInstall",
    { id: x.id, name: x.name, project: x.project, root: S.root },
    (r) => {
      newPlugin = r.review;
      showNewPlugin(r.running, r.canAsk);
    },
  );
}
function showNewPlugin(open, canAsk) {
  const p = newPlugin;
  S.running = open;
  renderFooter();
  const exit = open
    ? canAsk
      ? "KPAU will ask KeePass to close. Complete any save prompts."
      : "Exit KeePass yourself, including its tray icon."
    : "";
  const button = open
    ? canAsk
      ? "Close KeePass and install"
      : "Wait and install"
    : p.bundle
      ? "Update folder"
      : "Install and track";
  show(
    (p.bundle ? "Update " : "Install ") + p.name + "?",
    '<div class="row">' +
      tile(p.file) +
      '<div class="data"><strong>' +
      esc(p.file) +
      "</strong><small>" +
      (p.bundle ? ver(p.current) + " → " + ver(p.tag) : esc(p.tag)) +
      " · " +
      esc(p.signature) +
      "</small></div></div>" +
      '<div class="hint data reviewSource"><strong>' +
      esc(p.project) +
      "</strong><div>" +
      esc(p.asset) +
      "</div><small>Download SHA-256</small><code>" +
      esc(p.digest) +
      "</code></div>" +
      (p.signature !== "Verified"
        ? '<div class="line warning">' +
          ico("shield", 18) +
          "This plugin has no verified publisher signature. Install only if you trust the source.</div>"
        : "") +
      (p.bundle
        ? "<div><strong>Replace all " +
          p.count +
          " files in Plugins&#92;" +
          esc(p.folder) +
          "</strong><small>" +
          p.changed.length +
          " changed · " +
          esc(p.changed.join(", ")) +
          "</small><small>KPAU will save the previous folder in KPAU Backups&#92;" +
          esc(p.folder) +
          "</small></div>"
        : "<div><strong>Update tracking · Ask first</strong><small>KPAU will check this source " +
          (!S.hours
            ? "when you check for updates"
            : S.task === "ready" ||
                (p.file === "FluentTheme.dll" &&
                  S.service === "running" &&
                  S.background)
              ? "on your existing schedule"
              : "while KPAU is running") +
          " and ask before installing updates.</small></div>") +
      "<p>" +
      exit +
      (p.protected || S.writable === false
        ? " Windows approval is required."
        : "") +
      " Reopen KeePass after installation.</p>",
    cancel() + btn("installNew", button, "go", "primary"),
  );
  dialog.querySelector("[data-do=installNew]").onclick = () => {
    if (!open) return installReviewed();
    if (!canAsk) return waitForExit(false, true);
    send(
      p.bundle ? "exitForBundle" : "exitForInstall",
      { review: p, confirmed: true },
      (r) => {
        if (r.running === false) installReviewed();
        else waitForExit(r.requested, true);
      },
    );
  };
}
function installReviewed() {
  if (!newPlugin) return;
  showNewPlugin(false, false);
  send(
    newPlugin.bundle ? "installBundle" : "installPlugin",
    { review: newPlugin, confirmed: true },
    (r) => {
      if (r.needsClose) return showNewPlugin(true, r.canAsk);
      newPlugin = null;
      dialog.close();
    },
  );
}
function retryAfterWait() {
  const installing = waiting?.installing;
  stopWaiting();
  if (installing) showNewPlugin(true, false);
  else confirmUpdates(true, false);
}

function removedPage() {
  const items = S.removed || [];
  $("main").innerHTML =
    `<header><div><h1>Removed plugins</h1><small>Recovery copies for this KeePass installation</small></div><div class="tools">${btn("refresh", "Rescan", "scan")}</div></header>
    ${S.recoveryError ? '<div class="line warning">' + esc(S.recoveryError) + "</div>" : ""}
    ${
      !items.length
        ? '<div class="center">' +
          ico("removed", 36) +
          "<h2>No removed plugins</h2><p>Plugins you remove in KPAU will appear here until they are installed again.</p>" +
          btn("plugins", "View plugins", "plugins") +
          "</div>"
        : '<div class="box scroll recoveries">' +
          items
            .map(
              (r, i) => `<div class="line" data-removed="${i}">${tile(r.file)}
        <div class="entryBody"><strong>${esc(nameOf(r.file))}${r.version ? " · " + ver(r.version) : ""}</strong>
        <small>${esc(r.file)}</small><small>${r.local ? "Saved" : "Copy missing"} · ${esc(new Date(r.stamp * 1000).toLocaleString("en-GB", { dateStyle: "medium", timeStyle: "short" }))}</small></div>
        <div class="tools">${r.download ? '<button data-method="download">' + ico("go", 16) + "Download again</button>" : '<button data-method="find">' + ico("search", 16) + "Find in directory</button>"}
        ${r.local ? '<button class="primary" data-method="local">' + ico("history", 16) + "Restore</button>" : ""}</div></div>`,
            )
            .join("") +
          "</div><small>Exit KeePass before installing. Recovery keeps the saved copy and leaves update tracking off.</small>"
    }`;
  const box = document.querySelector(".recoveries");
  if (box)
    box.onclick = (e) => {
      const b = e.target.closest("[data-method]");
      if (!b || working) return;
      const r = items[+b.closest("[data-removed]").dataset.removed];
      if (b.dataset.method === "find") {
        action("discover", r.file);
        return;
      }
      const download = b.dataset.method === "download";
      const request = { file: r.file, stamp: r.stamp, root: S.root, download };
      send("prepareRecovery", request, ({ review }) => {
        recoveryRequest = { ...request, review, confirmed: true };
        show(
          (download ? "Download " : "Restore ") + nameOf(r.file) + "?",
          `<div class="row">${tile(r.file)}<div>${esc(r.file)}<small>${[review.version, review.asset, review.signature, review.beta && "Pre-release"].filter(Boolean).map(esc).join(" · ")}</small></div></div>
        <div class="hint data"><strong>${download ? "Download source" : "Recovery file"}</strong><div>${esc(review.source)}</div><small>SHA-256</small><code>${esc(review.digest)}</code></div>
        ${review.legacy ? '<div class="line warning">No checksum was saved when this plugin was removed. Only restore it if you trust this copy.</div>' : ""}
        <p>${download ? "The download may be unsigned. Confirm that you trust the source. " : ""}Exit KeePass before continuing. Tracking will stay off.${S.writable === false ? " Windows will ask for administrator approval." : ""}</p>`,
          cancel() +
            btn(
              "confirmRecovery",
              download ? "Download and install" : "Restore plugin",
              download ? "go" : "history",
              "primary",
            ),
        );
      });
    };
}

function historyPage() {
  $("main").innerHTML =
    `<header><h1>Activity</h1><div class="tools">${btn("refresh", "Refresh", "updates")}</div></header>
 <div class="box">${S.history.map((x) => `<div class="line">${ico(x.kind === "error" ? "alert" : x.kind === "check" ? "updates" : "check")}<p class="data">${esc(x.text)}<small>${esc(x.time)}</small></p></div>`).join("") || '<div class="center">Checks, updates and restores will appear here.</div>'}</div>`;
}
function showAppUpdate(offer) {
  hideMenu();
  dialog.innerHTML = `<div class="appRelease">
    <div class="releaseHeader">
      <div class="releaseIcon" aria-hidden="true">
        <svg width="36" height="36" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.55" stroke-linecap="round" stroke-linejoin="round">
          <path d="${paths.release}"/>
          <path fill="currentColor" stroke="none" d="M19 .5C19.6 4.1 20 4.5 23.5 5.2 20 5.8 19.6 6.3 19 9.8 18.4 6.3 18 5.8 14.5 5.2 18 4.5 18.4 4.1 19 .5Z"/>
        </svg>
      </div>
      <div><h2 id="dtitle">What’s new</h2>
        <div class="releaseVersions" id="releaseVersions">
          <span>KPAU v${ver(S.build)} installed</span>${ico("arrow", 16)}
          <strong>v${ver(offer.version)} available</strong>
        </div>
      </div>
    </div>
    <div class="releaseBody" role="region" aria-label="Release notes">
      <div class="releaseNotes"></div>
      <div id="error" class="error" role="alert"></div>
    </div>
    <div class="dialogfoot">
      <div class="releaseHint" id="releaseHint">${ico("info", 17)}
        <span>KPAU will restart. KeePass and your plugins won’t be affected.</span>
      </div>
      <span id="progress" class="muted" role="status"></span><div class="spacer"></div>
      ${btn("cancel", "Later")}
      ${btn("appInstall", "Install update", "go", "primary")}
    </div>
  </div>`;
  dialog.querySelector(".releaseNotes").textContent =
    offer.notes?.trim() ||
    "A signed KPAU update is ready. This release has no published notes.";
  const install = dialog.querySelector("[data-do=appInstall]");
  install.dataset.review = offer.review;
  dialog.setAttribute("aria-describedby", "releaseVersions releaseHint");
  dialog.showModal();
  const body = dialog.querySelector(".releaseBody");
  if (body.scrollHeight > body.clientHeight) body.tabIndex = 0;
  dialog.querySelector("[data-do=cancel]").focus({ preventScroll: true });
}
function show(title, body, actions) {
  dialog.innerHTML = `<div class="content"><div class="row"><h2 id="dtitle" tabindex="-1">${esc(title)}</h2><div class="spacer"></div>${btn("cancel", "", "x", "tool", "Close")}</div>${body}<div id="error" class="error" role="alert"></div></div><div class="dialogfoot"><span id="progress" class="muted" role="status"></span><div class="spacer"></div>${actions}</div>`;
  if (!dialog.open) dialog.showModal();
  $("dtitle").focus({ preventScroll: true });
  dialog.scrollTop = 0;
}
const cancel = () => btn("cancel", "Cancel");
function confirmAction(title, body, id, label) {
  show(title, body, cancel() + btn(id, label, "", "primary"));
}
function add() {
  const list = S.items.flatMap((x, i) =>
    x.missing || x.folder ? [] : [[i, x.file + (x.rule ? "  •  Tracked" : "")]],
  );
  if (!list.length)
    return toast("Rescan the Plugins folder after installing a plugin.");
  const start = S.items.findIndex((x) => !x.rule && !x.folder && !x.missing);
  show(
    "Track a plugin",
    `<p>Choose an installed plugin to manage.</p><label>Plugin file<select id="file">${opts(list, start < 0 ? list[0][0] : start)}</select></label>
 <p class="hint">KPAU only updates existing DLL and PLGX files. To add a new plugin, install it in KeePass first and rescan.</p>`,
    cancel() + btn("pick", "Continue", "", "primary"),
  );
}
function edit() {
  const x = current(),
    r = x.rule,
    f = r?.feed;
  const fluent = x.file.toLowerCase() === "fluenttheme.dll";
  show(
    "Manage " + nameOf(x.file),
    `<div class="row">${tile(x.file)}<div class="clip">${esc(x.file)}<small>Installed  •  ${ver(x.current)}</small></div></div>
 ${!x.current || x.file.toLowerCase().endsWith(".plgx") ? `<label>Installed version<input id="current" value="${esc(x.current)}" placeholder="Check Tools → Plugins in KeePass" maxlength="80"></label>` : ""}
 ${
   fluent
     ? `<div class="hint"><strong>GitHub • Stable releases</strong><div class="data">${esc(x.hint)} → FluentTheme.dll</div></div>`
     : `<label>Source type<select id="type">${opts(
         [
           ["gh", "GitHub releases"],
           ["url", "HTTPS download with a pinned checksum"],
         ],
         f?.url ? "url" : "gh",
       )}</select></label>
 <div class="stack" id="gh"><div><label for="repo">GitHub repository</label><div class="row"><input id="repo" placeholder="https://github.com/owner/repository" value="${esc(f?.repo || x.hint)}" maxlength="200">${btn("probe", "Find files", "search")}</div></div>
 <label class="choice"><input type="checkbox" id="beta" ${f?.beta ? "checked" : ""}>Include pre-releases</label>
 <div id="candidates"></div>
 <label>Release filename<input id="asset" value="${esc(f?.asset || (x.hint === "Kyrodan/KeeAnywhere" ? "KeeAnywhere-{version}.plgx" : x.file))}" maxlength="190"><small>Use {version} for 1.2.3 or {tag} for v1.2.3 in changing filenames.</small></label></div>
 <div class="stack" id="url"><label>Direct HTTPS link<input id="urlField" value="${esc(f?.url)}" maxlength="1200"></label>
 <div class="row"><label>Release version<input id="ver" value="${esc(f?.ver)}" maxlength="50"></label><label class="choice"><input type="checkbox" id="zip" ${f?.zip ? "checked" : ""}> ZIP archive</label></div>
 <label>Expected SHA-256<input id="pin" value="${esc(f?.pin)}" maxlength="64"></label><small>One specific release. Enter a new link and checksum for each update.</small></div>`
 }
 <label>Update mode<select id="mode">${opts(Object.entries(modes), r?.mode || "ask")}</select></label>
 <div class="hint" id="trust"></div>`,
    (r ? btn("remove", "Stop tracking", "", "flat danger") : "") +
      cancel() +
      btn("saveRule", "Save source", "check", "primary"),
  );
  function explain() {
    const direct = $("type")?.value === "url";
    if (!fluent) {
      $("gh").hidden = direct;
      $("url").hidden = !direct;
      const auto = $("mode").querySelector("option[value=auto]");
      auto.disabled = direct || $("beta").checked;
      if (auto.disabled && $("mode").value === "auto") $("mode").value = "ask";
    }
    $("trust").textContent =
      ($("mode").value === "auto"
        ? S.hours && S.auto_plugins
          ? S.writable === false
            ? "This folder requires Windows approval to install updates. "
            : S.task !== "ready" || S.writable !== true
              ? "Automatic installation is paused. Checks inside KPAU only report updates. "
              : "Only verified DLLs are eligible for automatic installation. "
          : "Enable automatic plugin installation in Settings to activate this rule. "
        : "Saving checks the source without installing anything. ") +
      "Only approve publishers you trust. A matching checksum cannot prove a release is safe.";
  }
  for (const id of ["mode", "type", "beta"])
    if ($(id)) $(id).onchange = explain;
  if (!fluent) {
    $("repo").oninput = () => ($("candidates").innerHTML = "");
    $("beta").onchange = () => {
      $("candidates").innerHTML = "";
      explain();
    };
  }
  explain();
}
function probe() {
  const owner = $("repo").value,
    beta = $("beta").checked;
  send("probe", { repo: owner, beta }, (r) => {
    if ($("repo").value !== owner || $("beta").checked !== beta) return;
    $("repo").value = r.owner;
    $("candidates").innerHTML =
      `<label>Files in ${esc(r.assets[0].tag)}<select id="assetChoice">${opts([["", "Choose a release file"], ...r.assets.map((a, i) => [i, a.asset])], "")}</select></label>`;
    const choice = $("assetChoice");
    choice.onchange = () => {
      if (!choice.value) return;
      const a = r.assets[+choice.value];
      let name = a.asset;
      if (a.tag.length >= 3 && name.includes(a.tag))
        name = name.replace(a.tag, "{tag}");
      else if (/^[vV]?\d+(\.\d+)+$/.test(a.tag))
        name = name.replace(a.tag.replace(/^[vV]/, ""), "{version}");
      $("asset").value = name;
    };
    const match = r.assets.findIndex(
      (a) => a.asset.toLowerCase() === current().file.toLowerCase(),
    );
    if (match >= 0 || r.assets.length === 1) {
      choice.value = String(Math.max(0, match));
      choice.onchange();
    }
  });
}
function saveRule() {
  const x = current();
  const feed = !$("type")
    ? { repo: x.hint, asset: "FluentTheme.dll" }
    : $("type").value === "gh"
      ? {
          repo: $("repo")
            .value.trim()
            .replace(/^https:\/\/github.com\//, "")
            .replace(/\/+$/, "")
            .replace(/\/releases$/, "")
            .replace(/\.git$/, ""),
          asset: $("asset").value.trim(),
          beta: $("beta").checked,
        }
      : {
          url: $("urlField").value.trim(),
          pin: $("pin").value.trim(),
          ver: $("ver").value.trim(),
          zip: $("zip").checked,
        };
  const v = $("current")?.value.trim() || x.current;
  if (!v && $("mode").value !== "off") {
    $("error").textContent = "Enter the installed version to avoid downgrades.";
    return;
  }
  const auto = $("mode").value === "auto";
  send(
    "rule",
    { file: x.file, local: x.local, mode: $("mode").value, current: v, feed },
    () => {
      dialog.close();
      if (auto && !(S.hours && S.auto_plugins))
        confirmAction(
          "Activate automatic updates",
          "<p>This rule is paused. In Settings, turn on automatic plugin installation and choose a schedule.</p>",
          "toSettings",
          "Open settings",
        );
    },
  );
}
function notes() {
  const x = current(),
    r = x.rule.latest;
  show(
    "Release " + r.tag,
    `<div class="notes data">${esc(r.notes || "No release notes provided.")}</div><div class="hint compact data">${esc(r.asset)}<br>SHA-256 • ${esc(r.digest)}</div>`,
    btn("cancel", "Close"),
  );
}
let queue = [];
let waiting = null;
const selectedRelease = () => ({
  file: queue[0].file,
  local: queue[0].local,
  digest: queue[0].rule.latest.digest,
});
function confirmUpdates(open, canAsk) {
  S.running = open;
  renderFooter();
  const list =
    '<div id="installList">' +
    queue
      .map(
        (a) =>
          `<div class="hint data"><strong>${esc(a.file)} &nbsp; ${ver(a.current)} → ${ver(a.rule.latest.tag)}</strong><small>${esc(a.rule.feed.repo || a.rule.feed.url)}</small><small>SHA-256 • ${esc(a.rule.latest.digest)}</small></div>`,
      )
      .join("") +
    "</div>";
  const question = open
    ? canAsk
      ? "Close KeePass and install?"
      : "Close KeePass to continue"
    : "Install " +
      queue.length +
      " update" +
      (queue.length === 1 ? "" : "s") +
      "?";
  const note = open
    ? (canAsk
        ? "KPAU will ask all KeePass windows to close. Respond to any save prompts in KeePass."
        : "Exit KeePass yourself, including its tray icon.") +
      " Installation starts once KeePass exits."
    : "";
  const action = open ? (canAsk ? "askExit" : "manualExit") : "install";
  show(
    question,
    (open ? "<p>" + note + "</p>" : "") +
      list +
      "<small>KPAU keeps one backup per plugin. Protected folders need Windows approval.</small>",
    cancel() +
      btn(
        action,
        open
          ? canAsk
            ? "Close KeePass and install"
            : "Wait and install"
          : "Install",
        "",
        "primary",
      ),
  );
}
function stopWaiting() {
  clearTimeout(waiting?.timer);
  waiting = null;
}
function waitForExit(requested, installing = false) {
  const wait = { installing, until: Date.now() + 120000 };
  waiting = wait;
  show(
    "Waiting for KeePass to close",
    '<p role="status" class="load">' +
      (requested
        ? "Complete any save prompts in KeePass."
        : "Exit KeePass, including its tray icon.") +
      "</p><small>Installation will start when KeePass exits. Choose Cancel to stop waiting.</small>",
    btn("cancel", installing ? "Cancel installation" : "Cancel update"),
  );
  const expired = () => {
    if (waiting !== wait || !dialog.open) return true;
    if (Date.now() < wait.until) return false;
    retryAfterWait();
    $("error").textContent =
      "KeePass did not exit within two minutes. No further updates were installed.";
    return true;
  };
  const poll = () => {
    if (expired()) return;
    send("exitStatus", {}, (r) => {
      if (expired()) return;
      if (r.running === false) {
        stopWaiting();
        if (installing) return installReviewed();
        confirmUpdates(false, false);
        queueNext();
      } else wait.timer = setTimeout(poll, 750);
    });
  };
  wait.timer = setTimeout(poll, 500);
}
function queueNext() {
  if (!queue.length) {
    dialog.close();
    return;
  }
  send(
    "update",
    {
      ...selectedRelease(),
      more: queue.length > 1,
    },
    (r) => {
      if (r.needsClose) return confirmUpdates(true, r.canAsk);
      queue.shift();
      partial = !!queue.length;
      $("installList")?.firstElementChild?.remove();
      if (queue.length) $("dtitle").textContent = queue.length + " remaining";
      queueNext();
    },
  );
}
function action(id, lookupFile) {
  if (id === "cancel" && waiting) {
    stopWaiting();
    dialog.close();
    return;
  }
  if (working) return;
  if (!S) {
    if (id === "refresh") send("init");
    return;
  }
  const x = current();
  if (
    [
      "plugins",
      "updates",
      "history",
      "settings",
      "discover",
      "removed",
    ].includes(id)
  ) {
    page = id;
    query = "";
    if (page === "discover") {
      // An explicit lookup from Plugins or Removed should still find a hidden entry.
      directoryFilters = lookupFile
        ? { direct: false, hide: false }
        : savedFilters;
      if (lookupFile) query = nameOf(lookupFile);
      group = "";
      generation = "v2";
    }
    filter = "all";
    render();
    $("main").scrollTop = 0;
    if (
      page === "discover" &&
      (!directory || Date.now() / 1000 - directory.updated > 86400)
    )
      loadDirectory();
    document.querySelector(".nav.active")?.focus({ preventScroll: true });
    return;
  }
  switch (id) {
    case "checkApp":
      if (!draft) send("appCheck", { manual: true });
      break;
    case "appInstall": {
      const review = dialog.querySelector("[data-do=appInstall]")?.dataset
        .review;
      if (dialog.open && !draft && review) send("appInstall", { review });
      break;
    }
    case "reloadCatalogue":
      loadDirectory(true);
      break;
    case "resetDirectory":
      saveFilters(false, false);
      query = "";
      group = "";
      generation = "v2";
      discover();
      $("query").focus();
      break;
    case "confirmRecovery":
      if (recoveryRequest && dialog.open)
        send("recoverPlugin", recoveryRequest);
      break;
    case "toSettings":
      dialog.close();
      action("settings");
      break;
    case "cancel":
      dialog.close();
      break;
    case "openPlugins":
    case "refresh":
    case "import":
    case "export":
      send(id);
      break;
    case "check":
      send("check");
      break;
    case "choose":
      if (S.rule_count)
        confirmAction(
          "Change installation?",
          "<p>Switching to a different folder clears the current tracking list. Export your sources first if you want to reuse them. Plugin files are kept.</p>",
          "browse",
          "Choose folder",
        );
      else send("choose");
      break;
    case "browse":
      send("choose", { confirmed: S.rule_count });
      break;
    case "add":
      add();
      break;
    case "pick":
      selected = S.items[+$("file").value].file;
      page = "plugins";
      query = "";
      filter = "all";
      render();
      edit();
      break;
    case "edit":
      edit();
      break;
    case "probe":
      probe();
      break;
    case "saveRule":
      saveRule();
      break;
    case "remove":
      confirmAction(
        "Stop tracking " + x.file + "?",
        "<p>The installed plugin and any backup will remain on disk.</p>",
        "forget",
        "Stop tracking",
      );
      break;
    case "reviewBundle":
      if (!x?.bundle || !x.newer) return;
      show(
        "Review ZIP update",
        "<p>KPAU will compare the stable release with the installed folder. You can review the changes before installing.</p>",
        cancel() + btn("openWebsite", "View releases", "external"),
      );
      send(
        "prepareBundle",
        { root: S.root, folder: x.folder, file: x.file, tag: x.manual.latest },
        (r) => {
          newPlugin = r.review;
          showNewPlugin(r.running, r.canAsk);
        },
      );
      break;
    case "openWebsite":
      if (!x.website) {
        action("discover", x.file);
        break;
      }
      send("openWebsite", {
        file: x.file,
        folder: x.folder,
        website: x.website ?? null,
      });
      break;
    case "uninstall":
      show(
        "Remove " + nameOf(x.file) + " from KeePass?",
        "<p>Exit KeePass before removing <strong>" +
          esc(x.file) +
          "</strong>. " +
          (x.rule ? "KPAU will also stop tracking this plugin. " : "") +
          "Use Removed to restore it later. KPAU keeps a copy and any matching update source.</p>" +
          '<p>For recovery, KPAU will move this file to</p><div class="recoveryPath">' +
          esc(S.root) +
          "\\KPAU Removed Plugins</div>" +
          (S.writable === false
            ? "<p>Windows will ask for administrator approval.</p>"
            : ""),
        cancel() + btn("confirmRemoval", "Remove plugin", "trash", "danger"),
      );
      break;
    case "confirmRemoval":
      send("removePlugin", {
        file: x.file,
        root: S.root,
        local: x.local,
        confirmed: true,
      });
      break;
    case "forget":
      send("remove", { file: x.file });
      break;
    case "notes":
      notes();
      break;
    case "all":
    case "update":
      queue =
        id === "update"
          ? [x]
          : matching().filter((a) => a.pending && !a.rule.error);
      if (!queue.length) {
        toast("No matching updates ready");
        break;
      }
      {
        // Restore the invoking control after the brief inert state so that
        // closing the confirmation returns keyboard focus to the same pill.
        const trigger = document.activeElement;
        send("prepareUpdate", selectedRelease(), (r) => {
          trigger?.focus({ preventScroll: true });
          confirmUpdates(r.running, r.canAsk);
        });
      }
      break;
    case "askExit":
      send("closeKeePass", { ...selectedRelease(), confirmed: true }, (r) => {
        if (r.running === false) {
          confirmUpdates(false, false);
          queueNext();
        } else waitForExit(r.requested);
      });
      break;
    case "manualExit":
      waitForExit(false);
      break;
    case "install":
      queueNext();
      break;
    case "restore":
      confirmAction(
        "Restore " + x.file + "?",
        `<p>Restore ${esc(x.rule.previous || "the previous version")} and switch to Ask first? This replaces the current file. Exit KeePass before restoring.</p>`,
        "rollback",
        "Restore",
      );
      break;
    case "rollback":
      send("restore", { file: x.file, local: x.local });
      break;
    case "exit":
      window.ipc.postMessage("discard:close");
      break;
    case "discard":
      syncDraft(null);
      settings();
      $("settingsTitle").focus();
      break;
    case "saveSettings":
      if (draft && feedValid()) send("settings", draft);
      break;
  }
}
function selectRow(tr) {
  selected = rowKey(S.items[+tr.dataset.i]);
  document.querySelectorAll("tr[data-i]").forEach((t) => {
    t.tabIndex = tr === t ? 0 : -1;
    t.classList.toggle("selected", tr === t);
    t.setAttribute("aria-selected", String(tr === t));
  });
  detail();
}

const menu = $("pluginMenu");
let menuAnchor;
function hideMenu(restore = false) {
  if (menu.hidden) return;
  menu.hidden = true;
  menu.replaceChildren();
  $("detail")
    ?.querySelector('[data-do="more"]')
    ?.setAttribute("aria-expanded", "false");
  if (restore) menuAnchor?.focus({ preventScroll: true });
  menuAnchor = null;
}
function showMenu(anchor, point) {
  if (working || dialog.open) return;
  hideMenu();
  if (anchor.matches("tr")) selectRow(anchor);
  const x = current();
  if (!x) return;
  menuAnchor = anchor;
  const item = (id, label, icon, cls = "", title = "") =>
    '<button role="menuitem" tabindex="-1" data-do="' +
    id +
    '" class="' +
    cls +
    '" title="' +
    esc(title) +
    '">' +
    ico(icon, 17) +
    label +
    "</button>";
  const divider = '<div role="separator"></div>';
  menu.setAttribute("aria-label", nameOf(x.file));
  menu.innerHTML =
    '<div class="menuName clip">' +
    esc(nameOf(x.file)) +
    "</div>" +
    (x.bundle && x.newer
      ? item("reviewBundle", "Review ZIP update…", "go")
      : "") +
    (x.pending && !x.rule?.error
      ? item("update", "Review update…", "go")
      : "") +
    (x.rule?.latest ? item("notes", "Release notes", "notes") : "") +
    (!x.missing && !x.folder
      ? item(
          "edit",
          x.rule ? "Manage updates…" : "Set up updates…",
          x.rule ? "settings" : "plus",
        )
      : "") +
    (x.backup ? item("restore", "Restore previous version…", "history") : "") +
    ((!x.missing && !x.folder) || x.rule?.latest ? divider : "") +
    item(
      "openWebsite",
      x.manual
        ? "View releases"
        : x.website
          ? "Open plugin website"
          : "Browse KeePass plugins",
      "external",
      "",
      x.website || "Search the KeePass directory in KPAU",
    ) +
    item("openPlugins", "Open Plugins folder", "folder") +
    (x.folder ? "" : divider) +
    (x.rule ? item("remove", "Stop tracking…", "x") : "") +
    (!x.missing && !x.folder
      ? item("uninstall", "Remove plugin…", "trash", "danger")
      : "");
  menu.hidden = false;
  $("detail")
    ?.querySelector('[data-do="more"]')
    ?.setAttribute("aria-expanded", "true");
  const rect = anchor.getBoundingClientRect();
  const left =
    point?.clientX ??
    (anchor.matches("tr") ? rect.left + 14 : rect.right - menu.offsetWidth);
  const top =
    point?.clientY ??
    (rect.bottom + 4 + menu.offsetHeight <= innerHeight - 8
      ? rect.bottom + 4
      : rect.top - menu.offsetHeight - 4);
  menu.style.left =
    Math.max(8, Math.min(left, innerWidth - menu.offsetWidth - 8)) + "px";
  menu.style.top =
    Math.max(8, Math.min(top, innerHeight - menu.offsetHeight - 8)) + "px";
  menu.querySelector("button").focus({ preventScroll: true });
}
function pluginAnchor(target) {
  return (
    target.closest("tr[data-i]") ||
    target.closest("#detail .summary")?.querySelector('[data-do="more"]')
  );
}
document.addEventListener("contextmenu", (e) => {
  const anchor = pluginAnchor(e.target);
  if (!anchor) return;
  e.preventDefault();
  showMenu(anchor, e);
});
document.addEventListener("pointerdown", (e) => {
  if (!menu.contains(e.target) && !e.target.closest('[data-do="more"]'))
    hideMenu();
});
window.addEventListener("blur", () => hideMenu());
window.addEventListener("resize", () => hideMenu());
document.addEventListener(
  "scroll",
  (e) => {
    if (e.target !== menu) hideMenu();
  },
  true,
);
document.addEventListener("click", (e) => {
  const b = e.target.closest("[data-do]");
  if (b?.dataset.do === "more") {
    if (menu.hidden) showMenu(b);
    else hideMenu(true);
    return;
  }
  if (menu.contains(e.target)) {
    if (!b) return;
    hideMenu(true);
  }
  const tr = e.target.closest("tr[data-i]");
  if (tr && !working) selectRow(tr);
  if (b) action(b.dataset.do);
});
document.addEventListener("keydown", (e) => {
  if (working) return;
  if (!menu.hidden) {
    const buttons = Array.from(menu.querySelectorAll("button"));
    const i = buttons.indexOf(document.activeElement);
    const n = buttons.length;
    const index = {
      ArrowDown: (i + 1) % n,
      ArrowUp: (i + n - 1) % n,
      Home: 0,
      End: n - 1,
    }[e.key];
    if (index != null) {
      e.preventDefault();
      buttons[index].focus();
    } else if (e.key === "Escape" || e.key === "Tab") {
      if (e.key === "Escape") e.preventDefault();
      hideMenu(true);
    }
    return;
  }
  if (e.key === "ContextMenu" || (e.shiftKey && e.key === "F10")) {
    const anchor = pluginAnchor(e.target);
    if (anchor) {
      e.preventDefault();
      showMenu(anchor);
      return;
    }
  }
  if (
    e.ctrlKey &&
    e.key.toLowerCase() === "s" &&
    page === "settings" &&
    !dialog.open
  ) {
    e.preventDefault();
    if (draft) action("saveSettings");
    return;
  }
  if (e.key === "F5" && !dialog.open) {
    e.preventDefault();
    action(page === "discover" ? "reloadCatalogue" : "refresh");
  }
  if (e.ctrlKey && e.key.toLowerCase() === "f" && !dialog.open) {
    e.preventDefault();
    $("query")?.focus();
  }
  const tr = e.target.closest("tr[data-i]");
  if (tr && e.target === tr) {
    if (["Enter", " "].includes(e.key)) {
      e.preventDefault();
      tr.click();
    }
    if (["ArrowDown", "ArrowUp"].includes(e.key)) {
      e.preventDefault();
      const t =
        e.key === "ArrowDown"
          ? tr.nextElementSibling
          : tr.previousElementSibling;
      if (t) {
        t.tabIndex = 0;
        t.focus();
        t.click();
      }
    }
  }
});
function refreshPartial() {
  if (partial && !working) {
    partial = false;
    send("refresh");
  }
}
dialog.addEventListener("close", () => {
  dialog.removeAttribute("aria-describedby");
  if (newPlugin) {
    newPlugin = null;
    window.ipc.postMessage("discard:install");
  }
  recoveryRequest = null;
  stopWaiting();
  refreshPartial();
});
dialog.addEventListener("cancel", (e) => {
  if (working && pendingOp !== "exitStatus") e.preventDefault();
  else stopWaiting();
});
send("init");
