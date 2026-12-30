//! Whole-folder updates. Folder names and members come from a compiled package
//! layout, never a webview request, archive path or the local tracking file.
use crate::{manager::State, source::*, windows::*};
use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    cell::RefCell,
    collections::BTreeMap,
    fs,
    io::{Cursor, Write},
    path::{Path, PathBuf},
    time::Instant,
};

pub const PROJECT: &str = "cantwalkwontrun/KeepassFaviconExtractor";
pub const FOLDER: &str = "FaviconExtractor";
pub const MAIN: &str = "FaviconExtractor.dll";
const BACKUPS: &str = "KPAU Backups";
const DIRS: &[&str] = &["native", "native/x64", "native/x86"];
const FILES: &[&str] = &[
    MAIN,
    "HtmlAgilityPack.dll",
    "INSTALL.html",
    "LICENSE",
    "SharpVectors.Converters.Wpf.dll",
    "SharpVectors.Core.dll",
    "SharpVectors.Css.dll",
    "SharpVectors.Dom.dll",
    "SharpVectors.Model.dll",
    "SharpVectors.Rendering.Wpf.dll",
    "SharpVectors.Runtime.Wpf.dll",
    "THIRD-PARTY-NOTICES.txt",
    "native/THIRD-PARTY-NOTICES.txt",
    "native/x64/libsharpyuv.dll",
    "native/x64/libwebp.dll",
    "native/x86/libsharpyuv.dll",
    "native/x86/libwebp.dll",
];
type Files = BTreeMap<&'static str, Vec<u8>>;

pub fn supported(data: &[u8]) -> bool {
    let marker: Vec<_> = FAVICON_FEED
        .encode_utf16()
        .flat_map(u16::to_le_bytes)
        .collect();
    data.windows(marker.len()).any(|s| s == marker)
}

fn fingerprint(files: &Files) -> String {
    // Fixed, unique member names in deterministic order. Bind each name to its digest.
    let mut bytes = Vec::new();
    for (name, data) in files {
        bytes.extend_from_slice(name.as_bytes());
        bytes.push(0);
        bytes.extend_from_slice(hash(data).as_bytes());
    }
    hash(&bytes)
}

fn unpack(raw: &[u8]) -> Result<Files> {
    ensure!(raw.len() <= MAX, "ZIP exceeds the size limit");
    let mut zip = zip::ZipArchive::new(Cursor::new(raw))?;
    ensure!(
        zip.len() == FILES.len() && !zip.has_duplicate_names() && !zip.has_overlapping_entries()?,
        "Unexpected ZIP layout. Follow the publisher’s instructions."
    );
    let mut files = Files::new();
    let mut remaining = MAX;
    for i in 0..zip.len() {
        let entry = zip.by_index(i)?;
        let path = entry.name()?;
        let relative = path
            .strip_prefix("FaviconExtractor/")
            .context("Unexpected ZIP folder")?;
        let name = FILES
            .iter()
            .copied()
            .find(|s| *s == relative)
            .context("Unknown ZIP member. Use the publisher’s installation instructions.")?;
        ensure!(
            entry.name_raw() == path.as_bytes()
                && entry.is_file()
                && !entry.encrypted()
                && !entry.is_symlink()
                && !files.contains_key(name)
                && entry.size() <= remaining as u64,
            "Unsafe, duplicate or oversized ZIP member"
        );
        let expected = entry.size();
        let data = read_limit(entry, remaining)?;
        ensure!(data.len() as u64 == expected, "Incomplete ZIP member");
        remaining -= data.len();
        files.insert(name, data);
    }
    Ok(files)
}

