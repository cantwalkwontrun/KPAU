<p align="center">
  <img src="docs/images/kpau.png" width="118" height="118" alt="KPAU logo">
</p>

<h1 align="center">KPAU · KeePass Auto Update</h1>

<p align="center">
  Find, install and update KeePass 2 plugins on Windows.<br>
  Review the exact file before installing and roll back if a plugin stops working.
</p>

<p align="center">
  <strong><a href="https://github.com/cantwalkwontrun/KPAU/releases/latest/download/KPAU-Windows-x64.zip">Download for Windows x64</a></strong>
  &nbsp; · &nbsp; <a href="https://github.com/cantwalkwontrun/KPAU/releases">Release notes</a>
  &nbsp; · &nbsp; <a href="#quick-start">Quick start</a>
  &nbsp; · &nbsp; <a href="#troubleshooting">Troubleshooting</a>
  &nbsp; · &nbsp; <a href="LICENSE">MIT licence</a>
</p>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/plugins-dark.png">
  <img src="docs/images/plugins-light.png" alt="KPAU showing installed and available versions, update modes and the Fluent Theme update ready for review">
</picture>

KPAU is a standalone desktop app for [KeePass 2](https://keepass.info/). It compares the plugins in your installation with their published releases. You can check a single plugin such as [Fluent Theme](https://github.com/WestMc002/KeePass-Fluent-Theme), follow several projects, or browse the KeePass directory from one window.

KPAU reads plugin files and version information without opening your password database or loading plugins into its own process. It is an independent project. KeePass and third-party plugins are distributed separately.

## Quick start

**Requirements** · Windows 10 or 11 x64, KeePass 2, the [Microsoft Edge WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/) and the [Microsoft Visual C++ x64 runtime](https://aka.ms/vs/17/release/vc_redist.x64.exe). Fluent Theme requires KeePass 2.62 or later. You can run the release without Rust, Node.js or a GitHub account.

1. Download **[KPAU-Windows-x64.zip](https://github.com/cantwalkwontrun/KPAU/releases/latest/download/KPAU-Windows-x64.zip)** from the [latest release](https://github.com/cantwalkwontrun/KPAU/releases/latest). The GitHub **Source code** archives are for building from source.
2. Extract the ZIP to a permanent folder you can write to, such as `%LOCALAPPDATA%\Programs\KPAU`. Keep it outside KeePass’s `Plugins` folder. Run `KPAU.exe` as your normal Windows user.
3. Check **Settings → KeePass folder**. If necessary, use **Browse** to select the folder containing both `KeePass.exe` and `Plugins`.
4. For an existing plugin, choose **Set up updates** or **Track plugin**. To add a new one, open **Discover**. Leave the update mode on **Ask first** while you check the source.
5. Select **Check for updates**. When **Update ready** appears, select it to review the version, source and SHA-256. Choose **Install** when you are ready.

> [!IMPORTANT]
> The Windows executable has no Authenticode signature. The desktop updater verifies a separate Ed25519 signature on `KPAU.json`. For your first download, check the release source and compare the ZIP hash with `SHA256SUMS.txt` before running it. If Windows reports a threat, stop and investigate.

<details>
<summary>Verify the download in PowerShell</summary>

Download `SHA256SUMS.txt` from the same release into the folder containing the ZIP. Open PowerShell in that folder and run the following.

```powershell
$file = 'KPAU-Windows-x64.zip'
$entry = Get-Content -LiteralPath .\SHA256SUMS.txt |
    Where-Object { $_ -match '^[a-fA-F0-9]{64}  KPAU-Windows-x64\.zip$' }
if (@($entry).Count -ne 1) { throw 'Missing or ambiguous checksum' }
if ((Get-FileHash -LiteralPath $file -Algorithm SHA256).Hash -ne $entry.Substring(0,64)) {
    throw 'Checksum mismatch. Do not run this download.'
}
'ZIP checksum matches'
```

This checks the file against the published checksum. A compromised release account could change both files.

</details>

## Find and install plugins

**Discover** shows entries from the [KeePass plugin directory](https://keepass.info/plugins.html). Search names and descriptions with **Ctrl+F**, or narrow the results by function and KeePass version. Combine **Direct install only** with **Hide installed** to find plugins you can add.

![Discover with direct installation and hide installed filters enabled](docs/images/discover.png)

1. Choose **Install** on a listing. KPAU checks the current directory entry and looks for a compatible stable GitHub release with a SHA-256 digest.
2. Review the repository, version, filename, signature status and checksum. **Install and track** approves that exact package. A review expires after ten minutes.
3. Close KeePass when prompted. Reopen KeePass after installation and check **Tools → Plugins**. KPAU saves the update source in **Ask first** mode.

**Direct install only** identifies listings with an installation route. Some projects publish several ambiguous files or require an installer. If KPAU cannot identify a suitable package, use **Open on KeePass** and follow the author’s instructions.

Search works locally after the first successful directory download. KPAU can display the cached directory if a refresh fails. Installed badges use filenames and tracked repositories, so renamed plugins may be missed. Plugins and Discover recognise plugins one subfolder deep. For a supported Favicon Extractor installation, choose **Check for updates → Review ZIP** to verify the stable GitHub release and review the files before replacing the entire folder. KPAU keeps the previous version in **KPAU Backups**. Other subfolder packages remain manual. KPAU can read installed versions from PLGX packages with a numeric assembly version in AssemblyInfo.cs.

## Track an existing plugin

| Source | How to set it up |
| --- | --- |
| Fluent Theme | Select `FluentTheme.dll` and choose **Set up updates**. KPAU uses the [official stable DLL](https://github.com/WestMc002/KeePass-Fluent-Theme/releases). |
| GitHub Releases | Enter the public repository URL, choose **Find files** and select the correct DLL, PLGX or single-plugin ZIP. Review the proposed filename pattern and choose **Save source**. |
| Pinned HTTPS file | Enter a public download URL, version and trusted SHA-256. Update the pin yourself for each release. Keep credentials and private links out of URLs. |

For a versioned filename, `Example-{version}.plgx` matches `Example-1.2.3.plgx` for tag `v1.2.3`. Use `{tag}` when the filename includes the leading `v`. If KPAU cannot read the installed version, check **Tools → Plugins** in KeePass.

KPAU manages individual DLL and PLGX files directly under `Plugins`. Files must use supported names and fit the 32 MiB limit. An update ZIP must include the expected filename. See [folder updates](docs/guide.md#plugins-in-subfolders) for the supported Favicon Extractor package. Follow the publisher’s instructions for other multi-file plugins and installers.

## Check for updates

Under **Settings → Scheduled checks**, choose **Off**, **Hourly**, **Every 6 hours**, **Every 12 hours** or **Daily**. Select **Save changes**. The sidebar shows which checks are available on your PC.

| Mode | What happens |
| --- | --- |
| **Ask first** | KPAU checks the source. You review each update before installation. |
| **Automatic** | The plugin can qualify for unattended installation under the conditions below. |
| **Off** | KPAU skips checks for that plugin. The file stays installed. |

On a new installation, leave KPAU running for scheduled checks. **Minimise** and **X** hide it in the notification area when the tray icon is available. Click to return, or right-click to check for plugin updates, view results, open the Plugins folder, go to Settings or quit KPAU. The menu follows your colour mode and shows the pending update count when available. Enable **Windows notifications** for results and errors.

**Manual and in-app checks only report available updates.** Unattended installation requires a matching existing Windows scheduled task, the global **Install plugin updates automatically** switch, an Automatic rule, a writable folder, KeePass fully closed, a newer stable numeric GitHub release and valid signatures on both DLLs. KPAU does not create a scheduled task on first run.

The optional `KPAUCheck` service checks Fluent Theme metadata while the app is closed. It cannot install plugins. The desktop ZIP does not install or configure a Windows service. The service source is included for developers. Existing installations can control it under **Settings**. See [scheduling and service behaviour](docs/guide.md#background-checks-for-fluent-theme).

## Review, remove and recover

- **Update** or **Update all** lets you inspect the selected files and request a normal KeePass exit. Respond to any save prompts. KPAU waits up to two minutes and never force-closes KeePass.
- **Roll back** using the restore arrow in a plugin’s details. KPAU keeps one previous file beside the plugin with the suffix `.kau-backup`. Restoring switches tracking to **Ask first**.
- **Stop tracking** forgets the rule and leaves the file in place. **Remove plugin** moves it to `KPAU Removed Plugins` beside the Plugins folder.
- **Removed → Restore** uses the saved copy. **Download again** checks the previous source for a compatible release, which may be newer. Recovery leaves tracking off. Set up the source again if you want updates.

Right-click a row, press **Shift+F10** or use **…** to open the plugin menu. You can also open the project website, view release notes or browse the Plugins folder. Keep independent backups of your database and plugin configuration.

### Protected installations

Windows may request elevation for a change under Program Files. KPAU then presents the exact operation for approval. Check the destination and source before continuing. The paths and checksum are selectable. **Cancel** starts with keyboard focus and **Esc** cancels the request.

<p align="center"><img src="docs/images/approval.png" width="540" alt="Example administrator approval for Fluent Theme with the destination, source, SHA-256 and Cancel button"></p>

Unsigned updates, including the Fluent Theme builds tested here, still require your approval. KPAU checks the downloaded bytes against the expected digest, validates the package and blocks replacing a verified DLL with an unsigned one. A checksum cannot establish publisher identity or compatibility. Only install plugins you trust to run inside KeePass.

## Update KPAU itself

App updates are optional and independent of plugin updates. From 0.7.5, new installations default to **GitHub Releases**. Enable **Settings → Check for KPAU updates on launch** and select **Save changes**. You can also choose **Check now** under **Application updates** at any time. Existing local and custom sources are preserved. To switch, select **GitHub Releases** under **Update source**.

Choose **Custom HTTPS** if you host your own folder of signed releases. In 0.7.4, choose **HTTPS folder** and enter the following URL to use the official GitHub feed.

```text
https://github.com/cantwalkwontrun/KPAU/releases/latest/download/
```

For offline use, choose **Local folder** and place the matching `KPAU.json` and `KPAU.exe` in an `Updates` folder beside the running executable. Keep the main executable named `KPAU.exe`.

KPAU checks the manifest signature, version, executable hash and Windows file version before replacing a writable copy. When a newer release is available, **What’s new** shows the versions and any signed release notes. **Later** leaves your installation unchanged. **Install update** downloads the reviewed build and restarts KPAU. KeePass stays open. The previous build is saved as `KPAU.previous.exe`. If the new version fails to start, preserve both files and restore the previous copy while the app is closed.

## Troubleshooting

| Symptom | What to do |
| --- | --- |
| GitHub reports a rate limit | If **Update ready** is available, select it directly. Otherwise wait until the time shown in **Activity** before checking again. |
| A plugin is missing | Check the selected KeePass folder, file type and location. Use **Rescan folder** or **F5**. |
| KeePass still appears to be running | Check its notification icon and answer any save prompts. Exit KeePass completely before retrying. |
| A source, file or checksum changed | Stop and review the release and local file again. Do not replace a saved checksum just to dismiss the warning. |
| A plugin needs approval despite Automatic mode | Check the signature, schedule and folder permissions. Leave the permissions on Program Files intact. |
| KPAU appears to have closed | Check the notification area or relaunch `KPAU.exe` to restore the existing window. |

## Privacy and removal

KPAU keeps settings, source URLs, file hashes, cached metadata, activity and WebView2 data under `%LOCALAPPDATA%\KeeAutoUpdate`. Network requests go to the plugin directory, release hosts and any update sources you configure. The desktop app does not need your KeePass master password. Keep databases, logs, personal paths, account details and private URLs out of public issue reports.

Use **Settings → Plugin sources → Export** before changing KeePass folders. Imported rules start disabled. To uninstall the desktop app, turn off scheduled checks, save, choose **Quit KPAU** and remove its application folder. Keep the data folder if you want your settings and recovery records. Installed plugins and any independently installed checker service remain in place.

## Build and contribute

Use 64-bit Windows with a stable Rust MSVC toolchain, Visual Studio C++ Build Tools and the Windows SDK. The Rust build embeds the interface. No npm build is required. The desktop build and the headless Edge tests both load the files in `ui/scripts.txt` in order. They share a single classic script scope. Keep `events.js` last so the initial request runs after all handlers and state are ready.

The Rust manager owns persisted state and command dispatch. Its submodules handle settings, tracking, plugin actions and application updates. In the interface, `bridge.js` owns requests and scheduling, `app.js` renders the page shell and the feature files render their own views.

```powershell
git clone https://github.com/cantwalkwontrun/KPAU.git
Set-Location KPAU
cargo build --locked --release --bin kpau
cargo test --locked --release
cargo fmt --check
cargo clippy --locked --release --all-targets -- -D warnings
```

The desktop binary is in `target\release\kpau.exe`. See the [detailed guide](docs/guide.md) for advanced configuration, testing and release signing. [Report an issue](https://github.com/cantwalkwontrun/KPAU/issues) with your KPAU and KeePass versions, steps to reproduce and a redacted error message. For a change, include a test or a short description of how you verified it.

## Licence and credits

KPAU is available under the [MIT licence](LICENSE). See [third-party notices](THIRD-PARTY-NOTICES.txt) for dependency terms. Thanks to the [KeePass project](https://keepass.info/), the plugin authors and [WestMc002](https://github.com/WestMc002/KeePass-Fluent-Theme) for Fluent Theme. The screenshots use sample plugin data.
