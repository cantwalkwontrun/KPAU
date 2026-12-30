//! Discover installations are interactive. Only the native worker owns the reviewed bytes.
use crate::{
    catalogue,
    manager::{Rule, State, now, suggestion},
    source::*,
    windows::*,
};
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use std::{
    cell::RefCell,
    collections::HashSet,
    fs,
    io::{Cursor, Write},
    path::{Path, PathBuf},
    time::Instant,
};

struct Plan {
    review: Value,
    rule: Rule,
    bytes: Vec<u8>,
    created: Instant,
}
thread_local! {static PENDING:RefCell<Option<Plan>>=const {RefCell::new(None)};}
pub fn discard() {
    PENDING.with(|slot| slot.take());
}

fn key(value: &str) -> String {
    value
        .to_ascii_lowercase()
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .collect()
}
fn stem(file: &str) -> &str {
    file.rsplit_once('.').map_or(file, |p| p.0)
}
fn unversioned(file: &str) -> &str {
    let base = stem(file);
    base.rsplit_once(['-', '_', ' '])
        .filter(|(_, suffix)| version(suffix).is_ok())
        .map_or(base, |(n, _)| n)
}
fn pattern(asset: &str, tag: &str) -> String {
    let base = stem(asset);
    let ver = tag.trim_start_matches(['v', 'V']);
    if version(ver).is_ok() && ver.contains('.') {
        for (s, token) in [(tag, "{tag}"), (ver, "{version}")] {
            if let Some(prefix) = base.strip_suffix(s)
                && prefix.ends_with(['-', '_', ' ', '.'])
            {
                return format!("{prefix}{token}{}", &asset[base.len()..]);
            }
        }
    }
    asset.into()
}
fn select(project: &str, name: &str, mut list: Vec<Release>) -> Result<Release> {
    if project.eq_ignore_ascii_case(FLUENT) {
        return list
            .into_iter()
            .find(|r| r.asset == DLL)
            .context("Official Fluent Theme DLL unavailable.");
    }
    let project_name = project.split_once('/').context("Invalid project")?.1;
    let rank = |r: &Release| {
        let id = key(unversioned(&r.asset));
        let exact = [key(name), key(project_name)]
            .iter()
            .any(|n| id == *n || id == format!("{n}plugin"));
        match (exact, filename(&r.asset)) {
            (true, true) => 0,
            (true, false) => 1,
            (false, true) => 2,
            (false, false) => 3,
        }
    };
    list.retain(|r| {
        !r.beta && (filename(&r.asset) || r.asset.to_ascii_lowercase().ends_with(".zip"))
    });
    list.sort_by_key(rank);
    let best = list.first().context("No compatible release file.")?;
    ensure!(
        list.get(1).is_none_or(|other| rank(other) != rank(best)),
        "Several release files match. Use the official installation instructions."
    );
    Ok(list.remove(0))
}
fn unpack(asset: &str, raw: Vec<u8>) -> Result<(String, Vec<u8>)> {
    if filename(asset) {
        return Ok((asset.into(), raw));
    }
    ensure!(
        asset.to_ascii_lowercase().ends_with(".zip"),
        "Unsupported package"
    );
    let mut zip = zip::ZipArchive::new(Cursor::new(&raw))?;
    ensure!(zip.len() <= 256, "Too many ZIP entries");
    let mut found = None;
    for i in 0..zip.len() {
        let f = zip.by_index(i)?;
        let n = f.name()?;
        let base = n.rsplit('/').next().unwrap_or_default();
        if f.is_file() && filename(base) {
            ensure!(
                found.is_none(),
                "Multiple plugin files. Follow the publisher’s instructions."
            );
            found = Some(base.to_owned());
        }
    }
    let file = found.context("No single plugin found in the archive.")?;
    let data = extract(&raw, &file)?;
    Ok((file, data))
}
fn plugin_key(file: &str) -> String {
    key(unversioned(file))
}

// KeePass can load a plugin from a subfolder or a versioned package.
pub(crate) struct InstalledPlugins(HashSet<String>);

impl InstalledPlugins {
    pub(crate) fn scan(root: &Path) -> Result<Self> {
        let mut keys = HashSet::new();
        let mut folders = vec![root.join("Plugins")];
        while let Some(dir) = folders.pop() {
            for item in fs::read_dir(dir)? {
                let item = item?;
                let kind = item.file_type()?;
                if kind.is_file() {
                    if let Some(name) = item.file_name().to_str().filter(|s| filename(s)) {
                        keys.insert(plugin_key(name));
                    }
                } else if kind.is_dir() && plain(&item.path())?.is_dir() {
                    folders.push(item.path())
                }
            }
        }
        Ok(Self(keys))
    }

