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
// Keep editing state separate from the settings sent over IPC.
let sourceDraft;
function syncDraft(value) {
  if (!value) sourceDraft = null;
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
function settings() {
  const v = draft ? { ...S, ...draft } : S;
  const source = sourceDraft ?? {
    kind: S.app_feed === S.github_feed ? "github" : S.app_feed ? "https" : "local",
    url: S.app_feed === S.github_feed ? "" : S.app_feed,
  };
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
   source.kind,
 )}</select></div>
 <div class="line feed" id="feedLine"><div class="stack"><label for="app_feed">Release folder URL</label><input type="url" id="app_feed" spellcheck="false" autocomplete="off" aria-describedby="sourceHint feedError" maxlength="512" value="${esc(source.url)}"><small id="feedError" role="alert"></small></div></div>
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
  const plugins = $("auto_plugins");
  const bg = $("background");
  const feed = $("app_feed");
  const hours = $("hours");
  const tracking = bg && S.items.some(
    (x) =>
      x.file.toLowerCase() === "fluenttheme.dll" &&
      x.rule &&
      x.rule.mode !== "off",
  );
  const eligible = S.items.some((x) => !x.missing && x.rule?.mode === "auto");
  function updateSchedule(event) {
    let message = "";
    if (bg) {
      if (event?.target === bg && bg.checked && !+hours.value)
        hours.value = "24";
      if (!+hours.value) bg.checked = false;
      bg.disabled = !tracking && !bg.checked;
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
    if (event?.target === plugins && plugins.checked && !+hours.value) {
      hours.value = "24";
      message = "Scheduled checks changed to Daily.";
    }
    if (!+hours.value && plugins.checked) {
      plugins.checked = false;
      message = "Automatic plugin installation switched off.";
    }
    $("announce").textContent = message;
    $("scheduleHint").textContent = scheduleHint(+hours.value);
    $("auto_pluginsHint").textContent = !plugins.checked
      ? +hours.value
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
  }
  function updateSource(enabled, appSource) {
    $("sourceLine").hidden = !enabled;
    $("feedLine").hidden = !enabled || appSource !== "https";
    $("sourceHint").textContent = {
      github:
        "Checks the latest signed release from cantwalkwontrun/KPAU on GitHub.",
      local: "Checks the Updates folder beside KPAU.exe. No internet check.",
      https:
        "Use a public HTTPS address ending in / with no credentials or query.",
    }[appSource];
  }
  function update(event) {
    const enabled = $("auto_app").checked;
    const appSource = $("sourceKind").value;
    if (event?.target !== feed) {
      updateSchedule(event);
      updateSource(enabled, appSource);
    }
    if (event) {
      $("feedError").textContent = "";
      feed.removeAttribute("aria-invalid");
      $("saveError").textContent = "";
    }
    const next = {
      theme: $("theme").value,
      hours: +hours.value,
      notify: $("notify").checked,
      ...(bg ? { background: bg.checked } : {}),
      auto_plugins: plugins.checked,
      auto_app: enabled,
      app_feed: !enabled
        ? S.app_feed
        : appSource === "github"
          ? S.github_feed
          : appSource === "https"
            ? feed.value.trim()
            : "",
    };
    const changed =
      Object.entries(next).some(([k, val]) => S[k] !== val) ||
      (enabled && appSource === "https" && !next.app_feed);
    const wasDirty = !!draft;
    sourceDraft = changed ? { kind: appSource, url: feed.value } : null;
    syncDraft(changed ? next : null);
    if (event && changed === wasDirty) return;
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
  if (!draft?.auto_app || sourceDraft?.kind !== "https") return true;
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