// Check the complete tree, including unexpected settings, hidden files and links.
// Refuse to overwrite installations with user additions or a different layout.
fn snapshot(dir: &Path) -> Result<Files> {
    ensure!(plain(dir)?.is_dir(), "Missing plugin folder");
    let mut files = Files::new();
    let mut remaining = MAX;
    for part in std::iter::once("").chain(DIRS.iter().copied()) {
        let sub = dir.join(part);
        ensure!(plain(&sub)?.is_dir(), "Unexpected plugin folder");
        for item in fs::read_dir(&sub)? {
            let item = item?;
            let name = item
                .file_name()
                .into_string()
                .map_err(|_| anyhow::anyhow!("Unknown file in the plugin folder"))?;
            let path = if part.is_empty() {
                name
            } else {
                format!("{part}/{name}")
            };
            let meta = plain(&item.path())?;
            if meta.is_dir() && DIRS.contains(&path.as_str()) {
                continue;
            }
            let key = FILES.iter().copied().find(|f| *f == path).context(
                "Extra files or folders found. Keep your custom files and update manually.",
            )?;
            ensure!(
                meta.is_file() && meta.len() <= remaining as u64,
                "Invalid plugin folder size"
            );
            let data = read(&item.path())?;
            remaining = remaining
                .checked_sub(data.len())
                .context("Plugin folder is too large")?;
            files.insert(key, data);
        }
    }
    ensure!(
        files.len() == FILES.len(),
        "The installed package is incomplete. Update manually."
    );
    Ok(files)
}

fn stage(dir: &Path, files: &Files) -> Result<()> {
    for part in DIRS {
        fs::create_dir(dir.join(part))?;
    }
    for (path, data) in files {
        let mut f = fs::File::create_new(dir.join(path))?;
        f.write_all(data)?;
        f.sync_all()?;
    }
    Ok(())
}

fn verify_files(live: &Path, staged: &Path, files: &Files, tag: &str) -> Result<()> {
    ensure!(files.len() == FILES.len(), "Incomplete package");
    ensure!(
        supported(&files[MAIN]),
        "The plugin update source changed. Review the release manually."
    );
    ensure!(
        version(&file_version(&staged.join(MAIN)))? == version(tag)?,
        "DLL version differs from the release"
    );
    for name in FILES.iter().filter(|s| s.ends_with(".dll")) {
        let bytes = &files[name];
        if name.starts_with("native/") {
            let pos = dll_header(bytes)?;
            let machine = u16::from_le_bytes(bytes[pos + 4..pos + 6].try_into()?);
            ensure!(
                machine
                    == if name.starts_with("native/x64/") {
                        0x8664
                    } else {
                        0x014c
                    },
                "Wrong architecture for {name}"
            );
        } else {
            payload(bytes, name)?;
        }
        let new = signature(&staged.join(name));
        ensure!(
            new != "Unverified" && (new == "Verified" || signature(&live.join(name)) != "Verified"),
            "Invalid or missing publisher signature for {name}"
        );
    }
    Ok(())
}