    pub(crate) fn contains(&self, file: &str) -> bool {
        self.0.contains(&plugin_key(file))
    }
}
fn preflight(state: &State, rule: &Rule) -> Result<()> {
    check_root(&state.root)?;
    rule.validate()?;
    ensure!(
        rule.mode == "ask" && !rule.feed.beta && !rule.feed.repo.is_empty(),
        "Expected a stable update source"
    );
    let known = suggestion(&rule.file);
    ensure!(
        known.is_empty() || known.eq_ignore_ascii_case(&rule.feed.repo),
        "The file belongs to another known plugin source."
    );
    if rule.file.eq_ignore_ascii_case(DLL) {
        ensure!(
            version(&file_version(&state.root.join("KeePass.exe")))? >= [2, 62, 0, 0],
            "Fluent Theme requires KeePass 2.62 or newer."
        );
    }
    let requested = plugin_key(&rule.file);
    ensure!(
        !state
            .rules
            .iter()
            .any(|r| (filename(&r.file) && plugin_key(&r.file) == requested)
                || r.feed.repo.eq_ignore_ascii_case(&rule.feed.repo)),
        "This plugin is already tracked. Use Plugins to manage it."
    );
    ensure!(
        !InstalledPlugins::scan(&state.root)?.contains(&rule.file),
        "This plugin is already installed. Use Plugins to manage it."
    );
    Ok(())
}
fn make_plan(
    state: &State,
    project: &str,
    name: &str,
    release: Release,
    raw: Vec<u8>,
) -> Result<Plan> {
    ensure!(
        !release.beta && hash(&raw) == release.digest,
        "Release checksum mismatch."
    );
    let (file, bytes) = unpack(&release.asset, raw)?;
    if file.to_ascii_lowercase().ends_with(".dll") {
        ensure!(
            bytes.windows(7).any(|s| s == b"KeePass"),
            "This DLL could not be identified as a KeePass plugin."
        );
    }
    payload(&bytes, &file)?;
    let rule = Rule {
        file: file.clone(),
        mode: "ask".into(),
        installed: release.tag.clone(),
        local: hash(&bytes),
        feed: Feed {
            repo: project.into(),
            asset: pattern(&release.asset, &release.tag),
            ..Default::default()
        },
        checked: now(),
        latest: Some(release.clone()),
        ..Default::default()
    };
    preflight(state, &rule)?;
    let sig = if file.to_ascii_lowercase().ends_with(".dll") {
        let mut temp = tempfile::Builder::new().suffix(".kau-stage").tempfile()?;
        temp.write_all(&bytes)?;
        let path = temp.into_temp_path();
        let sig = signature(&path);
        ensure!(
            sig != "Unverified",
            "The DLL signature could not be verified."
        );
        let v = file_version(&path);
        if !v.is_empty()
            && let Ok(tag) = version(&release.tag)
        {
            ensure!(
                version(&v)? == tag,
                "The DLL version differs from the release tag."
            );
        }
        sig
    } else {
        "PLGX package"
    };
    let review = json!({"root":state.root,"name":name,"file":file,"project":project,"tag":release.tag,
        "asset":release.asset,"digest":release.digest,"signature":sig,"local":rule.local});
    Ok(Plan {
        rule,
        review,
        bytes,
        created: Instant::now(),
    })
}
fn prepare(state: &State, q: &Value) -> Result<Value> {
    discard();
    check_root(&state.root)?;
    ensure!(
        q["root"] == json!(state.root),
        "KeePass installation changed. Refresh first."
    );
    let id = q["id"].as_str().context("Missing listing")?;
    let name = q["name"].as_str().context("Missing plugin")?;
    let project = q["project"].as_str().context("No supported repository")?;
    catalogue::verify_entry(id, name, project)?;
    let releases = releases(project, false).context(
        "No supported stable package found. Check the publisher’s installation instructions.",
    )?;
    let release = select(project, name, releases)?;
    let raw = checked_asset(&release, true)?;
    let plan = make_plan(state, project, name, release, raw)?;
    let open = running()?;
    let response =
        json!({"review":plan.review,"running":open,"canAsk":open && supports_exit(&state.root)});
    PENDING.with(|s| s.replace(Some(plan)));
    Ok(response)
}

