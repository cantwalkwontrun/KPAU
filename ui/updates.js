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
