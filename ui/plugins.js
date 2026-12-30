function matching() {
  const search = query.toLowerCase();
  const matches = [];
  S.items.forEach((x, i) => {
    if (page !== "plugins" && !x.pending && !x.newer) return;
    if (filter !== "all" && (x.bundle ? "ask" : x.rule?.mode || "none") !== filter)
      return;
    if (search && !(rowKey(x) + " " + nameOf(x.file)).toLowerCase().includes(search))
      return;
    matches.push({ ...x, i });
  });
  return matches;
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
        const key = rowKey(x);
        const active = selected === key;
        const name = esc(nameOf(x.file));
        return `<tr data-i="${x.i}" tabindex="${active ? 0 : -1}" aria-selected="${active}" class="${active ? "selected" : ""}"><td><div class="item">${tile(x.file)}<div class="clip"><div class="name clip" title="${name}">${name}</div><small class="clip" title="${esc(key)}">${esc(x.file)}</small></div></div></td><td>${ver(x.current)}</td><td><span class="${x.pending || x.newer ? "newver" : ""}">${ver(x.manual?.latest || x.rule?.latest?.tag)}</span></td><td>${modeText(x)}</td><td>${badge(x)}</td></tr>`;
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
