use crate::{source::*, windows::*};
use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    env, fs,
    path::{Path, PathBuf},
};

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Rule {
    pub file: String,
    pub feed: Feed,
    pub mode: String,
    pub installed: String,
    pub local: String,
    pub latest: Option<Release>,
    pub checked: String,
    pub error: String,
    pub previous: String,
    pub backup_hash: String,
}
impl Rule {
    pub(crate) fn validate(&self) -> Result<()> {
        ensure!(
            filename(&self.file) && matches!(self.mode.as_str(), "ask" | "auto" | "off"),
            "Invalid update rule"
        );
        ensure!(
            self.mode != "auto"
                || (!self.feed.repo.is_empty()
                    && !self.feed.beta
                    && version(&self.installed).is_ok()),
            "Automatic requires a stable GitHub source and known current version"
        );
        if !self.feed.repo.is_empty() {
            ensure!(self.feed.url.is_empty(), "Select just one update source");
            ensure!(
                repo(&self.feed.repo)? == self.feed.repo && !self.feed.asset.is_empty(),
                "Choose a release asset"
            );
        }
        if self.file.eq_ignore_ascii_case(DLL) {
            ensure!(
                self.feed.repo == FLUENT && self.feed.asset == DLL && !self.feed.beta,
                "Fluent Theme uses its official stable DLL only"
            );
        }
        Ok(())
    }
    pub(crate) fn pending(&self) -> bool {
        self.latest
            .as_ref()
            .is_some_and(|r| match (version(&self.installed), version(&r.tag)) {
                (Ok(a), Ok(b)) => b > a,
                _ => self.mode == "ask" && r.tag != self.installed,
            })
    }
    fn has_recent_check(&self, release: &Release) -> bool {
        recently_checked(&self.feed, release)
            || (self.file.eq_ignore_ascii_case(DLL)
                && crate::background::Report::load()
                    .is_some_and(|report| report.confirms(release, epoch())))
    }
    fn refresh(&mut self, root: &Path) -> Result<()> {
        self.validate()?;
        let p = target(root, &self.file)?;
        if self.file.eq_ignore_ascii_case(DLL) {
            ensure!(
                version(&file_version(&root.join("KeePass.exe")))? >= [2, 62, 0, 0],
                "Fluent Theme needs KeePass 2.62 or newer"
            )
        }
        let data = read(&p)?;
        ensure!(
            hash(&data) == self.local,
            "File changed outside KPAU. Review its source and save again."
        );
        let release = resolve(&self.feed)?;
        if !self.feed.repo.is_empty() && !release.asset.to_ascii_lowercase().ends_with(".zip") {
            ensure!(
                release
                    .asset
                    .rsplit('.')
                    .next()
                    .unwrap_or_default()
                    .eq_ignore_ascii_case(self.file.rsplit('.').next().unwrap_or_default()),
                "Select a release file matching the installed plugin type"
            );
        }
        if self.mode == "auto" {
            ensure!(
                !release.beta && version(&release.tag).is_ok(),
                "Non-numeric or preview release. Review it manually."
            )
        }
        remember_check(&self.feed, &release);
        self.latest = Some(release);
        self.checked = now();
        self.error.clear();
        Ok(())
    }
    fn install(
        &mut self,
        root: &Path,
        back: bool,
        interactive: bool,
        theme: &str,
    ) -> Result<String> {
        self.validate()?;
        ensure!(
            !running()?,
            "KeePass is still running. Close it or retry the update."
        );
        let dest = target(root, &self.file)?;
        ensure!(
            hash(&read(&dest)?) == self.local,
            "File changed outside KPAU. Review it first."
        );
        let (data, next, origin) = if back {
            let d = read(&backup(&dest))?;
            ensure!(hash(&d) == self.backup_hash, "Backup checksum mismatch");
            (d, self.previous.clone(), "KPAU-local-backup".into())
        } else {
            ensure!(
                self.mode != "off" && self.pending(),
                "No newer approved version"
            );
            let rel = self.latest.as_ref().context("Missing release details")?;
            if !interactive {
                ensure!(
                    self.file.to_ascii_lowercase().ends_with(".dll")
                        && signature(&dest) == "Verified",
                    "Unsigned plugins require interactive approval"
                );
                ensure!(
                    self.mode == "auto"
                        && !rel.beta
                        && version(&rel.tag)? > version(&self.installed)?,
                    "Automatic update blocked"
                )
            }
            let src = if self.feed.repo.is_empty() {
                url::Url::parse(&self.feed.url)?
                    .host_str()
                    .unwrap_or("")
                    .to_owned()
            } else {
                self.feed.repo.clone()
            };
            // Unattended updates always use the release checked by this scheduled run.
            let bytes = if interactive && !self.has_recent_check(rel) {
                download(&self.feed, &self.file, rel)?
            } else {
                download_resolved(&self.feed, &self.file, rel)?
            };
            (bytes, rel.tag.clone(), src)
        };
        payload(&data, &self.file)?;
        let mut swap = Swap {
            root: root.into(),
            file: self.file.clone(),
            before: PriorFile::Installed(self.local.clone()),
            after: hash(&data),
            origin,
            version: next.clone(),
            rollback: back,
            stage: PathBuf::new(),
        };
        ensure!(
            swap.after != self.local,
            "These files are already identical"
        );
        swap.execute(&data, interactive, theme)?;
        if back {
            self.mode = "ask".into();
            self.backup_hash.clear();
            self.previous.clear();
        } else {
            self.previous = self.installed.clone();
            self.backup_hash = self.local.clone()
        }
        self.local = swap.after;
        self.installed = next.clone();
        self.error.clear();
        Ok(format!(
            "{} {} to {}",
            if back { "Restored" } else { "Updated" },
            self.file,
            next
        ))
    }
}
fn epoch() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
fn report_time(epoch: u64) -> String {
    use windows_sys::Win32::{
        Foundation::{FILETIME, SYSTEMTIME},
        System::Time::{FileTimeToSystemTime, SystemTimeToTzSpecificLocalTime},
    };
    let ticks = (epoch + 11644473600) * 10000000;
    let ft = FILETIME {
        dwLowDateTime: ticks as u32,
        dwHighDateTime: (ticks >> 32) as u32,
    };
    let mut utc = SYSTEMTIME::default();
    let mut st = SYSTEMTIME::default();
    if unsafe {
        FileTimeToSystemTime(&ft, &mut utc) == 0
            || SystemTimeToTzSpecificLocalTime(std::ptr::null(), &utc, &mut st) == 0
    } {
        return "Unknown time".into();
    }
    format!(
        "{:02}/{:02}/{} {:02}:{:02}",
        st.wDay, st.wMonth, st.wYear, st.wHour, st.wMinute
    )
}
pub(crate) fn now() -> String {
    let mut st = windows_sys::Win32::Foundation::SYSTEMTIME::default();
    unsafe { windows_sys::Win32::System::SystemInformation::GetLocalTime(&mut st) };
    let month = [
        "", "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ][st.wMonth as usize];
    format!(
        "{:02} {} {}, {:02}:{:02}",
        st.wDay, month, st.wYear, st.wHour, st.wMinute
    )
}
const GITHUB_FEED: &str = "https://github.com/cantwalkwontrun/KPAU/releases/latest/download/";
fn default_app_feed() -> String {
    GITHUB_FEED.to_owned()
}

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
pub struct State {
    pub root: PathBuf,
    pub favicon: crate::inventory::FaviconCheck,
    pub favicon_backup: String,
    pub rules: Vec<Rule>,
    pub history: Vec<Value>,
    pub removed: Vec<crate::recovery::Removed>,
    pub checked: String,
    pub theme: String,
    pub hours: u32,
    pub last_check_epoch: u64,
    pub last_report: u64,
    pub last_fluent_check: u64,
    pub notify: bool,
    pub auto_plugins: bool,
    pub auto_app: bool,
    // An explicitly saved empty string selects the offline Updates folder.
    #[serde(default = "default_app_feed")]
    pub app_feed: String,
}
pub fn data_dir() -> Result<PathBuf> {
    let p = PathBuf::from(env::var_os("LOCALAPPDATA").context("Missing local application folder")?)
        .join("KeeAutoUpdate");
    fs::create_dir_all(&p)?;
    Ok(p)
}
pub fn suggestion(file: &str) -> &'static str {
    match file.to_ascii_lowercase().as_str() {
        "fluenttheme.dll" => FLUENT,
        "customicondashboarderplugin.dll" => "incognito1234/KeePass-Custom-Icon-Dashboarder",
        "yetanotherfavicondownloader.plgx" => "navossoc/KeePass-Yet-Another-Favicon-Downloader",
        "earlyupdatecheck.plgx" => "Rookiestyle/EarlyUpdateCheck",

        "haveibeenpwnedplugin.dll" => "kapsiR/HaveIBeenPwnedKeePassPlugin",
        "globalsearch.plgx" => "Rookiestyle/GlobalSearch",
        "coloredpassword.plgx" => "Rookiestyle/ColoredPassword",
        "advancedautotype.plgx" => "Rookiestyle/AdvancedAutoType",
        "keepassotp.plgx" => "Rookiestyle/KeePassOTP",
        "keeanywhere.plgx" => "Kyrodan/KeeAnywhere",
        n if n.starts_with("keeanywhere-")
            && n.ends_with(".plgx")
            && version(
                n.trim_start_matches("keeanywhere-")
                    .trim_end_matches(".plgx"),
            )
            .is_ok() =>
        {
            "Kyrodan/KeeAnywhere"
        }
        _ => "",
    }
}
pub(crate) fn website(file: &str, rule: Option<&Rule>) -> Option<String> {
    // Never pass a download URL, release notes or a webview-supplied address to Windows.
    let project = rule
        .and_then(|r| repo(&r.feed.repo).ok())
        .or_else(|| repo(suggestion(file)).ok());
    project
        .map(|name| format!("https://github.com/{name}"))
        .or_else(|| {
            file.eq_ignore_ascii_case("QrCodeGenerator.plgx")
                .then(|| "https://keepass.info/plugins.html#qrcodegen".to_string())
        })
}
impl State {
    pub(crate) fn load(dir: &Path) -> Result<Self> {
        let path = dir.join("state.json");
        if path.try_exists()? {
            let mut value: Self = serde_json::from_slice(&read(&path)?)
                .context("Cannot read KPAU settings. The existing file has been preserved.")?;
            let mut seen = std::collections::HashSet::new();
            let mut duplicates = std::collections::HashSet::new();
            value.rules.retain(|r| {
                let key = r.file.to_ascii_lowercase();
                if seen.insert(key.clone()) {
                    true
                } else {
                    duplicates.insert(key);
                    false
                }
            });
            for r in &mut value.rules {
                if duplicates.contains(&r.file.to_ascii_lowercase()) {
                    r.mode = "off".into();
                    r.error =
                        "Duplicate sources disabled. Review and save the correct source.".into();
                }
            }
            return Ok(value);
        }
        Ok(Self {
            root: discover().unwrap_or_default(),
            theme: "system".into(),
            app_feed: default_app_feed(),
            notify: true,
            ..Default::default()
        })
    }
    fn save(&self, dir: &Path) -> Result<()> {
        save(&dir.join("state.json"), &serde_json::to_vec_pretty(self)?)
    }
    pub(crate) fn log(&mut self, msg: &str, kind: &str) {
        self.history
            .insert(0, json!({"time":now(),"text":msg,"kind":kind}));
        self.history.truncate(100);
    }
    fn bundles(&self, names: &mut Vec<String>) -> Result<Vec<Value>> {
        if self.root.as_os_str().is_empty() {
            return Ok(vec![]);
        }
        check_root(&self.root)?;
        let mut items = vec![];
        for item in fs::read_dir(self.root.join("Plugins"))?.flatten() {
            if item.file_type().is_ok_and(|t| t.is_dir()) {
                items.extend(crate::inventory::subfolder(
                    &item.path(),
                    &self.favicon,
                    names,
                ));
            }
        }
        Ok(items)
    }
    fn rows(&self, nested: &mut Vec<String>) -> Result<Vec<Value>> {
        if self.root.as_os_str().is_empty() {
            return Ok(vec![]);
        }
        let mut items = self.bundles(nested)?;
        let mut remaining: std::collections::HashMap<_, _> = self
            .rules
            .iter()
            .map(|r| (r.file.to_ascii_lowercase(), r))
            .collect();
        for item in fs::read_dir(self.root.join("Plugins"))? {
            let Ok(item) = item else { continue };
            if !item.file_type().is_ok_and(|t| t.is_file()) {
                continue;
            }
            let file = item.file_name().to_string_lossy().into_owned();
            if !filename(&file) {
                continue;
            }
            let Ok(p) = target(&self.root, &file) else {
                continue;
            };
            let Ok(data) = read(&p) else { continue };
            let r = remaining.remove(&file.to_ascii_lowercase());
            let local = hash(&data);
            let changed = r.is_some_and(|r| r.local != local);
            let dll = file.to_ascii_lowercase().ends_with(".dll");

            let current = if let Some(rule) = r.filter(|_| !changed) {
                rule.installed.clone()
            } else if dll {
                file_version(&p)
            } else {
                crate::inventory::plgx_version(&data).unwrap_or_default()
            };
            let sig = if dll { signature(&p) } else { "PLGX package" };
            items.push(json!({"file":file,"hint":suggestion(&file),"website":website(&file,r),"rule":r,"current":current,"local":local,"changed":changed,"signature":sig,"pending":!changed&&r.is_some_and(|r|r.pending()&&r.mode!="off"&&r.error.is_empty()),"backup":r.is_some_and(|r|!r.backup_hash.is_empty()&&backup(&p).exists())}));
        }
        for r in remaining.into_values() {
            items.push(json!({"file":r.file,"rule":r,"missing":true,"pending":false,"hint":suggestion(&r.file),"website":website(&r.file,Some(r))}));
        }
        items.sort_by_key(|item| {
            (
                !item["file"]
                    .as_str()
                    .is_some_and(|f| f.eq_ignore_ascii_case(DLL)),
                item["rule"].is_null(),
                item["file"]
                    .as_str()
                    .unwrap_or_default()
                    .to_ascii_lowercase(),
            )
        });
        Ok(items)
    }
    fn time_to_check(&self) -> u64 {
        let now = epoch();
        if self.last_check_epoch > now {
            return 0;
        }
        (u64::from(self.hours) * 3600).saturating_sub(now - self.last_check_epoch)
    }
    fn tracks_fluent(&self) -> bool {
        self.rules
            .iter()
            .any(|r| r.file.eq_ignore_ascii_case(DLL) && r.mode != "off" && r.validate().is_ok())
    }
    fn use_service(&self) -> bool {
        self.hours > 0
            && self.tracks_fluent()
            && crate::background::interval() == Some(self.hours)
            && crate::background::healthy()
    }
    pub(crate) fn import_report(&mut self, report: crate::background::Report) -> Result<bool> {
        if report.at <= self.last_report
            || report.at <= self.last_fluent_check
            || report.at > epoch()
            || !self.tracks_fluent()
        {
            return Ok(false);
        }
        let Some(r) = self
            .rules
            .iter_mut()
            .find(|r| r.file.eq_ignore_ascii_case(DLL))
        else {
            return Ok(false);
        };
        let p = target(&self.root, &r.file)?;
        if hash(&read(&p)?) != r.local
            || version(&file_version(&self.root.join("KeePass.exe")))? < [2, 62, 0, 0]
        {
            return Ok(false);
        }
        let changed =
            r.latest.as_ref().map(|v| &v.digest) != report.release.as_ref().map(|v| &v.digest);
        let (message, kind, alert) = if let Some(release) = report.release {
            ensure!(
                crate::background::valid(&release),
                "Unrecognised background release"
            );
            let tag = release.tag.clone();
            r.latest = Some(release);
            r.error.clear();
            if r.pending() {
                (
                    format!("Fluent Theme {tag} is ready for approval."),
                    "check",
                    changed,
                )
            } else {
                ("Fluent Theme is up to date.".into(), "check", false)
            }
        } else {
            let first = r.error.is_empty();
            r.error = "Background check failed. Try Check for updates.".into();
            (r.error.clone(), "error", first)
        };
        self.last_report = report.at;
        r.checked = format!("Background service • {}", report_time(report.at));
        if self.rules.iter().filter(|r| r.mode != "off").count() == 1 {
            self.checked = report_time(report.at);
        }
        self.log(&message, kind);
        if self.notify && alert {
            let _ = notify(&message);
        }
        Ok(true)
    }
    fn preferences(&self) -> Value {
        let interval = crate::background::interval();
        let background = interval.is_some_and(|v| v > 0);
        let service = if interval.is_none() {
            "absent"
        } else if !crate::background::healthy() {
            "stopped"
        } else if !background {
            "paused"
        } else if !self.tracks_fluent() || interval != Some(self.hours) {
            "mismatch"
        } else {
            "running"
        };
        json!({"background":background,"service":service,"last_report":self.last_report,"task":crate::scheduler::status(self.hours),"due_in":self.time_to_check(),"theme":self.theme,"hours":self.hours,"notify":self.notify,"auto_plugins":self.auto_plugins,"auto_app":self.auto_app,"app_feed":self.app_feed,"github_feed":GITHUB_FEED})
    }
    fn view(&self) -> Value {
        let mut nested = vec![];
        let rows = self.rows(&mut nested);
        let removed = self.recovery_list();
        let kp = self.root.join("KeePass.exe");
        let kv = if !self.root.as_os_str().is_empty() && rows.is_ok() {
            file_version(&kp)
        } else {
            String::new()
        };
        let mut v = json!({"nestedFiles":nested,"recoveryError":removed.as_ref().err().map(|e|format!("{e:#}")),"removed":removed.unwrap_or_default(),"writable":plugin_access(&self.root),"rule_count":self.rules.len(),"root":self.root,"issue":rows.as_ref().err().map(|e|format!("{e:#}")),"items":rows.unwrap_or_default(),"checked":self.checked,"history":self.history,"accent":accent(),"kp":kv,"running":running().unwrap_or(true),"build":env!("CARGO_PKG_VERSION")});
        v.as_object_mut()
            .unwrap()
            .append(self.preferences().as_object_mut().unwrap());
        v
    }
    fn check(&mut self, dir: &Path, source: &str) -> Result<String> {
        let mut alerts = 0;
        let mut checked = 0;
        let mut installed = 0;
        let mut available = 0;
        let mut changed = false;
        // Folder updates require their own interactive review and never run on a schedule.
        if source == "check" {
            let bundles = self.bundles(&mut vec![])?;
            let detect = |x: &&Value| x["manual"].is_object();
            let count = bundles.iter().filter(detect).count();
            if count != 0 {
                checked += count;
                match self.favicon.refresh() {
                    Ok(()) => {
                        available += bundles
                            .iter()
                            .filter(detect)
                            .filter(|x| {
                                self.favicon
                                    .newer(x["current"].as_str().unwrap_or_default())
                            })
                            .count()
                    }
                    Err(e) => {
                        alerts += 1;
                        self.log(&format!("Favicon Extractor • {e:#}"), "error");
                    }
                }
            }
        }
        let service = source == "foreground" && self.use_service();
        for i in 0..self.rules.len() {
            if self.rules[i].mode == "off"
                || (service && self.rules[i].file.eq_ignore_ascii_case(DLL))
            {
                continue;
            }
            let r = &mut self.rules[i];
            let file = r.file.clone();
            let previous = (r.error.clone(), r.latest.as_ref().map(|v| v.digest.clone()));
            checked += 1;
            let result = r.refresh(&self.root).and_then(|_| {
                if r.pending() {
                    if source == "scheduled"
                        && self.auto_plugins
                        && r.mode == "auto"
                        && !running()?
                        && r.file.to_ascii_lowercase().ends_with(".dll")
                        && signature(&target(&self.root, &r.file)?) == "Verified"
                        && can_write(&self.root)
                    {
                        return r.install(&self.root, false, false, &self.theme).map(Some);
                    }
                    available += 1;
                }
                Ok(None)
            });
            match result {
                Err(e) => {
                    alerts += 1;
                    let msg = format!("{e:#}");
                    // A quota failure during a refresh must not disable an already
                    // checked manual update. Never treat a failed check as an auto-install.
                    if !(e.is::<ApiLimit>()
                        && r.pending()
                        && r.latest
                            .as_ref()
                            .is_some_and(|release| r.has_recent_check(release)))
                    {
                        r.error = msg.clone();
                    }
                    self.log(&format!("{file} • {msg}"), "error");
                }
                Ok(Some(msg)) => {
                    installed += 1;
                    self.log(&msg, "success");
                    self.save(dir)?;
                }
                _ => {}
            }
            let current = &self.rules[i];
            changed |= previous.0 != current.error
                || previous.1.as_ref() != current.latest.as_ref().map(|v| &v.digest);
        }
        self.checked = now();
        self.last_check_epoch = epoch();
        if !service && self.tracks_fluent() {
            self.last_fluent_check = self.last_check_epoch;
        }
        let msg = format!(
            "Checked {checked}  •  {available} available  •  {installed} updated  •  {alerts} errors"
        );
        self.log(&msg, if alerts > 0 { "error" } else { "check" });
        if source != "check"
            && (source != "foreground" || changed)
            && self.notify
            && (alerts + available + installed) > 0
            && notify(&msg).is_err()
        {
            self.log("Windows notification unavailable", "error");
        }
        Ok(msg)
    }
    fn command(&mut self, dir: &Path, q: &Value) -> Result<Value> {
        let op = q["op"].as_str().context("Missing operation")?;
        let file = q["file"].as_str().unwrap_or_default();
        let mut msg = String::new();
        match op {
            "init" | "refresh" => return Ok(json!({})),
            "appCheck" => {
                let manual = q["manual"] == true;
                if !self.auto_app && !manual {
                    return Ok(json!({}));
                }
                match crate::self_update::check(&self.app_feed) {
                    Ok(Some(offer)) => return Ok(json!({"appUpdate":offer})),
                    Ok(None) if manual => {
                        return Ok(json!({"message":"No newer KPAU release found."}));
                    }
                    Ok(None) => return Ok(json!({})),
                    Err(e) => {
                        msg = format!("KPAU update check failed • {e:#}");
                        self.log(&msg, "error");
                    }
                }
            }
            "appInstall" => {
                let review = q["review"]
                    .as_str()
                    .context("Review the KPAU update first.")?;
                match crate::self_update::install(&self.app_feed, review) {
                    Ok((version, digest)) => {
                        self.log(&format!("Installed KPAU {version}"), "success");
                        // The verified binary is already on disk. A history write
                        // failure must not make the UI offer to install it again.
                        let _ = self.save(dir);
                        return Ok(json!({"restart":digest}));
                    }
                    Err(e) => {
                        let message = format!("KPAU update failed • {e:#}");
                        self.log(&message, "error");
                        self.save(dir)?;
                        return Ok(json!({"error":message,"history":self.history}));
                    }
                }
            }
            "probe" => {
                let owner = repo(q["repo"].as_str().unwrap_or(""))?;
                return Ok(json!({"assets":releases(&owner,q["beta"]==true)?,"owner":owner}));
            }
            "choose" => {
                let Some(mut d) = rfd::FileDialog::new()
                    .set_title("Choose the folder containing KeePass.exe")
                    .pick_folder()
                else {
                    return Ok(json!({}));
                };
                if d.file_name()
                    .is_some_and(|n| n.eq_ignore_ascii_case("Plugins"))
                {
                    d.pop();
                }
                check_root(&d)?;
                if d != self.root {
                    ensure!(
                        self.rules.is_empty() || q["confirmed"] == self.rules.len(),
                        "Confirm changing installation before clearing sources."
                    );
                    self.rules.clear();
                    self.favicon = Default::default();
                    self.favicon_backup.clear();
                    self.checked.clear();
                    self.last_check_epoch = 0;
                    self.last_report = 0;
                    self.last_fluent_check = 0;
                    self.root = d;
                    self.log("Selected a KeePass installation", "check");
                }
            }
            "rule" => {
                let path = target(&self.root, file)?;
                let local = hash(&read(&path)?);
                ensure!(q["local"] == local, "Plugin changed. Refresh the list.");
                let mut r = Rule {
                    file: file.into(),
                    local,
                    feed: serde_json::from_value(q["feed"].clone())?,
                    installed: q["current"].as_str().unwrap_or("").trim().into(),
                    mode: q["mode"].as_str().unwrap_or("ask").into(),
                    ..Default::default()
                };
                ensure!(r.installed.len() < 100, "Version too long");
                let found = file_version(&path);
                if file.to_ascii_lowercase().ends_with(".dll") && !found.is_empty() {
                    r.installed = found;
                }
                let reducing = self
                    .rules
                    .iter()
                    .find(|a| a.file.eq_ignore_ascii_case(file))
                    .filter(|old| {
                        old.mode == "auto"
                            && r.mode == "ask"
                            && old.local == r.local
                            && old.feed == r.feed
                            && old.installed == r.installed
                    });
                if let Some(old) = reducing {
                    r = old.clone();
                    r.mode = "ask".into();
                } else if r.mode != "off" {
                    r.refresh(&self.root)?;
                } else {
                    r.validate()?;
                }
                if let Some(old) = self
                    .rules
                    .iter_mut()
                    .find(|a| a.file.eq_ignore_ascii_case(file))
                {
                    if r.local == old.local {
                        r.previous = old.previous.clone();
                        r.backup_hash = old.backup_hash.clone()
                    }
                    *old = r;
                } else {
                    self.rules.push(r)
                }
                if file.eq_ignore_ascii_case(DLL) {
                    self.last_fluent_check = epoch();
                }
                msg = format!("Saved update preferences for {file}");
                self.log(&msg, "success");
            }
            "prepareBundle" | "installBundle" | "exitForBundle" => {
                return crate::bundle::command(self, dir, q);
            }
            "prepareInstall" | "installPlugin" | "exitForInstall" => {
                return crate::install::command(self, dir, q);
            }
            "prepareRecovery" => return self.recover(q, false),
            "recoverPlugin" => {
                let result = self.recover(q, true)?;
                self.rules.retain(|x| !x.file.eq_ignore_ascii_case(file));
                msg = result["message"].as_str().unwrap_or_default().to_owned();
                self.log(&msg, "success");
            }
            "removePlugin" => {
                ensure!(
                    q["confirmed"] == true && q["root"] == json!(self.root),
                    "Confirm removal for the current installation first."
                );
                let before = q["local"].as_str().context("Missing plugin hash")?;
                let path = target(&self.root, file)?;
                let rule = self
                    .rules
                    .iter()
                    .find(|r| r.file.eq_ignore_ascii_case(file) && r.local == before);
                let record = crate::recovery::Removed {
                    root: self.root.clone(),
                    file: file.into(),
                    stamp: epoch(),
                    digest: before.into(),
                    verified: file.to_ascii_lowercase().ends_with(".dll")
                        && signature(&path) == "Verified",
                    version: rule
                        .map(|r| r.installed.clone())
                        .unwrap_or_else(|| file_version(&path)),
                    feed: rule.map(|r| r.feed.clone()),
                };
                let saved = remove_plugin(&self.root, file, before, record.stamp, &self.theme)?;
                self.removed.push(record);
                self.rules.retain(|r| !r.file.eq_ignore_ascii_case(file));
                msg = format!("Removed {file}. You can restore it from Removed.");
                self.log(
                    &format!("Removed {file}. Recovery file • {}", saved.display()),
                    "success",
                );
                if !cfg!(test)
                    && file.eq_ignore_ascii_case(DLL)
                    && crate::background::interval().is_some_and(|h| h > 0)
                    && let Err(e) = crate::background::configure(0)
                {
                    msg = format!("Removed {file}. Could not pause background checks • {e}");
                    self.log(&msg, "error");
                }
                self.save(dir).with_context(|| {
                    format!(
                        "Plugin moved to {}. Could not save tracking changes. Rescan the folder.",
                        saved.display()
                    )
                })?;
                return Ok(json!({"message":msg}));
            }
            "remove" => {
                self.rules.retain(|a| !a.file.eq_ignore_ascii_case(file));
                msg = format!("Stopped tracking {file}. Files kept.");
                self.log(&msg, "check");
            }
            "check" | "scheduled" => msg = self.check(dir, op)?,
            "foreground" => {
                // The local timer has no install capability, even for automatic rules.
                if self.hours == 0
                    || (self.use_service()
                        && !self
                            .rules
                            .iter()
                            .any(|r| r.mode != "off" && !r.file.eq_ignore_ascii_case(DLL)))
                    || self.time_to_check() > 0
                    || !self.rules.iter().any(|r| r.mode != "off")
                {
                    return Ok(json!({}));
                }
                msg = self.check(dir, op)?;
            }
            "prepareUpdate" | "closeKeePass" | "update" | "restore" => {
                let r = self
                    .rules
                    .iter_mut()
                    .find(|a| a.file.eq_ignore_ascii_case(file))
                    .context("Unknown plugin")?;
                ensure!(
                    q["local"] == r.local,
                    "The installed version changed. Refresh KPAU."
                );
                if op != "restore" {
                    ensure!(
                        r.latest.as_ref().is_some_and(|a| a.digest == q["digest"]),
                        "Release changed. Check again."
                    );
                    if op != "update" || running()? {
                        r.validate()?;
                        ensure!(
                            r.mode != "off" && r.pending() && r.error.is_empty(),
                            "This update is no longer available. Check again."
                        );
                        ensure!(
                            hash(&read(&target(&self.root, file)?)?) == r.local,
                            "The plugin changed. Refresh KPAU before updating."
                        );
                        let open = running()?;
                        if op == "closeKeePass" {
                            ensure!(q["confirmed"] == true, "Confirm closing KeePass first.");
                            let sent = open && request_exit(&self.root).is_ok();
                            return Ok(json!({"running":open,"requested":sent}));
                        }
                        if op == "prepareUpdate" || open {
                            return Ok(
                                json!({"running":open,"canAsk":open && supports_exit(&self.root),"needsClose":open}),
                            );
                        }
                    }
                }
                msg = r.install(&self.root, op == "restore", true, &self.theme)?;
                self.log(&msg, "success");
            }
            "settings" => {
                let h = u32::try_from(q["hours"].as_u64().context("Choose a schedule")?)?;
                ensure!([0, 1, 6, 12, 24].contains(&h), "Unsupported schedule");
                let old_hours = self.hours;
                let previous = (self.hours, self.auto_plugins, self.auto_app);
                // Commit permission reductions before any fallible scheduler or feed changes.
                // Background checks must stop even if validation of another preference fails.
                if !cfg!(test)
                    && (h == 0 || q["background"] == false)
                    && crate::background::interval().is_some_and(|v| v != 0)
                {
                    crate::background::configure(0).context("Could not pause background checks")?;
                }
                if h == 0 {
                    self.hours = 0;
                }
                if q["auto_plugins"] != true || h == 0 {
                    self.auto_plugins = false;
                }
                if q["auto_app"] != true {
                    self.auto_app = false;
                }
                if previous != (self.hours, self.auto_plugins, self.auto_app) {
                    self.save(dir)?;
                }
                let feed = q["app_feed"].as_str().unwrap_or(&self.app_feed).trim();
                if q["auto_app"] == true {
                    crate::self_update::validate(feed)?;
                }
                if old_hours != h && crate::scheduler::status(old_hours) == "ready" {
                    if h == 0 {
                        if let Err(e) = change_existing_schedule(old_hours, 0) {
                            msg = format!(
                                "Checks are off. Windows could not remove the existing task. {e}"
                            );
                        }
                    } else {
                        change_existing_schedule(old_hours, h)?;
                    }
                }
                self.app_feed = feed.to_owned();
                self.auto_plugins = h > 0 && q["auto_plugins"] == true;
                self.auto_app = q["auto_app"] == true;
                self.notify = q["notify"] == true;
                self.hours = h;
                self.theme = match q["theme"].as_str() {
                    Some("light") => "light",
                    Some("dark") => "dark",
                    _ => "system",
                }
                .into();
                if msg.is_empty() {
                    msg = "Preferences saved".into();
                }
            }
            "export" => {
                let Some(path) = rfd::FileDialog::new()
                    .set_file_name("KPAU-sources.json")
                    .add_filter("JSON", &["json"])
                    .save_file()
                else {
                    return Ok(json!({}));
                };
                ensure!(
                    path.extension()
                        .is_some_and(|v| v.eq_ignore_ascii_case("json"))
                        && path != dir.join("state.json"),
                    "Choose another JSON filename"
                );
                let list: Vec<_> = self
                    .rules
                    .iter()
                    .map(|r| json!({"file":r.file,"feed":r.feed}))
                    .collect();
                save(&path, &serde_json::to_vec_pretty(&list)?)?;
                msg = "Exported plugin sources".into();
            }
            "import" => {
                let Some(path) = rfd::FileDialog::new()
                    .add_filter("JSON", &["json"])
                    .pick_file()
                else {
                    return Ok(json!({}));
                };
                let rules: Vec<Rule> = serde_json::from_slice(&read(&path)?)?;
                ensure!(rules.len() <= 100, "Too many entries");
                let mut n = 0;
                for mut r in rules {
                    if self
                        .rules
                        .iter()
                        .any(|a| a.file.eq_ignore_ascii_case(&r.file))
                    {
                        continue;
                    }
                    let Ok(p) = target(&self.root, &r.file) else {
                        continue;
                    };
                    r.mode = "off".into();
                    r.validate()?;
                    self.rules.push(Rule {
                        file: r.file,
                        feed: r.feed,
                        mode: r.mode,
                        local: hash(&read(&p)?),
                        installed: file_version(&p),
                        ..Default::default()
                    });
                    n += 1;
                }
                msg = format!("Imported {n} matching sources. Review each to enable it.");
                self.log(&msg, "check");
            }
            _ => bail!("Unknown command"),
        }
        if !cfg!(test)
            && matches!(op, "settings" | "rule" | "remove" | "import" | "choose")
            && let Some(old) = crate::background::interval()
        {
            let enabled = if op == "settings" {
                q["background"] == true
            } else {
                old > 0
            };
            let new = if enabled && self.tracks_fluent() {
                self.hours
            } else {
                0
            };
            if new != old {
                crate::background::configure(new).context("Could not change background checks")?;
            }
        }
        self.save(dir)?;
        Ok(json!({"message":msg}))
    }
}
pub fn dispatch(dir: &Path, q: &Value) -> Result<Value> {
    dispatch_with_status(dir, q, crate::scheduler::status)
}
pub(crate) fn dispatch_with_status(
    dir: &Path,
    q: &Value,
    status: fn(u32) -> &'static str,
) -> Result<Value> {
    if q["op"] == "catalogue" {
        return crate::catalogue::load(dir, q["refresh"] == true);
    }
    if q["op"] == "openEntry" {
        crate::catalogue::open(q["id"].as_str().context("Choose a plugin")?)?;
        return Ok(json!({}));
    }
    if q["op"] == "exitStatus" {
        return Ok(json!({"running":running()?}));
    }
    let lock = fs::File::options()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(dir.join("KAU.lock"))?;
    lock.try_lock()
        .context("Another KPAU operation is running. Retry shortly.")?;
    let mut state = State::load(dir)?;
    if q["op"] == "openWebsite" {
        let file = q["file"]
            .as_str()
            .filter(|f| filename(f))
            .context("Invalid plugin")?;
        let url = if let Some(folder) = q["folder"].as_str() {
            state
                .bundles(&mut vec![])?
                .into_iter()
                .find(|row| row["folder"] == folder && row["file"] == file)
                .and_then(|row| row["website"].as_str().map(str::to_owned))
        } else {
            let rule = state
                .rules
                .iter()
                .find(|r| r.file.eq_ignore_ascii_case(file));
            if rule.is_none() {
                target(&state.root, file)?;
            }
            website(file, rule)
        };
        ensure!(
            q["website"] == json!(url),
            "Plugin source changed. Refresh the list."
        );
        open_website(
            url.as_deref()
                .context("No known project page. Search Discover instead.")?,
        )?;
        return Ok(json!({}));
    }
    if q["op"] == "openPlugins" {
        open_plugins(&state.root)?;
        return Ok(json!({}));
    }
    if !cfg!(test)
        && matches!(q["op"].as_str(), Some("init" | "refresh" | "foreground"))
        && state.use_service()
        && let Some(result) = crate::background::Report::load()
        && state.import_report(result).unwrap_or(false)
    {
        state.save(dir)?;
    }
    // A service poll with no new report should not reread each DLL or disturb focus.
    if q["op"] == "foreground"
        && q["service"] == "running"
        && state.use_service()
        && q["last_report"] == state.last_report
        && (state.time_to_check() > 0
            || !state
                .rules
                .iter()
                .any(|r| r.mode != "off" && !r.file.eq_ignore_ascii_case(DLL)))
    {
        return Ok(json!({"unchanged":true}));
    }
    if q["op"] == "scheduled" && state.hours == 0 {
        return Ok(json!({"message":"Schedule disabled"}));
    }
    if q["op"] == "scheduled" && status(state.hours) != "ready" {
        return Ok(json!({"message":"Windows schedule unavailable"}));
    }
    if q["op"] == "foreground" && status(state.hours) != "missing" {
        return Ok(json!({"state":state.view()}));
    }
    let mut ans = match state.command(dir, q) {
        Ok(v) => v,
        Err(e) => {
            let msg = format!("{e:#}");
            if q["op"] == "settings" {
                // A permission reduction may have committed before another setting failed.
                let saved = State::load(dir)?;
                return Ok(json!({"error":msg,"saved":saved.preferences()}));
            }
            if q["op"] == "update" || q["op"] == "restore" {
                state.log(&msg, "error");
                state.save(dir)?;
            }
            return Err(e);
        }
    };
    match q["op"].as_str() {
        Some(
            "appInstall" | "prepareBundle" | "exitForBundle" | "prepareInstall" | "exitForInstall"
            | "prepareRecovery" | "probe" | "scheduled" | "export" | "prepareUpdate"
            | "closeKeePass",
        ) => {}
        Some("appCheck") => {
            if !ans["message"].is_null() {
                ans["history"] = json!(state.history)
            }
        }
        Some("settings") => ans["preferences"] = state.preferences(),
        Some("installPlugin" | "installBundle") if ans["needsClose"] == true => {}
        Some("update") if q["more"] == true || ans["needsClose"] == true => {}
        _ => ans["state"] = state.view(),
    }
    Ok(ans)
}

fn notify(message: &str) -> Result<()> {
    use winapi_ui::{
        Data::Xml::Dom::XmlDocument,
        UI::Notifications::{ToastNotification, ToastNotificationManager},
        core::HSTRING,
    };
    let xml = XmlDocument::new()?;
    let content = message
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");
    xml.LoadXml(&HSTRING::from(format!(r#"<toast><visual><binding template="ToastGeneric"><text>KPAU • KeePass Auto Update</text><text>{content}</text></binding></visual></toast>"#)))?;
    let app_id = "KeeAutoUpdate.KAU";
    let id = HSTRING::from(app_id);
    let profile = winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER);
    let (key, _) = profile.create_subkey(r"Software\Classes\AppUserModelId\KeeAutoUpdate.KAU")?;
    key.set_value("DisplayName", &"KeePass Auto Update")?;
    key.set_value("ShowInSettings", &1u32)?;
    ToastNotificationManager::CreateToastNotifierWithId(&id)?
        .Show(&ToastNotification::CreateToastNotification(&xml)?)?;
    Ok(())
}
