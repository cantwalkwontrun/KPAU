function setRowSelected(row, active) {
  row.tabIndex = active ? 0 : -1;
  row.classList.toggle("selected", active);
  row.setAttribute("aria-selected", String(active));
}
function selectRow(tr) {
  const key = rowKey(S.items[+tr.dataset.i]);
  if (selected === key && tr.classList.contains("selected")) return;
  const previous = tr.parentElement.querySelector("tr.selected");
  if (previous) setRowSelected(previous, false);
  selected = key;
  setRowSelected(tr, true);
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
  if (restore && menuAnchor?.isConnected) menuAnchor.focus({ preventScroll: true });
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
  const width = menu.offsetWidth;
  const height = menu.offsetHeight;
  const left =
    point?.clientX ??
    (anchor.matches("tr") ? rect.left + 14 : rect.right - width);
  const top =
    point?.clientY ??
    (rect.bottom + 4 + height <= innerHeight - 8
      ? rect.bottom + 4
      : rect.top - height - 4);
  menu.style.left =
    Math.max(8, Math.min(left, innerWidth - width - 8)) + "px";
  menu.style.top =
    Math.max(8, Math.min(top, innerHeight - height - 8)) + "px";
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
function closeMenuOnLayoutChange() {
  if (!menu.hidden) hideMenu(menu.contains(document.activeElement) && document.hasFocus());
}
window.addEventListener("resize", closeMenuOnLayoutChange);
document.addEventListener(
  "scroll",
  (e) => {
    if (e.target !== menu) closeMenuOnLayoutChange();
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
      selectRow(tr);
    }
    if (["ArrowDown", "ArrowUp"].includes(e.key)) {
      e.preventDefault();
      const t =
        e.key === "ArrowDown"
          ? tr.nextElementSibling
          : tr.previousElementSibling;
      if (t) {
        selectRow(t);
        t.focus();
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
