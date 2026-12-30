const { chromium } = require("playwright-core"),
  fs = require("fs"),
  assert = require("assert");
const path = require("node:path");
const output =
  process.argv[2] ||
  fs.mkdtempSync(path.join(require("node:os").tmpdir(), "kpau-ui-"));
fs.mkdirSync(output, { recursive: true });
const data = (f) =>
  fs.readFileSync(path.join(__dirname, "..", "ui", f), "utf8");
(async () => {
  const b = await chromium.launch({
    channel: "msedge",
    headless: true,
    args: [
      "--disable-background-networking",
      "--disable-sync",
      "--no-first-run",
    ],
  });
  try {
    const p = await b.newPage({ viewport: { width: 1140, height: 780 } });
    const issues = [];
    p.on("pageerror", (e) => issues.push(e.message));
    p.on("console", (m) => {
      if (m.type() === "error") issues.push(m.text());
    });
    await p.route("**/*", (r) => r.abort());
    await p.evaluate(() => {
      window.requestOps = [];
      window.ipc = {
        postMessage: (q) => {
          if (q.startsWith("{")) {
            window.sent = JSON.parse(q);
            window.requestOps.push(window.sent.op);
          } else window.native = q;
        },
      };
    });
    await p.setContent(
      data("app.html")
        .replace("/*STYLE*/", () => data("style.css"))
        .replace("/*SCRIPT*/", () =>
          data("scripts.txt").trim().split(/\s+/).map(data).join("\n"),
        )
        .replace("<!--LOGO-->", () => data("logo.svg")),
    );
    const items = [
      "FluentTheme.dll",
      "KeePassOTP.plgx",
      "EarlyUpdateCheck.plgx",
      "AdvancedAutoType.plgx",
    ].map((file, i) => {
      let v = ["1.52", "1.13", "4.4.2", "2.3.1"][i];
      let repo = [
        "WestMc002/KeePass-Fluent-Theme",
        "Rookiestyle/KeePassOTP",
        "Rookiestyle/EarlyUpdateCheck",
        "Rookiestyle/AdvancedAutoType",
      ][i];
      return {
        file,
        current: i === 3 ? "" : v,
        hint: repo,
        website: "https://github.com/" + repo,
        local: "a".repeat(64),
        pending: !i,
        signature: i ? "PLGX package" : "Unsigned",
        rule:
          i === 3
            ? null
            : {
                feed: { repo, asset: file },
                latest: {
                  tag: i ? v : "v1.53",
                  digest: "b".repeat(64),
                  notes: "<test> notes",
                },
                checked: "01 Jan 2025, 12:00",
                mode: i ? "ask" : "auto",
              },
      };
    });
    const githubFeed =
      "https://github.com/cantwalkwontrun/KPAU/releases/latest/download/";
    let state = {
      items,
      theme: "light",
      kp: "2.62",
      build: "0.7.8",
      task: "ready",
      writable: true,
      due_in: 3600,
      auto_plugins: true,
      auto_app: false,
      app_feed: githubFeed,
      github_feed: githubFeed,
      rule_count: 3,
      root: "C:\\KeePass",
      notify: true,
      hours: 24,
      checked: "01 Jan 2025, 12:00",
      accent: "#0067c0",
      history: [],
    };
    const push = async () =>
      p.evaluate((state) => window.receive({ state }), state);
    await p.evaluate(() =>
      window.receive({ error: "Another KPAU operation is running" }),
    );
    await p.locator("[data-do=refresh]").click();
    assert.equal(await p.evaluate(() => sent.op), "init");
    await push();
    async function snap(file) {
      await p.screenshot({ path: path.join(output, file + ".png") });
      console.log(
        file,
        await p.evaluate(() => [
          document.querySelector("main").scrollHeight,
          document.querySelector("main").clientHeight,
          ...[
            ...document.querySelectorAll("button,h2,main,dialog,td,div.field"),
          ]
            .filter((x) => x.scrollWidth > x.clientWidth + 3)
            .map((x) => x.tagName + " " + x.innerText.slice(0, 18)),
        ]),
      );
    }
    const click = (id) =>
      p
        .locator('[data-do="' + id + '"]')
        .first()
        .click({ timeout: 2000 });
    await snap("light");
    state.theme = "dark";
    await push();
    await snap("dark");
    const bundle = {
      file: "FaviconExtractor.dll",
      folder: "FaviconExtractor",
      current: "1.0.0.4",
      website:
        "https://github.com/cantwalkwontrun/KeepassFaviconExtractor/releases",
      manual: { latest: "1.2.0", checked: "01 Jan 2025, 12:00" },
      newer: true,
      pending: false,
    };
    // Synthetic fixtures exercise selection and bulk actions without using a real inventory.
    const inventory = [
      { file: "Example.dll", current: "3.4" },
      { file: "SampleTools.plgx", current: "1.7.3" },
      bundle,
      { file: "TestPlugin.dll", current: "2.1" },
      { file: "Bundle.dll", folder: "Bundle", current: "1.0" },
      { file: "SamplePlugin.plgx", current: "3.0.5" },
    ];
    const setItems = (items) =>
      p.evaluate((state) => window.receive({ state }), { ...state, items });
    await setItems(inventory);
    await p.setViewportSize({ width: 1200, height: 1920 });
    const favicon = p.locator("tr[data-i='2']");
    await favicon.click();
    assert((await p.locator("#detail").boundingBox()).y < 700);
    await p.setViewportSize({ width: 1140, height: 960 });
    await snap("inventory");
    assert.equal(await p.locator("tr[data-i]").count(), 6);
    assert.match(await favicon.innerText(), /1\.2\.0/);
    assert.equal(await p.locator("#detail [data-do=edit]").count(), 0);
    await favicon.click({ button: "right" });
    assert.equal(
      await p
        .locator("#pluginMenu [data-do=uninstall], #pluginMenu [data-do=edit]")
        .count(),
      0,
    );
    await p.keyboard.press("Escape");
    await click("add");
    assert.equal(await p.locator("#file option").count(), 4);
    await click("cancel");
    await click("updates");
    assert.equal(await p.locator("tr[data-i]").count(), 1);
    assert.equal(await p.locator("[data-do=all]").count(), 0);
    await p.locator("button.badge[data-do=openWebsite]").click();
    assert.deepStrictEqual(await p.evaluate(() => sent), {
      op: "openWebsite",
      file: bundle.file,
      folder: bundle.folder,
      website: bundle.website,
    });
    const supported = { ...bundle, bundle: true };
    await setItems([supported]);
    const zipPill = p.getByRole("button", {
      name: "Review ZIP update for Favicon Extractor",
    });
    assert.equal(await zipPill.count(), 1);
    await zipPill.click();
    assert.deepStrictEqual(await p.evaluate(() => sent), {
      op: "prepareBundle",
      root: state.root,
      folder: bundle.folder,
      file: bundle.file,
      tag: bundle.manual.latest,
    });
    await p.evaluate(() => receive({ error: "Unexpected ZIP layout" }));
    assert.equal(
      await p.locator("#error").innerText(),
      "Unexpected ZIP layout",
    );
    assert.equal(await p.locator("#modal [data-do=installNew]").count(), 0);
    assert(await p.isVisible("#modal [data-do=openWebsite]"));
    await click("cancel");
    const updateReview = {
      bundle: true,
      name: "Favicon Extractor",
      file: bundle.file,
      folder: bundle.folder,
      current: bundle.current,
      tag: "v1.2.0",
      asset: "Example-1.2.0.zip",
      signature: "Unsigned",
      project: "example/project",
      count: 17,
      changed: [bundle.file, "INSTALL.html"],
      protected: true,
      digest: "a".repeat(64),
      root: state.root,
    };
    const showReview = async (open) => {
      await zipPill.click();
      await p.evaluate(
        ({ review, running }) => receive({ review, running, canAsk: running }),
        { review: updateReview, running: open },
      );
    };
    await showReview(true);
    assert.match(await p.innerText("#modal"), /17 files/);
    assert.match(await p.innerText("#modal"), /INSTALL.html/);
    assert.match(await p.innerText("#modal"), /KPAU Backups/);
    assert.match(await p.innerText("#modal"), /Unsigned/);
    assert.match(await p.innerText("#modal"), /Windows approval is required/);
    assert(!(await p.innerText("#modal")).includes("Install and track"));
    await snap("zip-review");
    await p.setViewportSize({ width: 810, height: 560 });
    const approveBundle = p.locator("[data-do=installNew]");
    const boundsBundle = await approveBundle.boundingBox();
    assert(boundsBundle && boundsBundle.y + boundsBundle.height <= 560);
    await p.setViewportSize({ width: 1140, height: 960 });
    await click("installNew");
    assert.deepEqual(await p.evaluate(() => sent), {
      op: "exitForBundle",
      confirmed: true,
      review: updateReview,
    });
    await p.evaluate(() => receive({ running: true, requested: true }));
    await click("cancel");
    await p.waitForFunction(() => window.native === "discard:install");
    await showReview(false);
    assert.equal(await p.innerText("[data-do=installNew]"), "Update folder");
    await click("installNew");
    assert.deepEqual(await p.evaluate(() => sent), {
      op: "installBundle",
      confirmed: true,
      review: updateReview,
    });
    await p.evaluate(() => receive({ needsClose: true, canAsk: false }));
    await click("installNew");
    await p.waitForFunction(() => sent.op === "exitStatus");
    await p.evaluate(() => receive({ running: false }));
    assert.equal(await p.evaluate(() => sent.op), "installBundle");
    await p.evaluate(() =>
      receive({
        state: {
          ...S,
          items: [{ ...S.items[0], current: "1.2.0", newer: false }],
        },
      }),
    );
    assert.equal(await p.isVisible("#modal"), false);
    assert.equal(await p.locator("tr[data-i]").count(), 0);
    await setItems([items[0], supported]);
    await click("all");
    assert.equal(await p.evaluate(() => sent.op), "prepareUpdate");
    await p.evaluate(() => receive({ running: false, canAsk: false }));
    assert(await p.isVisible("dialog"));
    assert(!(await p.locator("dialog").innerText()).includes("Favicon"));
    assert((await p.locator("dialog").innerText()).includes("FluentTheme.dll"));
    await click("cancel");
    await click("plugins");
    await setItems([bundle, { file: bundle.file, current: "0.9" }]);
    await p.locator("tr[data-i='1']").click();
    assert.equal(await p.locator("#detail [data-do=edit]").count(), 1);
    await p.locator("tr[data-i='0']").click();
    assert.equal(await p.locator("#detail [data-do=edit]").count(), 0);
    await p.setViewportSize({ width: 1140, height: 780 });
    await push();
    await p.evaluate(() => toast("Update cancelled. No changes were made."));
    assert(await p.isVisible("#toast svg"));
    assert.equal(
      await p.locator("#toast").textContent(),
      "Update cancelled. No changes were made.",
    );
    await snap("notification");
    await p.evaluate(() => toast("<b>Problem</b>", true));
    assert.equal(
      await p.locator("#toast.problem").textContent(),
      "<b>Problem</b>",
    );
    assert.equal(await p.locator("#toast b").count(), 0);
    await p.evaluate(() => ($("toast").textContent = ""));
    const catalogue = process.env.KPAU_DIRECTORY_FIXTURE
      ? JSON.parse(fs.readFileSync(process.env.KPAU_DIRECTORY_FIXTURE, "utf8"))
      : {
          updated: Math.floor(Date.now() / 1000),
          entries: [
            {
              name: "FluentTheme",
              group: "Utilities",
              id: "fluenttheme",
              summary: "Appearance",
              details: "<img src=x onerror=alert(1)>",
              v2: true,
            },
            {
              name: "QrCodeGenerator",
              group: "Integration & Transfer",
              id: "qrcodegen",
              summary: "QR codes",
              v2: true,
            },
            {
              name: "DB_Backup",
              group: "Backup",
              id: "dbbackup",
              v1: true,
              summary: "Copy databases",
            },
            {
              name: "KPSimpleBackup",
              project: "marvinweber/KPSimpleBackup",
              group: "Backup",
              id: "kpsimplebackup",
              v2: true,
              summary: "Database backups",
            },
          ],
        };
    // This mock represents a fresh directory, even with an older saved fixture.
    catalogue.updated = Math.floor(Date.now() / 1000);
    await click("discover");
    assert.deepEqual(await p.evaluate(() => sent), {
      op: "catalogue",
      refresh: false,
    });
    await p.evaluate(() => receive({ directoryError: "No connection" }));
    assert((await p.innerText("main")).includes("No connection"));
    await click("reloadCatalogue");
    assert.equal(await p.evaluate(() => sent.refresh), true);
    await p.evaluate((catalogue) => receive({ catalogue }), catalogue);
    assert.equal(
      await p.locator(".entry").count(),
      catalogue.entries.filter((x) => x.v2).length,
    );
    await snap("discover");
    const direct = p.getByRole("checkbox", { name: "Direct install only" });
    const hide = p.getByRole("checkbox", { name: "Hide installed" });
    assert(!(await direct.isChecked()) && !(await hide.isChecked()));
    const rowsInDirectory = p.locator("#entries .entry");
    const listed = await rowsInDirectory.count();
    const installedCount = await p.locator(".entry .good").count();
    const installIndexes = await p
      .locator("#entries [data-get]")
      .evaluateAll((nodes) => nodes.map((n) => n.dataset.get));
    assert(installIndexes.length > 0 && installedCount > 0);
    await hide.check();
    assert.equal(await rowsInDirectory.count(), listed - installedCount);
    assert.equal(await p.locator(".entry .good").count(), 0);
    assert((await p.innerText("#entries")).includes("QrCodeGenerator"));
    await direct.focus();
    await p.keyboard.press("Space");
    assert.deepEqual(
      await rowsInDirectory.evaluateAll((nodes) =>
        nodes.map((n) => n.dataset.entry),
      ),
      installIndexes,
    );
    assert.equal(
      parseInt(await p.innerText("#results")),
      installIndexes.length,
    );
    await snap("filters");
    await hide.uncheck();
    assert.equal(await rowsInDirectory.count(), installIndexes.length);
    await hide.check();
    await click("reloadCatalogue");
    await p.evaluate(
      (catalogue) => receive({ catalogue, offline: true }),
      catalogue,
    );
    assert((await direct.isChecked()) && (await hide.isChecked()));
    await click("plugins");
    await click("discover");
    assert((await direct.isChecked()) && (await hide.isChecked()));
    await p.selectOption("#group", "Backup");
    await p.fill("#query", "KPSimpleBackup");
    assert.equal(await rowsInDirectory.count(), 1);
    const withState = (extra) =>
      p.evaluate((s) => receive({ state: s }), { ...state, ...extra });
    await withState({ nestedFiles: ["KPSimpleBackup-2.0.plgx"] });
    assert.equal(await rowsInDirectory.count(), 0);
    await withState({
      items: [
        ...items,
        {
          file: "Missing.plgx",
          missing: true,
          rule: { feed: { repo: "marvinweber/KPSimpleBackup" } },
        },
      ],
    });
    assert.equal(await rowsInDirectory.count(), 1);
    await withState({
      items: [
        ...items,
        {
          file: "Other.plgx",
          rule: { feed: { repo: "MarvinWeber/kpsimplebackup" } },
        },
      ],
    });
    assert.equal(await rowsInDirectory.count(), 0);
    await withState({ root: "" });
    assert.equal(await rowsInDirectory.count(), 0);
    await push();
    await p.selectOption("#generation", "v1");
    assert.equal(await rowsInDirectory.count(), 0);
    assert((await p.innerText("#entries")).includes("KeePass 2.x only"));
    await click("resetDirectory");
    assert(!(await direct.isChecked()) && !(await hide.isChecked()));
    assert.equal(await rowsInDirectory.count(), listed);
    await click("reloadCatalogue");
    await p.evaluate((catalogue) => receive({ catalogue }), catalogue);
    await p.fill("#query", "fluent theme");
    await p.selectOption("#group", "Utilities");
    assert.equal(
      await p.locator(".entry").first().locator("strong").innerText(),
      "FluentTheme",
    );
    assert.equal(
      await p.locator(".entry").first().locator(".good").innerText(),
      "Installed",
    );
    await p.locator(".entry").first().click();
    assert.equal(await p.locator("#modal img").count(), 0);
    await snap("listing");
    assert.equal(await p.locator("#getListing").count(), 0);
    await p.locator("#listing").click();
    assert.deepEqual(await p.evaluate(() => sent), {
      op: "openEntry",
      id: "fluenttheme",
    });
    await p.evaluate(() => receive({}));
    await click("cancel");
    await p.fill("#query", "no such plugin xxx");
    await click("resetDirectory");
    await p.selectOption("#group", "Backup");
    await p.selectOption("#generation", "v1");
    assert((await p.innerText("#entries")).includes("DB_Backup"));
    await p.selectOption("#generation", "v2");
    assert(!(await p.innerText("#entries")).includes("DB_Backup"));
    await p.keyboard.press("F5");
    assert.equal(await p.evaluate(() => sent.refresh), true);
    await p.evaluate(
      (catalogue) => receive({ catalogue, offline: true }),
      catalogue,
    );
    assert((await p.innerText("main")).includes("saved directory"));
    await click("reloadCatalogue");
    await p.evaluate((catalogue) => receive({ catalogue }), catalogue);
    await p.setViewportSize({ width: 810, height: 560 });
    await snap("category");
    await direct.check();
    await hide.check();
    await snap("compactFilters");
    assert.equal(
      await rowsInDirectory.count(),
      await p.locator("[data-get]").count(),
    );
    assert(
      await p
        .locator(".directoryOptions")
        .evaluate((el) => el.scrollWidth <= el.clientWidth),
    );
    await p.fill("#query", "KPSimpleBackup");
    await p.locator(".entry").first().click();
    await p.locator("#getListing").click({ timeout: 2000 });
    const req = await p.evaluate(() => sent);
    assert.deepEqual(req, {
      op: "prepareInstall",
      root: state.root,
      id: "kpsimplebackup",
      name: "KPSimpleBackup",
      project: "marvinweber/KPSimpleBackup",
    });
    await p.evaluate(() => receive({ error: "No verified release" }));
    assert(await p.isVisible("#publisher"));
    assert.equal(await p.locator("[data-do=installNew]").count(), 0);
    await click("cancel");
    const installButton = p.getByRole("button", {
      name: "Install KPSimpleBackup",
    });
    await installButton.click();
    const reviewNew = {
      name: req.name,
      file: "KPSimpleBackup.plgx",
      signature: "PLGX package",
      project: req.project,
      tag: "1.2",
      asset: "KPSimpleBackup.plgx",
      digest: "d".repeat(64),
      root: state.root,
      local: "d".repeat(64),
    };
    const reviewReply = (running) =>
      p.evaluate(
        ({ review, running }) => receive({ review, running, canAsk: running }),
        { review: reviewNew, running },
      );
    await reviewReply(true);
    await click("installNew");
    assert.deepEqual(await p.evaluate(() => sent), {
      op: "exitForInstall",
      confirmed: true,
      review: reviewNew,
    });
    await p.evaluate(() => receive({ running: true, requested: true }));
    await click("cancel");
    await p.waitForFunction(() => window.native === "discard:install", null, {
      timeout: 2000,
    });
    assert.equal(await p.evaluate(() => sent.op), "exitForInstall");
    await installButton.click();
    await reviewReply(false);
    assert((await p.innerText("#modal")).includes("Ask first"));
    await snap("install");
    await click("installNew");
    assert.deepEqual(await p.evaluate(() => sent), {
      op: "installPlugin",
      confirmed: true,
      review: reviewNew,
    });
    await p.evaluate(() => receive({ needsClose: true, canAsk: false }));
    await click("installNew");
    await p.waitForFunction(() => sent.op === "exitStatus");
    await p.evaluate(() => receive({ running: false }));
    assert.equal(await p.evaluate(() => sent.op), "installPlugin");
    await p.evaluate(
      (review) =>
        receive({
          state: {
            ...S,
            items: [
              ...S.items,
              {
                file: review.file,
                rule: { mode: "ask", feed: { repo: review.project } },
              },
            ],
          },
        }),
      reviewNew,
    );
    assert.equal(await installButton.count(), 0);
    assert.equal(await rowsInDirectory.count(), 0);
    await direct.uncheck();
    await hide.uncheck();
    assert(await p.locator(".entry .good").count());
    await direct.check();
    await hide.check();
    await push();
    await p.fill("#query", "");
    await p.selectOption("#generation", "v1");
    assert.equal(await p.locator("[data-get]").count(), 0);
    await click("removed");
    assert((await p.innerText("main")).includes("No removed plugins"));
    state.removed = [
      {
        file: "YetAnotherFaviconDownloader.plgx",
        stamp: 1797234700,
        local: true,
        download: true,
      },
      {
        file: "QrCodeGenerator.plgx",
        stamp: 1797234560,
        local: true,
        download: false,
      },
      {
        file: "GlobalSearch.plgx",
        stamp: 1797234000,
        local: false,
        download: true,
      },
    ];
    await push();
    await snap("removedSmall");
    await p.setViewportSize({ width: 1140, height: 780 });
    await snap("removed");
    await p.locator("[data-method=local]").first().click();
    const request = {
      root: state.root,
      file: state.removed[0].file,
      download: false,
      stamp: state.removed[0].stamp,
    };
    assert.deepEqual(await p.evaluate(() => sent), {
      op: "prepareRecovery",
      ...request,
    });
    const review = {
      signature: "PLGX package",
      source:
        state.root +
        "\\KPAU Removed Plugins\\" +
        request.file +
        ".1797234700.disabled",
      legacy: true,
      digest: "b".repeat(64),
    };
    await p.evaluate((review) => receive({ review }), review);
    assert((await p.innerText("#modal")).includes("No checksum"));
    await snap("recovery");
    await click("cancel");
    assert.equal(await p.evaluate(() => sent.op), "prepareRecovery");
    await p.locator("[data-method=download]").last().click();
    assert.equal(await p.evaluate(() => sent.download), true);
    const online = {
      version: "2.1",
      source: "Example/Plugin",
      digest: "a".repeat(64),
      asset: "GlobalSearch.plgx",
    };
    await p.evaluate((review) => receive({ review }), online);
    await click("confirmRecovery");
    assert.deepEqual(await p.evaluate(() => sent), {
      op: "recoverPlugin",
      root: state.root,
      file: online.asset,
      download: true,
      stamp: state.removed[2].stamp,
      confirmed: true,
      review: online,
    });
    await p.evaluate(() => receive({ error: "Exit KeePass" }));
    await click("cancel");
    await p.locator("[data-method=find]").click();
    assert.equal(await p.inputValue("#query"), "QR Code Generator");
    assert(!(await direct.isChecked()) && !(await hide.isChecked()));
    assert((await p.innerText("#entries")).includes("QrCodeGenerator"));
    state.removed = [];
    await click("plugins");
    await push();
    await p.locator("button.badge").hover();
    await snap("pill");
    const popup = p.locator("#pluginMenu");
    const chooseMenu = (id) =>
      popup.locator('[data-do="' + id + '"]').click({ timeout: 2000 });
    const rightClick = (selector) =>
      p.locator(selector).click({ button: "right" });
    await rightClick('tr[data-i="0"] td:nth-child(3)');
    assert(await popup.isVisible());
    await snap("context");
    await chooseMenu("update");
    assert.equal(await p.evaluate(() => sent.op), "prepareUpdate");
    await p.evaluate(() => receive({ running: false }));
    await click("cancel");
    await rightClick('tr[data-i="1"] .name');
    assert.equal(await p.locator("tr.selected").getAttribute("data-i"), "1");
    await chooseMenu("openWebsite");
    assert.deepEqual(await p.evaluate(() => sent), {
      op: "openWebsite",
      file: items[1].file,
      website: items[1].website,
    });
    await p.evaluate(() => receive({}));
    await p.locator("tr.selected").press("Shift+F10");
    assert(await popup.isVisible());
    await p.keyboard.press("End");
    assert.equal(
      await p.evaluate(() => document.activeElement.dataset.do),
      "uninstall",
    );
    await p.keyboard.press("ArrowUp");
    assert.equal(
      await p.evaluate(() => document.activeElement.dataset.do),
      "remove",
    );
    await p.keyboard.press("Escape");
    assert(await popup.isHidden());
    assert(await p.locator("tr.selected:focus").count());
    await click("more");
    await chooseMenu("remove");
    assert(await p.isVisible("[data-do=forget]"));
    await click("cancel");
    await p.fill("#query", "Advanced");
    await rightClick('tr[data-i="3"] td:first-child');
    assert.equal(await popup.locator("[data-do=remove]").count(), 0);
    await chooseMenu("uninstall");
    assert((await p.innerText("#modal")).includes(items[3].file));
    assert.equal(
      await p.innerText(".recoveryPath"),
      state.root + "\\KPAU Removed Plugins",
    );
    await snap("removal");
    await click("cancel");
    assert.equal(await p.evaluate(() => sent.op), "openWebsite");
    await click("more");
    await chooseMenu("uninstall");
    await click("confirmRemoval");
    assert.deepEqual(await p.evaluate(() => sent), {
      op: "removePlugin",
      file: items[3].file,
      root: state.root,
      local: items[3].local,
      confirmed: true,
    });
    await p.evaluate(() => receive({ error: "Exit KeePass" }));
    assert.equal(await p.innerText("#error"), "Exit KeePass");
    await click("cancel");
    await p.fill("#query", "");
    await p.locator('tr[data-i="0"]').click();
    await p.mouse.move(0, 0);
    await p.evaluate(() => window.trayAction("openPlugins"));
    assert.deepEqual(await p.evaluate(() => sent), { op: "openPlugins" });
    await p.evaluate(() => receive({ error: "Plugins folder unavailable" }));
    assert.equal(await p.evaluate(() => native), "tray:show");
    assert.equal(await p.innerText("#toast"), "Plugins folder unavailable");
    await click("openPlugins");
    assert.deepEqual(await p.evaluate(() => sent), { op: "openPlugins" });
    await p.evaluate(() => receive({}));
    assert.equal(await p.locator('tr[tabindex="0"]').count(), 1);
    await p.locator('tr[tabindex="0"]').focus();
    await p.keyboard.press("ArrowDown");
    assert.equal(
      await p.locator('tr[tabindex="0"]').getAttribute("data-i"),
      "1",
    );
    await p.keyboard.press("ArrowUp");
    assert.equal(
      await p.locator('tr[tabindex="0"]').getAttribute("data-i"),
      "0",
    );
    const ready = p.locator("button.badge[data-do=update]");
    assert.equal(await ready.count(), 1);
    assert.equal(
      await p
        .getByRole("button", { name: "Update ready for Fluent Theme" })
        .count(),
      1,
    );
    await p.locator('tr[data-i="1"] td:first-child').click();
    assert.equal(await p.locator("tr.selected").getAttribute("data-i"), "1");
    await ready.locator("svg").click();
    assert.deepEqual(await p.evaluate(() => sent), {
      op: "prepareUpdate",
      file: items[0].file,
      local: items[0].local,
      digest: items[0].rule.latest.digest,
    });
    assert.equal(await p.locator("tr.selected").getAttribute("data-i"), "0");
    await p.evaluate(() => receive({ running: true, canAsk: true }));
    assert(await p.isVisible("[data-do=askExit]"));
    await click("cancel");
    assert.equal(await p.evaluate(() => sent.op), "prepareUpdate");
    await click("edit");
    await snap("edit");
    await click("saveRule");
    assert.equal((await p.evaluate(() => sent)).op, "rule");
    await push();
    await click("notes");
    assert.equal(await p.locator(".notes").textContent(), "<test> notes");
    await click("cancel");
    await click("add");
    await click("pick");
    await click("probe");
    assert.equal((await p.evaluate(() => sent)).op, "probe");
    await p.evaluate(() =>
      receive({
        owner: "test/a",
        assets: [{ tag: "v1.2", asset: "test-1.2.plgx" }],
      }),
    );
    assert.equal(await p.inputValue("#asset"), "test-{version}.plgx");
    await click("cancel");
    // Rebuilding the view must not accumulate handlers or issue duplicate checks.
    for (let visit = 0; visit < 3; visit++) {
      await click("history");
      await click("updates");
      await click("plugins");
      assert.equal(await p.innerText("main h1"), "Plugins");
    }
    await p.evaluate(() => {
      window.requestOps.length = 0;
      window.trayAction("check");
      window.trayAction("check");
    });
    assert.equal(await p.innerText("main h1"), "Updates");
    // Keep the response pending over another browser turn.
    await p.evaluate(() => window.trayAction("check"));
    assert.deepEqual(await p.evaluate(() => window.requestOps), ["check"]);
    assert.deepEqual(await p.evaluate(() => sent), { op: "check" });
    await p.evaluate(() => window.trayAction("settings"));
    assert.equal(await p.innerText("main h1"), "Updates");
    await p.evaluate(() => receive({}));
    await p.evaluate(() => window.trayAction("settings"));
    assert.equal(await p.innerText("main h1"), "Settings");
    assert(await p.isDisabled('[data-do="saveSettings"]'));
    await snap("settings");
    assert.equal(
      await p
        .getByRole("switch", {
          name: "Install plugin updates automatically",
          exact: true,
        })
        .count(),
      1,
    );
    assert.equal(
      await p.getByLabel("Scheduled checks", { exact: true }).count(),
      1,
    );
    assert.equal(
      await p
        .getByRole("switch", {
          name: "Check for KPAU updates on launch",
          exact: true,
        })
        .count(),
      1,
    );
    await p.selectOption("#hours", "1");
    await p.locator("#auto_app").check();
    assert(await p.isDisabled("[data-do=checkApp]"));
    assert.equal(await p.evaluate(() => native), "draft:on");
    await p.evaluate(() => window.trayAction("updates"));
    await p.evaluate(() => {
      window.sent = null;
      window.trayAction("check");
      window.trayAction("settings");
    });
    assert.equal(await p.evaluate(() => sent), null);
    assert.equal(await p.inputValue("#hours"), "1");
    assert(await p.isChecked("#auto_app"));
    assert.equal(await p.evaluate(() => native), "draft:on");
    await p.evaluate(() => window.confirmClose());
    assert(await p.isVisible("#modal"));
    await click("cancel");
    await click("discard");
    assert.equal(await p.inputValue("#hours"), "24");
    assert.equal(await p.evaluate(() => native), "draft:off");
    await p.locator("#auto_plugins").focus();
    await p.keyboard.press("Space");
    assert(!(await p.isChecked("#auto_plugins")));
    await p.keyboard.press("Space");
    assert(await p.isChecked("#auto_plugins"));
    await p.locator("#auto_plugins").uncheck();
    await p.locator("#auto_app").check();
    await p.selectOption("#sourceKind", "https");
    await p.fill("#app_feed", "http://example.net/bad");
    await click("saveSettings");
    assert.equal(await p.getAttribute("#app_feed", "aria-invalid"), "true");
    assert.equal(await p.evaluate(() => document.activeElement.id), "app_feed");
    await p.fill("#app_feed", "https://example.net/kpau/");
    await click("choose");
    await click("browse");
    assert.equal(await p.evaluate(() => sent.confirmed), 3);
    await push();
    assert(await p.isChecked("#auto_app"));
    assert(!(await p.isChecked("#auto_plugins")));
    assert.equal(await p.inputValue("#sourceKind"), "https");
    assert.equal(await p.inputValue("#app_feed"), "https://example.net/kpau/");
    await click("saveSettings");
    let saved = await p.evaluate(() => sent);
    assert(
      saved.auto_app &&
        !saved.auto_plugins &&
        saved.hours === 24 &&
        saved.notify,
    );
    await p.evaluate((preferences) => receive({ preferences }), saved);
    await p.selectOption("#hours", "0");
    await p.locator("#auto_plugins").check();
    assert.equal(await p.inputValue("#hours"), "24");
    await p.selectOption("#hours", "0");
    assert(!(await p.isChecked("#auto_plugins")));
    await p.locator("#auto_app").uncheck();
    await click("saveSettings");
    saved = await p.evaluate(() => sent);
    assert(!saved.auto_app && !saved.auto_plugins && !saved.hours);
    await p.evaluate((preferences) => receive({ preferences }), saved);
    await click("plugins");
    assert((await p.locator("table").innerText()).includes("Auto paused"));
    await push();
    await p.setViewportSize({ width: 810, height: 560 });
    await p.locator('tr[data-i="0"]').click();
    await snap("small");
    await rightClick("tr.selected td:last-child");
    const bounds = await popup.boundingBox();
    assert(
      bounds.x >= 0 &&
        bounds.y >= 0 &&
        bounds.x + bounds.width <= 810 &&
        bounds.y + bounds.height <= 560,
    );
    await p.mouse.click(5, 5);
    assert(await popup.isHidden());
    assert(
      await ready.evaluate(
        (b) =>
          b.getBoundingClientRect().right <=
          b.parentElement.getBoundingClientRect().right,
      ),
    );
    async function prepare(running, canAsk = true) {
      await p.locator("#detail [data-do=update]:not(.badge)").click();
      assert.equal(await p.evaluate(() => sent.op), "prepareUpdate");
      await p.evaluate((r) => receive(r), { running, canAsk });
    }
    await prepare(false);
    assert(await p.isVisible("[data-do=install]"));
    await click("cancel");
    await prepare(true);
    assert((await p.innerText("#foot")).includes("Running"));
    await snap("close");
    assert((await p.innerText("#modal")).includes("all KeePass windows"));
    await click("cancel");
    assert.equal(await p.evaluate(() => sent.op), "prepareUpdate");
    await prepare(true);
    await click("askExit");
    assert.deepEqual(await p.evaluate(() => sent), {
      op: "closeKeePass",
      file: items[0].file,
      local: items[0].local,
      digest: items[0].rule.latest.digest,
      confirmed: true,
    });
    await p.evaluate(() => receive({ running: true, requested: true }));
    await snap("wait");
    await p.waitForFunction(() => sent.op === "exitStatus");
    await p.keyboard.press("Escape");
    await p.evaluate(() => receive({ running: false }));
    assert.equal(await p.evaluate(() => sent.op), "exitStatus");
    assert(!(await p.isVisible("#modal")));
    await prepare(true, false);
    await click("manualExit");
    await p.evaluate(() => {
      waiting.until = 0;
    });
    await p.waitForFunction(() => $("error").innerText.includes("two minutes"));
    assert.equal(await p.evaluate(() => sent.op), "prepareUpdate");
    await click("cancel");
    await prepare(true);
    await click("askExit");
    await p.evaluate(() => receive({ running: true, requested: true }));
    await p.waitForFunction(() => sent.op === "exitStatus");
    await p.evaluate(() => {
      receive({ running: true });
      window.sent = {};
    });
    await p.waitForFunction(() => sent.op === "exitStatus");
    await p.evaluate(() => receive({ running: false }));
    assert.deepEqual(await p.evaluate(() => sent), {
      op: "update",
      file: items[0].file,
      local: items[0].local,
      digest: items[0].rule.latest.digest,
      more: false,
    });
    await p.evaluate(() => receive({ needsClose: true, canAsk: true }));
    assert(await p.isVisible("[data-do=askExit]"));
    await click("cancel");
    await p.evaluate(() => window.trayAction("updates"));
    assert.equal(await p.innerText("main h1"), "Updates");
    items[1].pending = true;
    await push();
    assert.equal(await ready.count(), 2);
    await p.fill("#query", "KeePassOTP");
    assert.equal(await ready.count(), 1);
    for (const key of ["Enter", "Space"]) {
      await p.evaluate(() => (window.sent = null));
      await ready.focus();
      await ready.press(key);
      assert.deepEqual(await p.evaluate(() => sent), {
        op: "prepareUpdate",
        file: items[1].file,
        local: items[1].local,
        digest: items[1].rule.latest.digest,
      });
      await p.evaluate(() => receive({ running: false }));
      assert.equal(await p.locator("#installList>div").count(), 1);
      assert((await p.innerText("#installList")).includes(items[1].file));
      await p.keyboard.press("Escape");
      assert(await ready.evaluate((b) => document.activeElement === b));
      assert.equal(await p.evaluate(() => sent.op), "prepareUpdate");
    }
    await p.fill("#query", "No_matches");
    assert(await p.isDisabled("[data-do=all]"));
    await p.fill("#query", "");
    await click("all");
    assert.equal(await p.evaluate(() => sent.op), "prepareUpdate");
    await p.evaluate(() => receive({ running: true, canAsk: true }));
    await click("askExit");
    await p.evaluate(() => receive({ running: false, requested: false }));
    assert.equal(await p.evaluate(() => sent.file), items[0].file);
    assert(await p.evaluate(() => sent.more));
    await p.evaluate(() => receive({ error: "Simulated first failure" }));
    await click("install");
    assert.equal(await p.evaluate(() => sent.file), items[0].file);
    await p.evaluate(() => receive({ message: "OK" }));
    assert.equal(await p.evaluate(() => sent.file), items[1].file);
    assert(!(await p.evaluate(() => sent.more)));
    await p.evaluate(() => receive({ error: "Simulated second failure" }));
    assert.equal(await p.locator("#installList>div").count(), 1);
    await click("install");
    assert.equal(await p.evaluate(() => sent.file), items[1].file);
    items[1].pending = false;
    items[0].pending = false;
    items[0].rule.error = "Unavailable";
    await push();
    assert(
      !(await p.locator("main").innerText()).includes("No pending updates"),
    );
    assert(await p.isVisible(".warning"));
    items[0].pending = true;
    delete items[0].rule.error;
    await push();
    await click("history");
    await click("plugins");
    await p.setViewportSize({ width: 1140, height: 780 });
    state.items = [items[0]];
    state.accent = "#9a0089";
    await push();
    await snap("solo");
    await ready.click();
    assert.equal(await p.evaluate(() => sent.file), items[0].file);
    await p.evaluate(() => receive({ running: false }));
    await click("cancel");
    state.hours = 1;
    state.running = true;
    state.writable = false;
    state.task = "missing";
    state.root = "C:\\Program Files\\KeePass Password Safe 2";
    await push();
    assert((await p.innerText("#sched")).includes("While KPAU is open"));
    assert((await p.innerText("#sched")).includes("Checks only"));
    await p.evaluate(() => {
      clearTimeout(checkTimer);
      if (draft) throw Error("Unexpected draft " + JSON.stringify(draft));
      checkWhileOpen();
    });
    assert.equal(await p.evaluate(() => sent.op), "foreground");
    await push();
    await click("settings");
    assert(
      (await p.innerText("#scheduleHint")).includes("Windows task missing"),
    );
    assert(
      (await p.innerText("#auto_pluginsHint")).includes("Windows approval"),
    );
    await snap("schedule");
    state.background = true;
    state.service = "running";
    await push();
    assert((await p.innerText("#sched")).includes("Background service"));
    assert((await p.innerText("#backgroundHint")).includes("Unsigned"));
    assert(await p.isChecked("#background"));
    await snap("service");
    await p.locator("#background").uncheck();
    await click("saveSettings");
    assert.equal(await p.evaluate(() => sent.background), false);
    state.background = false;
    state.service = "paused";
    await push();
    assert(!(await p.isChecked("#background")));
    delete state.background;
    delete state.service;
    for (const status of ["disabled", "mismatch", "unknown", "inactive"]) {
      state.task = status;
      await push();
      assert((await p.innerText("#sched")).includes("Paused"));
      assert(!(await p.innerText("#sched")).includes("Hourly"));
    }
    state.task = "off";
    await click("plugins");
    state.running = true;
    state.writable = false;
    state.auto_plugins = false;
    state.hours = 0;
    state.root = "C:\\Program Files\\KeePass Password Safe 2";
    await push();
    await click("settings");
    await p.selectOption("#hours", "1");
    await p.locator("#auto_plugins").check();
    await p.locator("#auto_app").check();
    assert((await p.innerText("#sched")).includes("Manual checks"));
    await snap("draft");
    assert(
      (await p.innerText("#auto_pluginsHint")).includes("Windows approval"),
    );
    assert(
      await p.evaluate(
        () => $("prefsBody").scrollHeight === $("prefsBody").clientHeight,
      ),
    );
    await p.setViewportSize({ width: 810, height: 560 });
    await p.selectOption("#sourceKind", "https");
    await p.fill("#app_feed", "https://example.net/kpau/");
    await snap("compact");
    assert(
      await p.evaluate(
        () =>
          document.querySelector("#prefsBody").scrollWidth <=
          document.querySelector("#prefsBody").clientWidth,
      ),
    );
    await p.keyboard.press("Control+s");
    assert.equal(await p.evaluate(() => sent.op), "settings");
    await p.evaluate(() =>
      receive({
        error: "Unable to register",
        saved: { hours: 0, auto_app: false, auto_plugins: false },
      }),
    );
    assert(await p.isVisible("#saveError"));
    assert.equal(await p.inputValue("#hours"), "1");
    await p.evaluate(() => window.confirmClose());
    await click("exit");
    assert.equal(await p.evaluate(() => native), "discard:close");
    await click("cancel");
    await click("discard");
    await click("plugins");
    await p.setViewportSize({ width: 1140, height: 780 });
    state.theme = "light";
    state.items = [
      { ...items[0], rule: null, pending: false, current: "1.53" },
    ];
    state.hours = 0;
    state.checked = "";
    await push();
    await snap("one");
    await rightClick("#detail h2");
    assert(await popup.isVisible());
    await p.keyboard.press("Escape");
    assert.equal(await ready.count(), 0);
    await click("settings");
    await p.locator("#auto_app").check();
    assert(await p.isVisible("#sourceLine"));
    assert.equal(await p.inputValue("#sourceKind"), "github");
    assert((await p.innerText("#sourceHint")).includes("cantwalkwontrun/KPAU"));
    assert(!(await p.isVisible("#feedLine")));
    await click("saveSettings");
    saved = await p.evaluate(() => sent);
    assert.equal(saved.app_feed, githubFeed);
    await p.evaluate((preferences) => receive({ preferences }), saved);
    await p.selectOption("#sourceKind", "local");
    await click("saveSettings");
    saved = await p.evaluate(() => sent);
    assert.strictEqual(saved.app_feed, "");
    await p.evaluate((preferences) => receive({ preferences }), saved);
    assert.equal(await p.inputValue("#sourceKind"), "local");
    await p.selectOption("#sourceKind", "github");
    await click("saveSettings");
    saved = await p.evaluate(() => sent);
    assert.equal(saved.app_feed, githubFeed);
    await p.evaluate((preferences) => receive({ preferences }), saved);
    await p.evaluate(() => receive({ preferences: { auto_app: false } }));
    await p.locator("#auto_app").check();
    assert(!(await p.isVisible("#feedLine")));
    await p.selectOption("#sourceKind", "https");
    assert(await p.isVisible("#feedLine"));
    await p.locator("#auto_app").uncheck();
    assert(!(await p.isVisible("#feedLine")));
    await click("plugins");
    state.items = [{ ...items[0], pending: false, missing: true }];
    await push();
    await click("more");
    assert.equal(await popup.locator("[data-do=uninstall]").count(), 0);
    await p.keyboard.press("Escape");
    assert(await p.isVisible("[data-do=remove]"));
    await click("remove");
    await click("cancel");
    state.items = [];
    state.root = "";
    await push();
    await snap("empty");
    await p.evaluate(() => {
      window.sent = null;
      window.trayAction("check");
    });
    assert.equal(await p.evaluate(() => sent), null);
    assert.equal(await p.locator("[data-do=openPlugins]").count(), 0);
    await click("choose");
    assert(await p.isVisible("[data-do=browse]"));
    await p.evaluate(() => window.trayAction("settings"));
    assert(await p.isVisible("[data-do=browse]"));
    await click("cancel");
    await p.evaluate(() => {
      checkedApp = false;
      receive({ state: { ...S, auto_app: true } });
    });
    assert.equal(await p.evaluate(() => sent.op), "appCheck");
    const offer = {
      version: "0.7.9",
      review: "a".repeat(64),
      notes:
        "You can now review KPAU updates before installing them. Choose Later to keep working, or install the update when you’re ready.\n\nTo check again, go to Settings → Application updates → Check now.",
    };
    const present = async (appUpdate) =>
      p.evaluate((appUpdate) => receive({ appUpdate }), appUpdate);
    const preview = async (theme) => {
      await p.evaluate((theme) => {
        S.theme = theme;
        colors();
      }, theme);
      await p
        .locator("#modal")
        .screenshot({ path: path.join(output, "whats-new-" + theme + ".png") });
    };
    await present(offer);
    assert.equal(await p.innerText("#dtitle"), "What’s new");
    assert(
      (await p.innerText("#releaseVersions")).includes("v0.7.8 installed"),
    );
    assert(
      (await p.innerText("#releaseVersions")).includes("v0.7.9 available"),
    );
    assert.equal(
      await p.evaluate(() => document.activeElement.innerText),
      "Later",
    );
    await preview("dark");
    await preview("light");
    await click("cancel");
    assert(!(await p.isVisible("#modal")));
    assert.deepEqual(await p.evaluate(() => sent), { op: "appCheck" });
    await click("settings");
    await click("checkApp");
    assert.deepEqual(await p.evaluate(() => sent), {
      op: "appCheck",
      manual: true,
    });
    await present({
      ...offer,
      notes:
        "<img src=x onerror=alert(1)>\n" +
        "Very long release notes. ".repeat(90),
    });
    assert.equal(await p.locator(".releaseNotes img").count(), 0);
    await p.setViewportSize({ width: 810, height: 560 });
    assert(
      await p.evaluate(() => {
        const area = document.querySelector(".releaseBody");
        return (
          area.scrollHeight > area.clientHeight &&
          $("modal").scrollWidth === $("modal").clientWidth &&
          document.querySelector("[data-do=appInstall]").getBoundingClientRect()
            .bottom < innerHeight
        );
      }),
    );
    await p.keyboard.press("Escape");
    assert(!(await p.isVisible("#modal")));
    await click("checkApp");
    await present({ ...offer, notes: "" });
    assert((await p.innerText(".releaseNotes")).includes("no published notes"));
    await click("appInstall");
    assert.deepEqual(await p.evaluate(() => sent), {
      op: "appInstall",
      review: offer.review,
    });
    await p.keyboard.press("Escape");
    assert(await p.isVisible("#modal"));
    assert(await p.isDisabled("[data-do=appInstall]"));
    await p.evaluate(() =>
      receive({ error: "The release changed. Check again." }),
    );
    assert((await p.innerText("#error")).includes("release changed"));
    await click("cancel");
    await click("checkApp");
    await p.evaluate(() =>
      receive({ message: "No newer KPAU release found." }),
    );
    assert(!(await p.isVisible("#modal")));
    await click("plugins");
    state.theme = "light";
    state.root = "C:\\KeePass\\" + "Long folder ".repeat(16);
    state.hours = 24;
    state.auto_app = true;
    state.app_feed = "https://example.net/kpau/";
    await push();
    await p.setViewportSize({ width: 810, height: 560 });
    await click("settings");
    await p.selectOption("#hours", "6");
    await p.locator("#theme").focus();
    assert(
      await p.evaluate(
        () =>
          $("prefsBody").scrollWidth <= $("prefsBody").clientWidth &&
          $("theme").getBoundingClientRect().bottom <=
            $("prefsBody").getBoundingClientRect().bottom,
      ),
    );
    await snap("long");
    await p.selectOption("#theme", "system");
    assert.equal(
      await p.locator("#theme option:checked").innerText(),
      "System default",
    );
    await click("saveSettings");
    saved = await p.evaluate(() => sent);
    assert.equal(saved.theme, "system");
    await p.evaluate((preferences) => receive({ preferences }), saved);
    for (const colorScheme of ["dark", "light"]) {
      await p.emulateMedia({ colorScheme });
      await p.waitForFunction(
        (dark) => document.documentElement.classList.contains("dark") === dark,
        colorScheme === "dark",
        { timeout: 3000 },
      );
      assert.equal(await p.inputValue("#theme"), "system");
    }
    // A quiet service poll may finish while the user is editing Settings.
    await p.evaluate(() => {
      S.service = "running";
      S.background = false;
      render();
      send("foreground");
    });
    await p.selectOption("#hours", "0");
    await p.evaluate(() => receive({ state: { ...S, hours: 12 } }));
    assert.equal(await p.inputValue("#hours"), "0");
    await click("saveSettings");
    assert.equal(await p.evaluate(() => sent.op), "settings");
    await p.evaluate(() => {
      receive({ preferences: { ...sent, hours: 0 } });
      checkWhileOpen();
    });
    assert.equal(await p.evaluate(() => sent.op), "refresh");
    await p.evaluate(() => receive({ state: S }));
    // A synchronous failure in the native bridge must release the busy state.
    assert(await p.evaluate(() => {
      const original = ipc.postMessage;
      try {
        ipc.postMessage = () => { throw Error("bridge unavailable"); };
        send("refresh");
        return !working && !$("main").inert && $("toast").classList.contains("problem");
      } finally {
        ipc.postMessage = original;
      }
    }));
    if (issues.length) throw Error(issues.join(", "));
    console.log("PASS");
  } finally {
    await b.close();
  }
})().catch((e) => {
  console.error(e);
  process.exitCode = 1;
});
