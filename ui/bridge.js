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
let needsSnapshot = false;
function scheduleNext() {
  clearTimeout(checkTimer);
  if (needsSnapshot) {
    checkTimer = setTimeout(checkWhileOpen, 60000);
    return;
  }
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
function isInteracting() {
  return (
    draft ||
    dialog.open ||
    !menu.hidden ||
    document.activeElement?.matches("input,select,textarea")
  );
}
function checkWhileOpen() {
  if (working || isInteracting()) {
    checkTimer = setTimeout(checkWhileOpen, 60000);
    return;
  }
  if (needsSnapshot && !S.hours) return send("refresh");
  send("foreground", {
    service: S.service,
    last_report: needsSnapshot ? null : S.last_report,
  });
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
  try {
    window.ipc.postMessage(message);
  } catch {
    window.receive({
      error: "Could not send the request to KPAU. Try again.",
      sendFailed: true,
    });
  }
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
    if (op === "openPlugins" && !r.sendFailed)
      window.ipc.postMessage("tray:show");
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
    // Editing can start during a silent poll. Request fresh state once idle
    // instead of replaying an old snapshot over a subsequent settings save.
    if (op === "foreground" && isInteracting()) {
      needsSnapshot = true;
      scheduleNext();
      if (r.message) toast(r.message);
      return;
    }
    needsSnapshot = false;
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