pub fn command(state: &mut State, dir: &Path, q: &Value) -> Result<Value> {
    if q["op"] == "prepareInstall" {
        return prepare(state, q);
    }
    ensure!(
        q["confirmed"] == true,
        "Review the plugin before installing."
    );
    PENDING.with(|slot| finish(state, dir, q, &mut slot.borrow_mut()))
}
fn finish(state: &mut State, dir: &Path, q: &Value, pending: &mut Option<Plan>) -> Result<Value> {
    let p = pending
        .as_ref()
        .context("Review the plugin again in Discover.")?;
    ensure!(
        p.created.elapsed().as_secs() < 600
            && q["review"] == p.review
            && p.review["root"] == json!(state.root),
        "This review expired or changed. Start again from Discover."
    );
    preflight(state, &p.rule)?;
    let open = running()?;
    if q["op"] == "exitForInstall" {
        return Ok(json!({"running":open,"requested":open && request_exit(&state.root).is_ok()}));
    }
    ensure!(q["op"] == "installPlugin", "Unknown installation command");
    if open {
        return Ok(json!({"needsClose":true,"canAsk":supports_exit(&state.root)}));
    }
    let file = &p.rule.file;
    let mut swap = Swap {
        root: state.root.clone(),
        file: file.clone(),
        before: PriorFile::New,
        after: p.rule.local.clone(),
        origin: p.rule.feed.repo.clone(),
        version: p.rule.installed.clone(),
        rollback: false,
        stage: PathBuf::new(),
    };
    let msg = format!("Installed {file}. Update tracking is on • Ask first.");
    state.rules.push(p.rule.clone());
    if file.eq_ignore_ascii_case(DLL) {
        state.last_fluent_check = crate::background::clock();
    }
    state.log(&format!("{msg} Source • {}", p.rule.feed.repo), "success");
    // Prepare the tracking state first. Publish it only after the file was verified.
    let path = dir.join("state.json");
    let staged = stage_save(&path, &serde_json::to_vec_pretty(state)?)?;
    swap.execute(&p.bytes, true, &state.theme)?;
    pending.take();
    staged.persist(&path).context("The plugin was installed but its update settings could not be saved. Rescan Plugins and choose Set up updates.")?;
    Ok(json!({"message":msg}))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manager::dispatch;
    fn release(asset: &str) -> Release {
        Release {
            asset: asset.into(),
            tag: "v1.4".into(),
            ..Default::default()
        }
    }
    fn plgx() -> Vec<u8> {
        let mut bytes = vec![0; 64];
        bytes[..8].copy_from_slice(&[0x19, 0x07, 0xd9, 0x65, 0x03, 0x05, 0xdd, 0x3d]);
        bytes
    }
    fn package(names: &[&str]) -> Result<Vec<u8>> {
        let mut z = zip::ZipWriter::new(Cursor::new(Vec::new()));
        for name in names {
            z.start_file(*name, zip::write::SimpleFileOptions::default())?;
            z.write_all(&plgx())?;
        }
        Ok(z.finish()?.into_inner())
    }
    fn fixture() -> Result<(tempfile::TempDir, State)> {
        let dir = tempfile::tempdir()?;
        let root = dir.path().to_path_buf();
        fs::create_dir(root.join("Plugins"))?;
        fs::write(root.join("KeePass.exe"), b"fixture")?;
        let state = State {
            root: root.clone(),
            ..Default::default()
        };
        save(&root.join("state.json"), &serde_json::to_vec(&state)?)?;
        Ok((dir, state))
    }
    #[test]
    fn packaging_and_templates() -> Result<()> {
        assert_eq!(pattern("Foo-1.4.zip", "v1.4"), "Foo-{version}.zip");
        assert_eq!(pattern("Foo-v1.4.plgx", "v1.4"), "Foo-{tag}.plgx");
        assert_eq!(pattern("Foo.plgx", "v1.4"), "Foo.plgx");
        assert_eq!(
            select(
                "user/Foo",
                "Foo",
                vec![release("Foo.zip"), release("Foo.plgx")]
            )?
            .asset,
            "Foo.plgx"
        );
        assert!(
            select(
                "user/Foo",
                "Foo",
                vec![release("foo32.dll"), release("foo64.dll")]
            )
            .is_err()
        );
        assert!(select(FLUENT, "Fluent Theme", vec![release("bad.dll")]).is_err());
        for bad in [
            &["../Foo.plgx"][..],
            &["Foo.plgx", "other.dll"],
            &["foo.plgx", "setup.exe"],
            &["data.txt"],
        ] {
            assert!(unpack("x.zip", package(bad)?).is_err());
        }
        Ok(())
    }
    #[test]
    fn recovery_rechecks_nested_plugins_after_preview() -> Result<()> {
        let (dir, state) = fixture()?;
        fs::create_dir_all(dir.path().join("Plugins/Old/Example.dll"))?;
        assert!(!InstalledPlugins::scan(&state.root)?.contains("Example.plgx"));
        let removed = recovery_folder(dir.path());
        fs::create_dir(&removed)?;
        fs::write(removed.join("Example.plgx.123.disabled"), plgx())?;
        let mut q = json!({"root":state.root,"file":"Example.plgx","stamp":123,"download":false});
        let preview = state.recover(&q, false)?;
        q["review"] = preview["review"].clone();
        q["confirmed"] = json!(true);

        let sub = dir.path().join("Plugins/Example");
        fs::create_dir(&sub)?;
        fs::write(sub.join("EXAMPLE-1.1.dll"), b"new installation")?;
        assert!(state.recovery_list()?.is_empty());
        let err = state.recover(&q, true).unwrap_err();
        assert!(err.to_string().contains("already installed"));
        assert!(!dir.path().join("Plugins/Example.plgx").exists());
        Ok(())
    }
    #[test]
    fn cancellation_expiry_and_duplicates() -> Result<()> {
        let (d, state) = fixture()?;
        let bytes = plgx();
        let mut r = release("Example.plgx");
        assert!(make_plan(&state, "User/Example", "Example", r.clone(), bytes.clone()).is_err());
        r.digest = hash(&bytes);
        let make = || make_plan(&state, "User/Example", "Example", r.clone(), bytes.clone());
        let plan = make()?;
        let q = json!({"op":"installPlugin","review":plan.review,"confirmed":true});
        PENDING.with(|s| s.replace(Some(plan)));
        discard();
        assert!(dispatch(d.path(), &q).is_err());
        let mut plan = make()?;
        plan.created -= std::time::Duration::from_secs(601);
        PENDING.with(|s| s.replace(Some(plan)));
        assert!(dispatch(d.path(), &q).is_err());
        let sub = d.path().join("Plugins/Example");
        fs::create_dir(&sub)?;
        fs::write(sub.join("EXAMPLE-1.1.dll"), b"old")?;
        assert!(make().is_err());
        assert_eq!(
            dispatch(d.path(), &json!({"op":"init"}))?["state"]["rule_count"],
            0
        );
        discard();
        Ok(())
    }
    #[test]
    fn reviewed_zip_is_installed_once_and_tracked() -> Result<()> {
        let (d, state) = fixture()?;
        let data = package(&["plugin/Example.plgx", "readme.md"])?;
        let mut r = release("Example-1.4.zip");
        r.digest = hash(&data);
        let plan = make_plan(&state, "User/Example", "Example", r, data)?;
        let q = json!({"op":"installPlugin","review":plan.review,"confirmed":true});
        PENDING.with(|s| s.replace(Some(plan)));
        let mut bad = q.clone();
        bad["confirmed"] = json!(false);
        assert!(dispatch(d.path(), &bad).is_err());
        let mut bad = q.clone();
        bad["review"]["file"] = json!("Other.dll");
        assert!(dispatch(d.path(), &bad).is_err());
        let dest = d.path().join("Plugins/Example.plgx");
        fs::write(&dest, b"do not replace")?;
        assert!(dispatch(d.path(), &q).is_err());
        assert_eq!(read(&dest)?, b"do not replace");
        assert_eq!(
            dispatch(d.path(), &json!({"op":"init"}))?["state"]["rule_count"],
            0
        );
        fs::remove_file(&dest)?;
        dispatch(d.path(), &q)?;
        assert!(dispatch(d.path(), &q).is_err());
        assert_eq!(read(&dest)?, plgx());
        let view = dispatch(d.path(), &json!({"op":"init"}))?;
        let item = &view["state"]["items"][0];
        assert_eq!(item["rule"]["mode"], "ask");
        assert_eq!(item["rule"]["feed"]["asset"], "Example-{version}.zip");
        assert_eq!(item["rule"]["feed"]["repo"], "User/Example");
        assert_eq!(item["pending"], false);
        assert_eq!(item["changed"], false);
        Ok(())
    }
    #[test]
    #[ignore = "requires live KeePass and GitHub"]
    fn live_discover_and_check() -> Result<()> {
        let (d, state) = fixture()?;
        let q = json!({"op":"prepareInstall","id":"globalsearch","project":"Rookiestyle/GlobalSearch","name":"GlobalSearch","root":state.root});
        let prepared = dispatch(d.path(), &q)?;
        assert_eq!(prepared["review"]["file"], "GlobalSearch.plgx");
        assert!(!state.root.join("Plugins/GlobalSearch.plgx").exists());
        dispatch(
            d.path(),
            &json!({"op":"installPlugin","confirmed":true,"review":prepared["review"]}),
        )?;
        let result = dispatch(d.path(), &json!({"op":"check"}))?;
        let item = &result["state"]["items"][0];
        assert_eq!(item["rule"]["feed"]["repo"], q["project"]);
        assert_eq!(item["rule"]["error"], "");
        assert_eq!(
            item["rule"]["latest"]["digest"],
            prepared["review"]["digest"]
        );
        assert_eq!(item["pending"], false);
        Ok(())
    }
}