fn release(tag: &str) -> Result<Release> {
    version(tag)?;
    let mut releases = releases(PROJECT, false)?.into_iter().filter(|r| {
        r.asset
            == format!(
                "KeepassFaviconExtractor-{}.zip",
                r.tag.trim_start_matches('v')
            )
    });
    let r = releases
        .next()
        .context("No supported stable ZIP with a SHA-256 checksum. Use View releases.")?;
    ensure!(
        releases.next().is_none() && version(&r.tag)? == version(tag)?,
        "Release changed. Check for updates again."
    );
    Ok(r)
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Transaction {
    root: PathBuf,
    tag: String,
    digest: String,
    before: String,
    after: String,
    previous: String,
}

fn installed(root: &Path) -> PathBuf {
    root.join("Plugins").join(FOLDER)
}
fn backup_dir(root: &Path) -> PathBuf {
    root.join(BACKUPS).join(FOLDER)
}
fn exists(path: &Path) -> Result<bool> {
    match fs::symlink_metadata(path) {
        Ok(_) => Ok(true),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(e.into()),
    }
}
fn existing(root: &Path, tag: &str) -> Result<Files> {
    check_root(root)?;
    let dir = installed(root);
    let files = snapshot(&dir)?;
    ensure!(
        supported(&files[MAIN]) && version(&file_version(&dir.join(MAIN)))? < version(tag)?,
        "The installed plugin differs from the supported build or is already up to date."
    );
    ensure!(
        !exists(&root.join("Plugins").join(MAIN))?,
        "A second copy of this plugin is installed."
    );
    Ok(files)
}
// Clean up the empty container on failure, but never auto-delete a moved folder.
fn set_aside(source: &Path, parent: &Path, prefix: &str) -> Result<PathBuf> {
    let container = tempfile::Builder::new().prefix(prefix).tempdir_in(parent)?;
    fs::rename(source, container.path().join(FOLDER))?;
    Ok(container.keep().join(FOLDER))
}

impl Transaction {
    fn check(&self) -> Result<()> {
        ensure!(
            fingerprint(&existing(&self.root, &self.tag)?) == self.before,
            "Plugin files changed since review. Check again."
        );
        let parent = self.root.join(BACKUPS);
        if exists(&parent)? {
            ensure!(plain(&parent)?.is_dir(), "Unsafe backup folder");
            let backup = backup_dir(&self.root);
            if exists(&backup)? {
                ensure!(
                    valid_hash(&self.previous) && fingerprint(&snapshot(&backup)?) == self.previous,
                    "The previous backup is unrecognised or changed. Move it to a safe location before retrying."
                );
            }
        }
        Ok(())
    }

    fn apply(&self, raw: &[u8]) -> Result<()> {
        ensure!(!running()?, "Exit KeePass before updating.");
        self.check()?;
        ensure!(hash(raw) == self.digest, "ZIP checksum mismatch");
        let files = unpack(raw)?;
        ensure!(
            fingerprint(&files) == self.after,
            "Package changed since review"
        );
        let active = installed(&self.root);
        let parent = self.root.join(BACKUPS);
        if !exists(&parent)? {
            fs::create_dir(&parent)?;
        }
        ensure!(plain(&parent)?.is_dir(), "Unsafe backup folder");
        // Stage outside Plugins on the same volume. Only this new tree is disposable.
        let stage_dir = tempfile::Builder::new()
            .prefix("kpau-stage-")
            .tempdir_in(&parent)?;
        stage(stage_dir.path(), &files)?;
        verify_files(&active, stage_dir.path(), &files, &self.tag)?;
        self.check()?;
        ensure!(
            fingerprint(&snapshot(stage_dir.path())?) == self.after,
            "Staged files changed"
        );
        ensure!(!running()?, "KeePass reopened. Close it and try again.");
        self.publish(stage_dir.path())
    }

    fn publish(&self, staged: &Path) -> Result<()> {
        let live = installed(&self.root);
        let backup = backup_dir(&self.root);
        let parent = self.root.join(BACKUPS);
        let retired = if exists(&backup)? {
            ensure!(
                valid_hash(&self.previous) && fingerprint(&snapshot(&backup)?) == self.previous,
                "Backup changed"
            );
            Some(
                set_aside(&backup, &parent, "kpau-old-")
                    .context("Cannot rotate previous backup")?,
            )
        } else {
            None
        };
        let result = (|| -> Result<()> {
            fs::rename(&live, &backup)
                .context("Cannot move the old folder. Check file locks and permissions.")?;
            let replace = (|| -> Result<()> {
                ensure!(
                    fingerprint(&snapshot(&backup)?) == self.before,
                    "Installed files changed during backup"
                );
                ensure!(!running()?, "KeePass reopened during the update");
                fs::rename(staged, &live).context("Could not activate the new plugin folder")?;
                if !snapshot(&live).is_ok_and(|f| fingerprint(&f) == self.after) {
                    // Keep unexpected files out of the temporary directory's automatic cleanup.
                    set_aside(&live, &parent, "kpau-failed-")?;
                    bail!("Post-install verification failed");
                }
                Ok(())
            })();
            if let Err(err) = replace {
                fs::rename(&backup, &live).with_context(|| {
                    format!(
                        "Cannot restore automatically. The original folder is at {}",
                        backup.display()
                    )
                })?;
                return Err(err.context("The original plugin folder was restored."));
            }
            Ok(())
        })();
        if let Some(old) = retired {
            if result.is_err() {
                if exists(&backup)? {
                    // Automatic recovery could not complete. Never obscure the location
                    // of the original folder by trying to put the retired backup there.
                    return result;
                }
                fs::rename(&old, &backup).with_context(|| {
                    format!("The earlier backup was preserved at {}", old.display())
                })?;
            } else if snapshot(&old).is_ok_and(|f| fingerprint(&f) == self.previous) {
                // Only retire an intact KPAU backup after confirming the replacement.
                for name in FILES {
                    let _ = fs::remove_file(old.join(name));
                }
                for part in DIRS.iter().rev() {
                    let _ = fs::remove_dir(old.join(part));
                }
                let _ = fs::remove_dir(&old);
            }
            let _ = fs::remove_dir(old.parent().unwrap());
        }
        result
    }

    fn execute(&self, raw: &[u8], theme: &str) -> Result<()> {
        if protected(&self.root) {
            elevate("--approve-bundle", self, theme)?;
            ensure!(
                fingerprint(&snapshot(&installed(&self.root))?) == self.after
                    && fingerprint(&snapshot(&backup_dir(&self.root))?) == self.before,
                "Could not confirm the protected folder update"
            );
            Ok(())
        } else {
            self.apply(raw)
        }
    }
}

// The helper accepts no URL, member names, staging path or publisher from the caller.
// Derive the destination locally and independently verify the stable release and digest.
pub fn approve(arg: &str, theme: &str) -> Result<()> {
    use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
    ensure!(arg.len() < 4096, "Invalid folder request");
    let tx: Transaction = serde_json::from_slice(&URL_SAFE_NO_PAD.decode(arg)?)?;
    ensure!(
        protected(&tx.root)
            && valid_hash(&tx.digest)
            && valid_hash(&tx.before)
            && valid_hash(&tx.after)
            && tx.tag.len() <= 32
            && version(&tx.tag).is_ok(),
        "Unsupported folder update"
    );
    tx.check()?;
    ensure!(!running()?, "Exit KeePass before updating.");
    dialogs::confirm(
        theme,
        dialogs::Action::Update,
        &[
            ("Replace folder", &installed(&tx.root).display().to_string()),
            ("Source", &format!("{PROJECT} • {}", tx.tag)),
            ("ZIP SHA-256", &tx.digest),
        ],
    )?;
    let r = release(&tx.tag)?;
    ensure!(
        r.tag == tx.tag && r.digest == tx.digest,
        "Release changed since review"
    );
    tx.apply(&checked_asset(&r, true)?)
}

struct Plan {
    tx: Transaction,
    review: Value,
    raw: Vec<u8>,
    created: Instant,
}
thread_local! {static PENDING:RefCell<Option<Plan>>=const {RefCell::new(None)};}
pub fn discard() {
    PENDING.with(|p| p.take());
}

fn plan(state: &State, r: &Release, raw: Vec<u8>) -> Result<Plan> {
    ensure!(!r.beta && hash(&raw) == r.digest, "ZIP checksum mismatch");
    let before = existing(&state.root, &r.tag)?;
    let live = installed(&state.root);
    let files = unpack(&raw)?;
    let dir = tempfile::tempdir()?;
    stage(dir.path(), &files)?;
    verify_files(&live, dir.path(), &files, &r.tag)?;
    let tx = Transaction {
        root: state.root.clone(),
        tag: r.tag.clone(),
        digest: r.digest.clone(),
        before: fingerprint(&before),
        after: fingerprint(&files),
        previous: state.favicon_backup.clone(),
    };
    tx.check()?;
    let changed = files
        .iter()
        .filter_map(|(name, data)| (before[name] != *data).then_some(*name))
        .collect::<Vec<_>>();
    let review = json!({"bundle":true,"protected":protected(&state.root),"root":tx.root,"name":"Favicon Extractor","project":PROJECT,
        "folder":FOLDER,"file":MAIN,"tag":r.tag,"asset":r.asset,"digest":r.digest,
        "current":file_version(&live.join(MAIN)),"local":tx.before,"count":files.len(),"changed":changed,
        "signature":signature(&dir.path().join(MAIN))});
    Ok(Plan {
        tx,
        review,
        raw,
        created: Instant::now(),
    })
}
pub fn command(state: &mut State, dir: &Path, q: &Value) -> Result<Value> {
    if q["op"] == "prepareBundle" {
        discard();
        ensure!(
            q["root"] == json!(state.root) && q["folder"] == FOLDER && q["file"] == MAIN,
            "Unsupported package. Refresh the list."
        );
        let latest = state.favicon.latest.as_str();
        ensure!(
            q["tag"] == latest && !latest.is_empty(),
            "Check for updates before continuing."
        );
        existing(&state.root, latest)?;
        let r = release(latest)?;
        let p = plan(state, &r, checked_asset(&r, true)?)?;
        let open = running()?;
        let answer =
            json!({"review":p.review,"running":open,"canAsk":open && supports_exit(&state.root)});
        PENDING.with(|s| s.replace(Some(p)));
        return Ok(answer);
    }
    PENDING.with(|slot| finish(state, dir, q, &mut slot.borrow_mut()))
}
fn finish(state: &mut State, dir: &Path, q: &Value, slot: &mut Option<Plan>) -> Result<Value> {
    let p = slot.as_ref().context("Review the ZIP again.")?;
    ensure!(
        q["confirmed"] == true
            && p.review == q["review"]
            && p.tx.root == state.root
            && p.tx.previous == state.favicon_backup
            && p.created.elapsed().as_secs() < 600,
        "Folder update review expired or changed. Review the ZIP again."
    );
    p.tx.check()?;
    let open = running()?;
    if q["op"] == "exitForBundle" {
        return Ok(json!({"running":open,"requested":open&&request_exit(&state.root).is_ok()}));
    }
    ensure!(q["op"] == "installBundle", "Unknown folder operation");
    if open {
        return Ok(json!({"needsClose":true,"canAsk":supports_exit(&state.root)}));
    }
    let msg = format!(
        "Updated Favicon Extractor to {}. Previous folder saved in {BACKUPS}.",
        p.tx.tag
    );
    state.favicon_backup = p.tx.before.clone();
    state.log(&msg, "success");
    let path = dir.join("state.json");
    let staged = stage_save(&path, &serde_json::to_vec_pretty(state)?)?;
    p.tx.execute(&p.raw, &state.theme)?;
    slot.take();
    staged.persist(path).context("The folder was updated, but the backup record could not be saved. Keep the previous folder in KPAU Backups.")?;
    Ok(json!({"message":msg}))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manager::dispatch;

    fn contents(byte: u8) -> Files {
        FILES.iter().map(|&name| (name, vec![byte; 12])).collect()
    }
    fn zip_fixture(last: &str) -> Result<Vec<u8>> {
        let mut z = zip::ZipWriter::new(Cursor::new(Vec::new()));
        for name in FILES.iter().take(FILES.len() - 1) {
            z.start_file(
                format!("{FOLDER}/{name}"),
                zip::write::SimpleFileOptions::default(),
            )?;
            z.write_all(&[1; 12])?;
        }
        z.start_file(last, zip::write::SimpleFileOptions::default())?;
        z.write_all(&[1; 12])?;
        Ok(z.finish()?.into_inner())
    }
    #[test]
    fn only_exact_bundle_members_are_accepted() -> Result<()> {
        let path = format!("{FOLDER}/{}", FILES.last().unwrap());
        assert_eq!(unpack(&zip_fixture(&path)?)?, contents(1));
        for name in [
            "FaviconExtractor/../evil.dll",
            "FaviconExtractor/setup.exe",
            "FaviconExtractor/faviconextractor.dll",
            "FaviconExtractor/other.dll",
            "FaviconExtractor/native/x86/libwebp.dll:stream",
            "FaviconExtractor\\native\\x86\\libwebp.dll",
            "/FaviconExtractor/native/x86/libwebp.dll",
        ] {
            assert!(unpack(&zip_fixture(name)?).is_err(), "{name}");
        }
        assert!(unpack(b"bad zip").is_err());
        Ok(())
    }
    #[test]
    fn reject_duplicate_central_directory_members() -> Result<()> {
        let mut raw = zip_fixture(&format!("{FOLDER}/{}", FILES.last().unwrap()))?;
        let end = raw.len() - 22;
        let start = u32::from_le_bytes(raw[end + 16..end + 20].try_into()?) as usize;
        let next = start
            + 46
            + usize::from(u16::from_le_bytes(raw[start + 28..start + 30].try_into()?))
            + usize::from(u16::from_le_bytes(raw[start + 30..start + 32].try_into()?))
            + usize::from(u16::from_le_bytes(raw[start + 32..start + 34].try_into()?));
        let extra = raw[start..next].to_vec();
        let count = (FILES.len() as u16 + 1).to_le_bytes();
        raw[end + 8..end + 10].copy_from_slice(&count);
        raw[end + 10..end + 12].copy_from_slice(&count);
        raw[end + 12..end + 16]
            .copy_from_slice(&((end - start + extra.len()) as u32).to_le_bytes());
        raw.splice(end..end, extra);
        assert!(zip::ZipArchive::new(Cursor::new(&raw))?.has_duplicate_names());
        assert!(unpack(&raw).is_err());
        Ok(())
    }
    #[test]
    fn refuse_extra_or_missing_local_files() -> Result<()> {
        let d = tempfile::tempdir()?;
        stage(d.path(), &contents(1))?;
        assert_eq!(snapshot(d.path())?, contents(1));
        fs::write(d.path().join("native/local.config"), b"local")?;
        assert!(snapshot(d.path()).is_err());
        fs::remove_file(d.path().join("native/local.config"))?;
        fs::remove_file(d.path().join(MAIN))?;
        assert!(snapshot(d.path()).is_err());
        Ok(())
    }
    #[test]
    fn set_aside_only_keeps_successful_moves() -> Result<()> {
        let root = tempfile::tempdir()?;
        let parent = root.path();
        let source = parent.join("plugin");
        assert!(set_aside(&source, parent, "kpau-old-").is_err());
        assert!(fs::read_dir(parent)?.next().is_none());
        fs::create_dir(&source)?;
        stage(&source, &contents(3))?;
        let saved = set_aside(&source, parent, "kpau-failed-")?;
        assert_eq!(snapshot(&saved)?, contents(3));
        Ok(())
    }

    #[test]
    fn failed_activation_restores_live_folder_and_previous_backup() -> Result<()> {
        let d = tempfile::tempdir()?;
        let root = d.path();
        let live = installed(root);
        let backup = backup_dir(root);
        fs::create_dir_all(&live)?;
        fs::create_dir_all(&backup)?;
        stage(&live, &contents(1))?;
        stage(&backup, &contents(0))?;
        let tx = Transaction {
            root: root.to_owned(),
            tag: "v2.0".into(),
            digest: String::new(),
            before: fingerprint(&contents(1)),
            after: fingerprint(&contents(2)),
            previous: fingerprint(&contents(0)),
        };
        assert!(tx.publish(&root.join("missing-stage")).is_err());
        assert_eq!(snapshot(&live)?, contents(1));
        assert_eq!(snapshot(&backup)?, contents(0));
        let bad = tempfile::tempdir_in(root)?;
        stage(bad.path(), &contents(3))?;
        assert!(tx.publish(bad.path()).is_err());
        assert_eq!(snapshot(&live)?, contents(1));
        assert_eq!(snapshot(&backup)?, contents(0));
        let good = tempfile::tempdir_in(root)?;
        stage(good.path(), &contents(2))?;
        tx.publish(good.path())?;
        assert_eq!(snapshot(&live)?, contents(2));
        assert_eq!(snapshot(&backup)?, contents(1));
        Ok(())
    }

    #[test]
    #[ignore = "Read-only fixture of a previous Favicon Extractor release and GitHub"]
    fn live_bundle() -> Result<()> {
        let source = PathBuf::from(
            std::env::var_os("KPAU_BUNDLE_FIXTURE").context("Set fixture directory")?,
        );
        let d = tempfile::tempdir()?;
        let root = d.path().join("portable");
        let live = installed(&root);
        let old = snapshot(&source)?;
        fs::create_dir_all(&live)?;
        stage(&live, &old)?;
        fs::write(root.join("KeePass.exe"), b"test")?;
        let mut state = State {
            root: root.clone(),
            ..Default::default()
        };
        state.favicon.refresh()?;
        let tag = state.favicon.latest.clone();
        fs::write(d.path().join("state.json"), serde_json::to_vec(&state)?)?;
        let query = json!({"op":"prepareBundle","file":MAIN,"folder":FOLDER,"root":root,"tag":tag});
        let prepared = dispatch(d.path(), &query)?;
        let review = &prepared["review"];
        println!(
            "Review {} -> {}, {} files, changed {}, SHA-256 {}",
            review["current"], review["tag"], review["count"], review["changed"], review["digest"]
        );
        assert_eq!(review["bundle"], true);
        assert_eq!(review["count"], FILES.len());
        assert_eq!(snapshot(&live)?, old);
        let mut request = json!({"op":"installBundle","review":review,"confirmed":false});
        assert!(dispatch(d.path(), &request).is_err());
        request["confirmed"] = json!(true);
        request["review"]["digest"] = json!("altered");
        assert!(dispatch(d.path(), &request).is_err());
        request["review"] = review.clone();
        PENDING.with(|p| {
            p.borrow_mut().as_mut().unwrap().created -= std::time::Duration::from_secs(601)
        });
        assert!(dispatch(d.path(), &request).is_err());
        PENDING.with(|p| {
            let mut p = p.borrow_mut();
            let plan = p.as_mut().unwrap();
            plan.created = Instant::now();
            plan.raw[0] ^= 1;
        });
        assert!(dispatch(d.path(), &request).is_err());
        PENDING.with(|p| p.borrow_mut().as_mut().unwrap().raw[0] ^= 1);
        let changed = live.join("LICENSE");
        fs::write(&changed, b"local changes")?;
        assert!(dispatch(d.path(), &request).is_err());
        fs::write(&changed, &old["LICENSE"])?;
        let new = PENDING.with(|p| unpack(&p.borrow().as_ref().unwrap().raw))?;
        assert_eq!(snapshot(&live)?, old);
        let result = dispatch(d.path(), &request)?;
        assert_eq!(snapshot(&live)?, new);
        assert_eq!(snapshot(&backup_dir(&root))?, old);
        assert_eq!(snapshot(&source)?, old);
        assert!(dispatch(d.path(), &request).is_err());
        assert!(existing(&root, &tag).is_err());
        let items = result["state"]["items"].as_array().unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0]["newer"], false);
        assert_eq!(items[0]["bundle"], true);
        assert_eq!(
            version(items[0]["current"].as_str().unwrap())?,
            version(&tag)?
        );
        println!(
            "Verified temporary installation, previous folder, replay protection and original fixture"
        );
        Ok(())
    }
}
