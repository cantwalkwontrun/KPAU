function historyPage() {
  $("main").innerHTML =
    `<header><h1>Activity</h1><div class="tools">${btn("refresh", "Refresh", "updates")}</div></header>
 <div class="box">${S.history.map((x) => `<div class="line">${ico(x.kind === "error" ? "alert" : x.kind === "check" ? "updates" : "check")}<p class="data">${esc(x.text)}<small>${esc(x.time)}</small></p></div>`).join("") || '<div class="center">Checks, updates and restores will appear here.</div>'}</div>`;
}
function showAppUpdate(offer) {
  hideMenu();
  dialog.innerHTML = `<div class="appRelease">
    <div class="releaseHeader">
      <svg class="releaseIcon" width="64" height="64" viewBox="0 0 144 144" aria-hidden="true">
        <use href="#kpauLogo"/>
        <circle cx="111" cy="111" r="30" fill="#205bd4" stroke="var(--layer)" stroke-width="6"/>
        <path d="M111 125V97m-12 12 12-12 12 12" fill="none" stroke="white" stroke-width="6" stroke-linecap="round" stroke-linejoin="round"/>
      </svg>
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
