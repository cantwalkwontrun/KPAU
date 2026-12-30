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
