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
