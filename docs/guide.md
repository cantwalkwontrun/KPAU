# KPAU user and developer guide

[Download KPAU](https://github.com/cantwalkwontrun/KPAU/releases/latest) · [Quick start](../README.md#quick-start)

Version 0.7.8 for 64-bit Windows 10 and 11. The desktop application installs and manages KeePass 2 plugins. The optional Windows service checks Fluent Theme while the app is closed. The executable has no Windows Authenticode signature. KPAU checks its own release manifest separately. It uses Microsoft Edge WebView2 for the interface and the Microsoft Visual C++ x64 runtime. No Rust or Node installation is needed to run it.

## Moving from KAU

KPAU stands for KeePass Auto Update. Your saved plugin rules, preferences and history remain in the existing data directory. The old notification ID, scheduler task name, lock file and backup suffix remain compatible. This version uses KPAU.exe and KPAU.json for future releases. A feed containing only the earlier KAU files cannot supply KPAU updates.

Open KPAU.exe directly or create a shortcut to it. A saved interval can still exist after the original Windows task has gone. KPAU checks the actual task before reporting its status. It leaves missing, disabled or unrecognised tasks alone.

## Plugins in subfolders

The Plugins page lists recognised plugin DLLs and PLGX packages one folder below Plugins. KPAU looks for a KeePass plugin reference in managed DLLs to separate plugins from supporting libraries. This is a file inventory. KeePass can show a different list of loaded plugins until it restarts.

For an existing **Plugins\\FaviconExtractor** installation from the [supported project](https://github.com/cantwalkwontrun/KeepassFaviconExtractor/releases), choose **Check for updates**. If a newer version is available, select **Review ZIP** from Plugins or Updates. The check runs only on request. Other subfolder packages require manual installation.

1. KPAU compares the version feed with the latest stable GitHub release, checks the ZIP against GitHub’s SHA-256 digest and verifies the package layout, DLL version and signature status. This supports the 17-file package including the x86 and x64 native libraries. An unknown, missing or extra file stops the update. Use **View releases** for the publisher’s instructions.
2. Check the repository, versions, download checksum and changed files. Approval applies to that package for ten minutes. A matching checksum does not establish the publisher’s identity. Decline unsigned files unless you trust their source.
3. Confirm the folder update and respond to any save prompts in KeePass. KPAU waits for KeePass to exit. Under Program Files, Windows will ask for administrator approval. The helper independently checks and downloads the same release. Keep the internet connection available.
4. KPAU stages the complete folder outside Plugins, moves the original to **KPAU Backups\\FaviconExtractor** next to the Plugins folder and checks the replacement. It attempts to restore the original if activation fails. Reopen KeePass after installation.

KPAU keeps one previous folder. For manual recovery, exit KeePass, preserve the current folder outside Plugins and move the complete backup into Plugins. Keep only one active copy. KPAU leaves a modified or unrecognised backup untouched. Folder updates are excluded from automatic installation, bulk updates and removal. Discover still installs single-plugin packages only.

## Plugin actions

Right-click a plugin in **Plugins** or **Updates**, press **Shift+F10** on its row or use **…** in its details. You can review updates, read release notes, manage the source and open the Plugins folder. Press **Esc** to dismiss the menu.

- **Open plugin website** opens the configured GitHub project or a known project page in your default browser. Hover over the command to see the address. For unknown plugins, **Browse KeePass plugins** searches the [KeePass directory](https://keepass.info/plugins.html) in **Discover**.
- **Stop tracking** removes the update rule and leaves the installed file in place.
- **Remove plugin** moves the selected DLL or PLGX into **KPAU Removed Plugins** beside the Plugins folder. It also stops tracking that file. Exit KeePass first. Check the filename before confirming, especially for plugins with support libraries. Protected installations require Windows approval. Other files, subfolders and plugin settings remain in place.

## Restore a removed plugin

1. Select **Removed**. Each entry shows the original filename and removal time. Choose **Rescan** after changing files outside KPAU. A plugin already present in the Plugins folder is hidden from this list.
2. Select **Restore** for the saved copy. KPAU compares the file with its recorded SHA-256. Files from KPAU 0.5.4 have no stored checksum. Review the warning carefully and only restore a copy you trust.
3. Alternatively, **Download again** checks the previous update source or a recognised GitHub repository. Review the version, source and checksum. This can be a newer release. Direct HTTPS sources stay pinned to the saved checksum. Unsupported packages, missing checksums or renamed assets may require manual installation. For plugins without a recognised source, **Find in directory** searches by name.
4. Exit KeePass, including its tray icon. Confirm the installation in KPAU and approve the Windows prompt if required. KPAU preserves the recovery copy and refuses to overwrite another file. An unsigned plugin still requires your approval. A matching checksum alone cannot identify the publisher.
5. Open **Plugins** and set up the update source again if needed. Recheck the background schedule for Fluent Theme. Recovery leaves tracking off.

KPAU stores removal dates, hashes, versions, prior signature status and matching update sources in its local settings. Recovery files remain under **KPAU Removed Plugins** beside the Plugins folder. Activity records their paths. For manual recovery, exit KeePass, check that no file would be overwritten, then copy the file back into **Plugins** and remove the timestamp and trailing **.disabled**.

## Discover plugins

Select **Discover** to browse the [KeePass plugin directory](https://keepass.info/plugins.html) in KPAU. Use **Ctrl+F** to search names, categories and descriptions. Choose a function such as Backup or Auto-Type. The version filter defaults to KeePass 2.x. Installed badges use matching names and tracked GitHub repositories. Select a result for details. **Open on KeePass** opens the official listing in your browser.

### Filter the directory

- **Direct install only** shows entries with an **Install** button. KPAU checks the release, package and checksum when you choose Install. The filter itself makes no download requests.
- **Hide installed** hides recognised plugins, including those installed without KPAU. Matching uses plugin names and tracked repositories. Discover also checks filenames one folder below Plugins. Files there remain outside KPAU’s single-file update and removal actions.

Both filters start off and are remembered on this PC. You can combine them with search, category and version. If there are no results, **Clear filters** restores the default view. Searching from **Removed** or a plugin’s context menu temporarily bypasses the two filters so you can find that entry.

### Install and track

1. Choose **Install** on a result or in its details. KPAU rechecks the live [KeePass directory](https://keepass.info/plugins.html) and looks for the latest stable release from the listed GitHub project. It downloads a candidate for review and checks its SHA-256 against the release metadata.
2. Check the plugin name, repository, version, file and signature. A matching checksum alone cannot establish trust in a publisher. Select **Install and track** to approve the exact file. Reviews expire after ten minutes. Cancelling discards the pending installation.
3. If KeePass is running, you can ask it to close or wait for it to exit. Respond to any save prompts. A protected installation also requires Windows administrator approval. Open KeePass again to load the plugin.
4. KPAU records the repository, release filename or version pattern, installed version and checksum. New sources use **Ask first**. KPAU checks them on your existing schedule or when you select **Check for updates**. Keep KPAU running in the tray for in-app checks. The Windows background service remains specific to Fluent Theme.

The button is available for current KeePass 2 listings that point to one GitHub project. Availability of a suitable release is checked when you select it. KPAU accepts a supported DLL, PLGX or single-plugin ZIP with release checksum metadata. Existing files, ambiguous packages, missing checksums and installers require review outside Discover. Use **Open on KeePass** for the publisher’s instructions. For existing plugins, use **Plugins** to manage updates or **Removed** for a saved recovery copy.

The first load needs an internet connection. KPAU caches directory text in catalogue.json under its local data folder. Search runs locally. On opening Discover, KPAU refreshes data more than a day old. **Refresh** or **F5** requests a fresh copy. If a refresh fails, KPAU can show its last saved catalogue.

## Update from a status pill

Click **Update ready** in the Status column to review an update for that row. The pill also works in the single-plugin view. Keyboard users can tab to it and press Enter or Space. You can cancel the confirmation without installing. For a supported folder update, use **Review ZIP**. **View update** opens the release page for manual installation.

## Windows notification area

The notification icon uses a bright blue tile, a dark padlock and a white download arrow. Windows chooses the icon dimensions. KPAU supplies 13 sizes from 16 to 96 pixels. The desktop shortcut and app window retain their original logo.

**Minimise** and **X** both hide the desktop window and preserve your work. KPAU keeps running, including any update already in progress. Click its tray icon or open the desktop shortcut to return to the same window. If Windows groups the icon with hidden icons, use the arrow by the clock.

The tooltip shows the number of pending updates when available. The menu follows your saved colour mode and leaves at most 10 physical pixels beside the taskbar on the display you clicked, including when you use the hidden icons panel. **View updates** includes the pending count when available. Windows high contrast uses the standard system menu.

Right-click the tray icon to use these shortcuts.

- **Open KPAU** restores the current window.
- **Check for updates** opens Updates and checks eligible plugins without installing them.
- **View updates** shows existing results without starting a check.
- **Open Plugins folder** opens the configured KeePass Plugins folder in File Explorer.
- **Settings** returns to your preferences and keeps any unsaved edits.
- **Quit KPAU** exits the desktop application. Unsaved settings prompt you first. If the tray icon is unavailable, the close button falls back to quitting normally.

The optional KPAUCheck service is separate. Quitting the desktop app leaves the service running. No sign-in launch is added for the desktop app.

## Settings

The sidebar shows how checks currently run. Press F5 to refresh the task status and plugin folder access. Edits stay in the running window until you choose **Save changes** or press Ctrl+S. Choose **Discard** to restore saved values. Hiding the window preserves unsaved preferences. Folder selection and source imports are separate actions and take effect immediately.

## Set up Fluent Theme

1. Keep `KPAU.exe` in a permanent, trusted folder outside the KeePass Plugins folder. Run it as your normal Windows user.
2. Check the installation shown under **Settings**. If necessary, choose the local folder containing `KeePass.exe` and `Plugins`. For Fluent Theme use KeePass 2.62 or newer, with `FluentTheme.dll` already installed directly in `Plugins`.
3. Select **Fluent Theme → Set up updates**. KPAU fixes the source to the stable DLL from [WestMc002/KeePass-Fluent-Theme](https://github.com/WestMc002/KeePass-Fluent-Theme/releases). Choose **Ask first** or **Automatic**, then **Save source**.
4. Under **Settings → Scheduled checks**, choose an interval and select **Save changes**. Check the sidebar. If it says **While KPAU is open**, keep KPAU open for automatic checks. Choosing Quit KPAU stops in-app checks. The default is Off.
5. Use **Check for updates** for a manual check. Read the release notes before installing. Select **Update** and review the file, version and source. Reopen KeePass after installation and check **Tools → Plugins**.

## GitHub rate limits

When **Update ready** appears, select it to install the reviewed version. You can skip **Check for updates**. For 15 minutes the desktop can reuse an exact match from its own successful GitHub check. For Fluent Theme it can also use an identical result from the protected background checker for up to an hour, even after reopening KPAU. KPAU still downloads the specific release, checks its SHA-256 and requires approval for unsigned plugins. A saved entry in the desktop settings alone cannot authorise this shortcut.

When GitHub reports a rate limit, KPAU shows a retry time in UTC and pauses further API requests in that process until then. If an update needs a fresh check, wait until that time and check again. Activity records failed checks. Other download hosts and direct release files remain available.

## Closing KeePass during an update

- **Update** and **Update all** check whether KeePass is running. If it is closed, select **Install**. Otherwise, **Close KeePass and install** sends [KeePass’s normal exit request](https://keepass.info/help/base/cmdline.html) to all KeePass instances. Complete any save prompts in KeePass. No process is forcibly terminated.
- KPAU starts installation only after KeePass exits. Choose **Cancel update** to stop waiting. This stops the installation and cannot undo an exit request already sent. If you cancel a save prompt in KeePass, cancel the wait in KPAU too. After two minutes, KPAU stops waiting and asks you to start a new wait. Updates already installed in a batch remain installed.
- KPAU can send the exit request only to a verified KeePass 2 executable in a supported Program Files installation. For other installations, choose **Wait and install** and exit KeePass manually, including its tray icon. The background service never closes KeePass.
- **Open Plugins folder** on the Plugins page opens the configured Plugins directory in File Explorer. In a narrow window, use the folder icon in the header. This leaves your selected folder and its permissions unchanged.

**Automatic** installation is separate from background checking. It needs a recognised legacy Windows schedule, a writable folder, the global installation switch, an Automatic rule, verified signatures on both DLLs and KeePass fully closed. Unsigned plugins and PLGX packages need approval. It only applies to newer stable, numeric GitHub releases. Manual and in-app checks only look for available updates.

**Protected installations** require you to select Update and approve the Windows prompt and KPAU confirmation. The helper supports standard KeePass installation folders directly under Program Files or Program Files (x86). Protected custom folders require manual installation. Keep the existing folder permissions intact.

**Ask first** checks for updates and leaves installation to you. **Disabled** skips the plugin. **Stop tracking** forgets the source and rollback record and keeps the files. Review the list before selecting **Update all**, which includes matching Ask first entries and asks for confirmation.

## Update KPAU itself

**Settings → Check for KPAU updates on launch** is independent of plugin checks. It starts turned off. Turn it on, select the source and choose **Save changes**. KPAU checks on the next full launch. Opening the window from the tray resumes the current process.

- **GitHub Releases** is the default for new installations and settings files with no previous source. KPAU checks the latest public release at [cantwalkwontrun/KPAU](https://github.com/cantwalkwontrun/KPAU/releases/latest). No URL entry is needed.
- **Local folder** uses the Updates folder beside KPAU.exe. Put the matching KPAU.json and KPAU.exe there for an offline update.
- **Custom HTTPS** uses a public folder URL ending in a slash. Never include credentials. The folder must provide the same signed manifest and matching executable.

Upgrading keeps a previously saved local or custom source. To switch an existing installation to GitHub, select **GitHub Releases** and save. Version 0.7.4 calls this option **HTTPS folder** and requires the address `https://github.com/cantwalkwontrun/KPAU/releases/latest/download/`.

Select **Check now** under **Application updates** to check the saved source once, even when launch checks are off. Save or discard any settings edits first.

KPAU verifies the Ed25519 signature and offers only newer versions. **What’s new** shows both versions and signed release notes when supplied. **Later** or **Escape** closes the prompt without downloading the executable. Use **Check now** to see the offer again, or wait for the next enabled launch check.

**Install update** rechecks the exact release you reviewed, verifies its SHA-256 and Windows file version, replaces KPAU in a writable folder and restarts it. KeePass and your plugins are left alone. If the release changes during review, check again. Failures appear in Activity. The previous copy is kept as `KPAU.previous.exe`. To recover after a failed launch, quit KPAU from the tray, preserve both files and rename the previous copy back to `KPAU.exe`. Leave application updates off while investigating.

## Add another installed plugin

- Install the plugin in KeePass first, then use **Rescan folder** in KPAU or press F5. Select **Track plugin**, choose the installed file and select **Continue**. For a single plugin, select **Set up updates** directly. Suggestions are based on filenames. Confirm each publisher independently. DLLs in the list may include support libraries. Only select actual KeePass plugins.
- Paste the public GitHub repository URL. **Find files** lists supported assets with SHA-256 checksums. Select a matching DLL, PLGX or single-plugin ZIP. KPAU proposes a pattern for versioned filenames. For example, `Example-{version}.plgx` matches `Example-1.2.3.plgx` for tag `v1.2.3`.
- KPAU reads a numeric assembly version from supported PLGX packages without running their code. If the installed version is blank, enter the installed version from KeePass **Tools → Plugins**. For non-numeric versions and preview releases use **Ask first** and check the version manually. A different non-numeric tag may be older.
- For another host, choose **HTTPS download with a pinned checksum**. Supply a public direct link, release version and expected SHA-256 from a trusted source. This covers one release. Update the pin manually for the next one. Never put tokens or private links in a URL.
- For single-file updates, files must be in the top-level Plugins folder, with supported ASCII names. KPAU skips links, junctions, files over 32 MiB and installations more than one folder deep. For ZIP packages, the extracted plugin must have the installed filename. Follow the publisher’s instructions for multi-file packages outside the supported folder layout.
- Export and import sources through **Settings**. Imports only add matching files and start disabled. Changing the KeePass folder clears the tracking list. Export before switching.

## Approval windows and notifications

KPAU follows the saved **Settings → Colour mode** for approval windows, errors and in-app notices. Choose **System default** to follow the Windows light or dark theme. If settings cannot be read, the startup error uses the system theme. Windows controls the UAC prompt, file and folder pickers, and desktop notification banners.

After Windows requests elevation, check the details in **Administrator approval**. You can select and copy the paths, source and SHA-256 checksum. Choose the named action only if you requested the change. **Cancel** has initial focus. Escape or the close button cancels without making the requested change.

## Protection and recovery

KPAU reads plugin metadata as data. It does not load plugin code or open password databases. The interface is embedded in the EXE. GitHub checks send public repository requests. No GitHub login is used. If a check fails, review **Activity** and retry later. GitHub rate limits can affect large lists.

A SHA-256 digest detects a download differing from its release metadata. A compromised publisher could change both. KPAU checks DLL signatures through Windows using local trust information. It blocks failed validation and attempts to replace a verified DLL with an unsigned one. It does not pin the publisher certificate or guarantee compatibility. Fluent Theme 1.53 and 1.66 were unsigned in testing. Use automatic updates only for sources you trust.

Each replacement saves one adjacent backup named like `FluentTheme.dll.kau-backup`. In the selected plugin's details, use the curved history arrow to restore it while KeePass is closed. A restore switches the plugin to Ask first. If KPAU loses its state, close KeePass and preserve both files before manually restoring the known-good copy. Keep independent backups.

## Background checks for Fluent Theme

The public desktop ZIP does not install a service. On PCs with a separately provisioned checker, the optional **KPAUCheck** service starts with Windows under a restricted LocalService account. It contacts the stable release endpoint for WestMc002/KeePass-Fluent-Theme. The service reads the interval and publishes a heartbeat and release information. It cannot install a plugin. It has no need to open KeePass, a password database or your desktop settings.

1. Open **Settings → Plugin updates**. Choose an interval and turn **Check Fluent Theme in the background** on. Select **Save changes**. The service reads settings within 30 seconds. To pause just the service, turn the background switch off. This keeps checks inside the open application available.
2. When the sidebar says **Background service**, KPAU can be closed. Only Fluent Theme is covered by the service. Other plugins keep their ordinary scheduling rules.
3. Open KPAU to review new results, or press F5 if already open. The idle desktop app also reads changes once a minute. Notifications appear when the desktop application receives new results.
4. A pending update needs your approval. Choose **Update** after reviewing the release and confirm the close request if prompted. KPAU can reuse a recent exact match from the protected service or an in-memory check. A mismatch with the expected digest, changed local file or failed signature validation blocks the update. Windows asks for approval when writing to Program Files.

If a network check fails, use **Check for updates** or wait until the next interval. If the service is unavailable, check **KPAU - Fluent Theme update checks** in Windows Services and press F5 in KPAU. A stopped service can take up to 100 seconds to be reported after an unexpected exit.

## Service administration

The service source is in `src/checker.rs`. The checker uses the Preferences and Results subkeys under `HKLM\SOFTWARE\KPAU`. Only the interval is intended to be user-configurable. KPAU desktop updates leave the separate service unchanged. The public release has no service installer.

To stop service checks on an existing installation, switch off background checks and save. An administrator can stop KPAUCheck and set its startup type to Disabled in Windows Services. Removing KPAU.exe alone leaves the service installed. Consult the administrator who provisioned it before removing it.

## Other schedules and removal

- **While KPAU is open** means the Windows task is missing. With a saved interval and at least one enabled rule, KPAU checks shortly after opening if a check is due. A manual check also resets the interval. Editing settings or keeping a dialogue open can defer a check. An unchanged result does not repeat a Windows notification on every in-app check.
- **Windows schedule** means KPAU recognised an existing task for the current executable and interval. It can check while you are signed in, including when KPAU is closed. KPAU does not create a new task when one is missing.
- **Paused** means a task is disabled, inactive, mismatched or cannot be verified. Automatic checks stop. You can still use **Check for updates**.
- Select **Off** and save to stop checks. KPAU will try to remove a matching active Windows task. If removal fails, the saved Off setting still blocks checks. Choose **Quit KPAU** before removing the application.

KPAU keeps local settings, hashes, cached release notes, activity and WebView2 data under `%LOCALAPPDATA%\KeeAutoUpdate`. It registers its notification name under the current user's AppUserModelId settings when sending a notification.

## Build and validation

Use the stable Rust MSVC toolchain on x64 Windows with Visual Studio C++ Build Tools and a Windows SDK. The UI is embedded at compile time and needs no npm build.

```powershell
cargo build --release --locked
cargo test --release --locked
cargo clippy --release --locked --all-targets -- -D warnings
cargo fmt --check
```

The standard suite runs 58 offline tests across both targets. Nine opt-in tests cover the live KeePass directory and real GitHub releases. The live_bundle test requires KPAU_BUNDLE_FIXTURE to point to a complete older FaviconExtractor folder. It copies the files into a temporary installation, downloads the current stable release and tests approval, replacement and backup. The live_inventory test reads a KeePass folder specified by KPAU_INVENTORY_ROOT containing a supported Favicon Extractor build, uses temporary settings and checks its version feed. The live_checked_release_without_api test requires a recent successful KPAUCheck report, older.dll and native/KeePass.exe in a disposable fixture directory. It downloads the reported release, updates a temporary copy and verifies the rollback. The live_discover_and_check test installs GlobalSearch into a temporary directory and checks the newly created rule. The live_recovery_download test uses the same DLL fixtures as live_roundtrip. The live_metadata test checks the service feed without installing a service. Run `cargo test --release live_packages -- --ignored` to check official ZIP and PLGX packaging. The `live_roundtrip` test expects an independent copy of the current release and a disposable KAU_FIXTURES directory containing the original 1.52 DLL as older.dll, the current release DLL as FluentTheme.dll, EarlyUpdateCheck 4.4.2 as EUC.plgx and a dummy executable with file version 2.62 under native\KeePass.exe. The test works in a temporary child directory and simulates KeePass being closed. It checks that scheduling leaves an unsigned DLL untouched before exercising the explicit installation and restore paths. Fixture binaries are excluded.

With Playwright Core available to Node and Edge installed, run `node tools/ui.test.cjs` from this directory for the offline interface tests. Optionally pass a directory for screenshots as the last argument. The harness uses sample data and mocks native commands.

### Preparing future signed releases

The source includes the public verification key and a Node.js release utility. The tool stores private keys encrypted with Windows DPAPI for the signing account. Keep key material and backups outside the repository and release directories. Loss of the key requires a manual update to trust a different public key.

After changing the version and building, put the new binary in a staging folder as `KPAU.exe`. From the project directory, run `node tools/release.cjs sign <path-to-encrypted-key> <staging-folder>` to create `KPAU.json`. To include the text for **What’s new**, append the path to a short UTF-8 text file as the final argument to the signing command. Use plain text with blank lines between paragraphs. The tool signs the notes against the version and executable digest while preserving the original binary signature for older clients. Keep the complete manifest within 4096 bytes. Distribute the executable and manifest together. For an independent fork, replace the public key by moving `src/release.pub` aside and running `node tools/release.cjs init <new-private-key-path>` before compiling. Fork signatures will be rejected by this build.

No live password database is needed for these checks.
