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
  // Keep original catalogue indices for click handlers while sorting only once per render.
  const rows = entries.map((x, i) => {
    const name = normalise(x.name);
    const present =
      installed.has(name) ||
      nested.has(name) ||
      !!(x.project && tracked.has(x.project.toLowerCase()));
    const haystack = normalise([x.name, x.group, x.summary, x.details].join(" "));
    return { x, i, name, present, haystack };
  });
  const alphabetical = [...rows].sort((a, b) => a.name.localeCompare(b.name));
  function eligible({ x, present }) {
    return (
      x.project &&
      x.v2 &&
      generation !== "v1" &&
      !x.obsolete &&
      !present &&
      S.root &&
      !S.issue
    );
  }
  function list() {
    const terms = query.trim().split(/\s+/).map(normalise).filter(Boolean);
    const byName = [];
    const byDescription = [];
    for (const row of alphabetical) {
      const { x, name, present, haystack } = row;
      if (
        (group && group !== x.group) ||
        (generation !== "all" && !x[generation]) ||
        (directoryFilters.direct && !eligible(row)) ||
        (directoryFilters.hide && present) ||
        !terms.every((q) => haystack.includes(q))
      )
        continue;
      if (terms.every((q) => name.includes(q))) byName.push(row);
      else byDescription.push(row);
    }
    const matches = byName.concat(byDescription);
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
      <span class="entryMeta">${rows[i].present ? '<span class="badge good">Installed</span>' : ""}
      ${x.obsolete ? '<span class="badge warn">Retired</span>' : ""}
      <small>${esc(x.group)}</small></span>${ico("right", 16)}</button>${eligible(rows[i]) ? '<button class="getPlugin" data-get="' + i + '" aria-label="Install ' + esc(x.name) + '" title="Download and review before installing">' + ico("go", 16) + "Install</button>" : ""}</div>`,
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
    const row = rows[Number(b.dataset.entry)];
    const { x, name, present } = row;
    const canInstall = eligible(row);
    const help = present
      ? nested.has(name)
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
