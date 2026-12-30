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
