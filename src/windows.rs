#[path = "dialogs.rs"]
pub mod dialogs;
use crate::source::*;
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use std::{
    env, fs,
    io::Write,
    os::windows::{ffi::OsStrExt, fs::MetadataExt, process::CommandExt},
    path::{Path, PathBuf},
    process::Command,
    ptr,
};
use windows_sys::Win32::{
    Foundation::*, Security::WinTrust::*, Storage::FileSystem::*, System::Threading::*,
    UI::Shell::*,
};

fn wide(s: impl AsRef<std::ffi::OsStr>) -> Vec<u16> {
    s.as_ref().encode_wide().chain([0]).collect()
}
pub fn file_version(path: &Path) -> String {
    let name = wide(path);
    // Version resources are read as data. No plugin is loaded for execution.
    unsafe {
        let n = GetFileVersionInfoSizeW(name.as_ptr(), &mut 0);
        if n == 0 || n > 4_000_000 {
            return String::new();
        }
        let mut data = vec![0u32; (n as usize).div_ceil(4)];
        let mut info = ptr::null_mut();
        let mut size = 0;
        if GetFileVersionInfoW(name.as_ptr(), 0, n, data.as_mut_ptr().cast()) == 0
            || VerQueryValueW(
                data.as_ptr().cast(),
                wide("\\").as_ptr(),
                &mut info,
                &mut size,
            ) == 0
            || size < size_of::<VS_FIXEDFILEINFO>() as u32
            || info.is_null()
        {
            return String::new();
        }
        let start = data.as_ptr() as usize;
        let end = start + data.len() * 4;
        if (info as usize) < start
            || (info as usize) > end.saturating_sub(size_of::<VS_FIXEDFILEINFO>())
        {
            return String::new();
        }
        let v = ptr::read_unaligned(info.cast::<VS_FIXEDFILEINFO>());
        let mut parts = vec![
            v.dwFileVersionMS >> 16,
            v.dwFileVersionMS & 65535,
            v.dwFileVersionLS >> 16,
            v.dwFileVersionLS & 65535,
        ];
        while parts.len() > 2 && parts.last() == Some(&0) {
            parts.pop();
        }
        parts
            .iter()
            .map(u32::to_string)
            .collect::<Vec<_>>()
            .join(".")
    }
}
pub fn signature(path: &Path) -> &'static str {
    let p = wide(path);
    let mut file = WINTRUST_FILE_INFO {
        cbStruct: size_of::<WINTRUST_FILE_INFO>() as _,
        pcwszFilePath: p.as_ptr(),
        ..Default::default()
    };
    let mut trust = WINTRUST_DATA {
        cbStruct: size_of::<WINTRUST_DATA>() as _,
        dwUIChoice: WTD_UI_NONE,
        dwUnionChoice: WTD_CHOICE_FILE,
        Anonymous: WINTRUST_DATA_0 { pFile: &mut file },
        dwProvFlags: WTD_CACHE_ONLY_URL_RETRIEVAL | WTD_DISABLE_MD2_MD4,
        ..Default::default()
    };
    // Input buffers stay alive for the synchronous WinTrust call.
    let mut action = WINTRUST_ACTION_GENERIC_VERIFY_V2;
    let status = unsafe {
        WinVerifyTrust(
            ptr::null_mut(),
            &mut action,
            (&mut trust as *mut WINTRUST_DATA).cast(),
        )
    };
    match status as u32 {
        0 => "Verified",
        0x800b0100 => "Unsigned",
        _ => "Unverified",
    }
}

fn programs() -> impl Iterator<Item = PathBuf> {
    [FOLDERID_ProgramFiles, FOLDERID_ProgramFilesX86]
        .into_iter()
        .filter_map(|id| {
            use std::os::windows::ffi::OsStringExt;
            let mut raw = ptr::null_mut();
            // Ask Windows for machine paths even if the caller modified the environment.
            unsafe {
                let result = SHGetKnownFolderPath(&id, 0, ptr::null_mut(), &mut raw);
                let path = (result >= 0 && !raw.is_null()).then(|| {
                    let mut len = 0;
                    while *raw.add(len) != 0 {
                        len += 1
                    }
                    std::ffi::OsString::from_wide(std::slice::from_raw_parts(raw, len))
                });
                // Windows can return an allocation even on failure. Null is safe to free.
                windows_sys::Win32::System::Com::CoTaskMemFree(raw.cast());
                path.map(PathBuf::from)
            }
        })
}
pub fn discover() -> Option<PathBuf> {
    let mut roots: Vec<_> = programs()
        .flat_map(|p| {
            [
                p.join("KeePass Password Safe 2"),
                p.join("KeePass"),
                p.join("KeePass 2"),
            ]
        })
        .collect();
    if let Ok(p) = env::current_exe()
        && let Some(d) = p.parent()
    {
        roots.push(d.into());
    }
    if let Some(local) = env::var_os("LOCALAPPDATA") {
        roots.push(PathBuf::from(local).join("Programs/KeePass"))
    }
    roots.into_iter().find(|d| check_root(d).is_ok())
}
pub(crate) fn plain(p: &Path) -> Result<fs::Metadata> {
    let m = fs::symlink_metadata(p)?;
    ensure!(
        m.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT == 0,
        "Links or junctions are unsupported"
    );
    Ok(m)
}
pub fn check_root(p: &Path) -> Result<()> {
    let s = p.to_string_lossy();
    ensure!(
        p.is_absolute()
            && s.as_bytes().get(1) == Some(&b':')
            && !s[2..].contains(':')
            && !s
                .split(['\\', '/'])
                .any(|c| c == ".." || c.ends_with(['.', ' '])),
        "Choose a local KeePass installation"
    );
    for dir in p.ancestors() {
        ensure!(plain(dir)?.is_dir(), "Invalid directory")
    }
    ensure!(
        plain(&p.join("KeePass.exe"))
            .context("Choose the folder containing KeePass.exe")?
            .is_file()
            && plain(&p.join("Plugins"))?.is_dir(),
        "Plugins folder not found"
    );
    Ok(())
}
pub fn target(root: &Path, file: &str) -> Result<PathBuf> {
    check_root(root)?;
    ensure!(filename(file), "Invalid plugin filename");
    let p = root.join("Plugins").join(file);
    let meta = plain(&p).context("Existing plugin file not found")?;
    ensure!(
        meta.is_file() && meta.len() <= MAX as u64,
        "Invalid plugin size"
    );
    Ok(p)
}
pub fn backup(p: &Path) -> PathBuf {
    let mut n = p.as_os_str().to_owned();
    n.push(".kau-backup");
    n.into()
}
pub fn read(p: &Path) -> Result<Vec<u8>> {
    let m = plain(p)?;
    ensure!(m.is_file() && m.len() <= MAX as u64, "Invalid file");
    Ok(fs::read(p)?)
}
fn is_keepass_exe(name: &[u16]) -> bool {
    const EXE: &[u8] = b"keepass.exe";
    name.get(EXE.len()) == Some(&0)
        && name.iter().zip(EXE).all(|(&unit, expected)| {
            u8::try_from(unit).is_ok_and(|byte| byte.eq_ignore_ascii_case(expected))
        })
}
#[test]
fn matches_only_complete_keepass_process_names() {
    assert!(is_keepass_exe(&wide("KeePass.exe")));
    assert!(is_keepass_exe(&wide("KEEPASS.EXE\0unused")));
    for other in [
        "",
        "KeePass",
        "KeePass.exe.bak",
        "KeePassX.exe",
        "ūeePass.exe",
    ] {
        assert!(!is_keepass_exe(&wide(other)));
    }
    assert!(!is_keepass_exe(&wide("keepass.exe")[..11]));
}
#[cfg(test)]
pub fn running() -> Result<bool> {
    Ok(false)
}
#[cfg(not(test))]
pub fn running() -> Result<bool> {
    use windows_sys::Win32::System::Diagnostics::ToolHelp::*;
    // Enumerate process names only. Never access KeePass memory, handles or databases.
    unsafe {
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snap == INVALID_HANDLE_VALUE {
            anyhow::bail!("Cannot check if KeePass is running")
        }
        let mut item = PROCESSENTRY32W {
            dwSize: size_of::<PROCESSENTRY32W>() as _,
            ..Default::default()
        };
        let mut ok = Process32FirstW(snap, &mut item);
        let mut found = false;
        while ok != 0 {
            if is_keepass_exe(&item.szExeFile) {
                found = true;
                break;
            }
            ok = Process32NextW(snap, &mut item);
        }
        let end = GetLastError();
        CloseHandle(snap);
        ensure!(found || end == ERROR_NO_MORE_FILES, "Process scan failed");
        Ok(found)
    }
}
// Never execute a path supplied by a web message or an arbitrary portable copy.
// KeePass handles its own save prompts, including windows hidden in the tray.
pub fn supports_exit(root: &Path) -> bool {
    let exe = root.join("KeePass.exe");
    protected(root)
        && check_root(root).is_ok()
        && signature(&exe) == "Verified"
        && version(&file_version(&exe)).is_ok_and(|v| v[0] == 2)
}
pub fn request_exit(root: &Path) -> Result<()> {
    ensure!(
        supports_exit(root),
        "Exit KeePass manually, including the tray icon."
    );
    if running()? {
        let mut child = Command::new(root.join("KeePass.exe"))
            .current_dir(root)
            .arg("--exit-all")
            .spawn()
            .context("Could not send an exit request to KeePass")?;
        // Do not block the UI on a save prompt or terminate another process.
        std::thread::spawn(move || {
            let _ = child.wait();
        });
    }
    Ok(())
}

pub fn plugins_folder(root: &Path) -> Result<PathBuf> {
    check_root(root)?;
    Ok(root.join("Plugins"))
}
pub fn open_plugins(root: &Path) -> Result<()> {
    shell_open(&wide(plugins_folder(root)?), "the Plugins folder")
}
pub fn open_website(url: &str) -> Result<()> {
    ensure!(
        url.starts_with("https://github.com/")
            || url.starts_with("https://keepass.info/plugins.html"),
        "Unsupported website"
    );
    shell_open(&wide(url), "the plugin website")
}
fn shell_open(dir: &[u16], what: &str) -> Result<()> {
    let result = unsafe {
        ShellExecuteW(
            ptr::null_mut(),
            wide("open").as_ptr(),
            dir.as_ptr(),
            ptr::null(),
            ptr::null(),
            1,
        )
    };
    ensure!(result as isize > 32, "Windows could not open {what}.");
    Ok(())
}

pub fn stage_save(path: &Path, bytes: &[u8]) -> Result<tempfile::NamedTempFile> {
    let mut f = tempfile::NamedTempFile::new_in(path.parent().context("Missing directory")?)?;
    f.write_all(bytes)?;
    f.as_file().sync_all()?;
    Ok(f)
}
pub fn save(path: &Path, bytes: &[u8]) -> Result<()> {
    stage_save(path, bytes)?.persist(path)?;
    Ok(())
}
// A directory access check for UI hints. Do not create test files during a scan.
pub fn plugin_access(root: &Path) -> Option<bool> {
    if root.as_os_str().is_empty() || check_root(root).is_err() {
        return None;
    }
    use std::os::windows::fs::OpenOptionsExt;
    match fs::OpenOptions::new()
        .access_mode(FILE_ADD_FILE)
        .custom_flags(FILE_FLAG_BACKUP_SEMANTICS)
        .open(root.join("Plugins"))
    {
        Ok(_) => Some(true),
        Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied => Some(false),
        Err(_) => None,
    }
}
pub fn can_write(root: &Path) -> bool {
    tempfile::NamedTempFile::new_in(root.join("Plugins")).is_ok()
}
#[derive(Serialize, Deserialize)]
pub enum PriorFile {
    Installed(String),
    Removed { verified: bool },
    New,
}
#[derive(Serialize, Deserialize)]
pub struct Swap {
    pub root: PathBuf,
    pub file: String,
    pub before: PriorFile,
    pub after: String,
    pub origin: String,
    pub version: String,
    pub rollback: bool,
    pub stage: PathBuf,
}
impl Swap {
    fn creating(&self) -> bool {
        matches!(self.before, PriorFile::Removed { .. } | PriorFile::New)
    }
    fn destination(&self) -> Result<PathBuf> {
        if !self.creating() {
            return target(&self.root, &self.file);
        }
        check_root(&self.root)?;
        ensure!(filename(&self.file), "Invalid plugin filename");
        ensure!(!self.rollback, "Cannot roll back a missing file");
        let dest = self.root.join("Plugins").join(&self.file);
        ensure!(
            !dest.try_exists()?,
            "This plugin is already installed. Rescan the folder."
        );
        Ok(dest)
    }
    pub fn apply(&self, data: &[u8]) -> Result<()> {
        let dest = self.destination()?;
        ensure!(hash(data) == self.after, "Download changed since approval");
        payload(data, &self.file)?;
        let bak = backup(&dest);
        let old = if let PriorFile::Installed(before) = &self.before {
            let old = read(&dest)?;
            ensure!(
                hash(&old) == *before,
                "Installed file changed. Refresh before retrying."
            );
            if bak.try_exists()? {
                ensure!(plain(&bak)?.is_file(), "Invalid backup location")
            }
            if self.rollback {
                ensure!(hash(&read(&bak)?) == self.after, "Backup has changed")
            }
            Some((old, before))
        } else {
            None
        };
        let dir = dest.parent().unwrap();
        let mut tmp = tempfile::Builder::new()
            .suffix(".kau-stage")
            .tempfile_in(dir)?;
        tmp.write_all(data)?;
        tmp.as_file().sync_all()?;
        let tmp = tmp.into_temp_path();
        if self.file.to_ascii_lowercase().ends_with(".dll") {
            let sig = signature(&tmp);
            let require_verified = match self.before {
                PriorFile::Installed(_) => signature(&dest) == "Verified",
                PriorFile::Removed { verified } => verified,
                PriorFile::New => false,
            };
            ensure!(
                sig != "Unverified" && (!require_verified || sig == "Verified"),
                "Invalid signature or loss of an existing signature"
            );
            let new = file_version(&tmp);
            if self.file.eq_ignore_ascii_case(DLL) && !self.rollback {
                ensure!(!new.is_empty(), "Expected Fluent Theme version metadata")
            }
            if !self.rollback
                && !new.is_empty()
                && let Ok(n) = version(&self.version)
            {
                ensure!(
                    version(&new)? == n,
                    "DLL metadata {new} differs from release {}",
                    self.version
                )
            }
        }
        ensure!(!running()?, "Exit KeePass first, including the tray icon.");
        let Some((old, before)) = old else {
            ensure!(hash(&read(&tmp)?) == self.after, "Staged file changed");
            self.destination()?;
            tmp.persist_noclobber(&dest)
                .context("Could not install plugin without overwriting a file")?;
            ensure!(
                hash(&read(&dest)?) == self.after,
                "Installation verification failed"
            );
            return Ok(());
        };
        ensure!(
            hash(&read(&dest)?) == *before,
            "Plugin changed during download"
        );
        let backup_stage = if self.rollback {
            None
        } else {
            let mut stage = tempfile::Builder::new()
                .suffix(".kau-backup")
                .tempfile_in(dir)?;
            stage.write_all(&old)?;
            stage.as_file().sync_all()?;
            Some(stage.into_temp_path())
        };
        ensure!(hash(&read(&tmp)?) == self.after, "Staged file changed");
        ensure!(
            hash(&read(&dest)?) == *before,
            "Plugin changed while backing it up"
        );
        ensure!(!running()?, "KeePass started. Try again after closing it.");
        tmp.persist(&dest)
            .context("Could not replace the plugin. Check folder permissions and file locks.")?;
        if let Some(stage) = backup_stage {
            // Publish the new restore point only after the plugin swap succeeded.
            if let Err(err) = stage.persist(&bak) {
                let recovery = err
                    .path
                    .keep()
                    .map_err(|e| anyhow::anyhow!("Cannot preserve backup: {e}"))?;
                if read(&dest).is_ok_and(|current| hash(&current) == self.after)
                    && fs::rename(&recovery, &dest).is_ok()
                {
                    anyhow::bail!("Cannot replace backup. The original plugin was restored.")
                }
                anyhow::bail!(
                    "Backup locked. Recover the previous file from {}",
                    recovery.display()
                )
            }
        }
        ensure!(
            hash(&read(&dest)?) == self.after,
            "Post-install verification failed"
        );
        Ok(())
    }
    pub fn execute(&mut self, data: &[u8], interactive: bool, theme: &str) -> Result<()> {
        ensure!(
            interactive || !self.creating(),
            "Installation requires confirmation"
        );
        if can_write(&self.root) {
            return self.apply(data);
        }
        ensure!(
            interactive,
            "Administrator approval needed. Open KPAU and choose Update."
        );
        ensure!(
            protected(&self.root),
            "Protected custom directory. Use the KeePass installer folder or a writable portable copy."
        );
        let mut stage = tempfile::Builder::new().suffix(".kau").tempfile()?;
        stage.write_all(data)?;
        stage.as_file().sync_all()?;
        let stage = stage.into_temp_path();
        self.stage = stage.to_path_buf();
        elevate("--approve", self, theme)?;
        ensure!(
            hash(&read(&target(&self.root, &self.file)?)?) == self.after,
            "Could not confirm installation"
        );
        Ok(())
    }
}
pub(crate) fn elevate(option: &str, request: &impl Serialize, theme: &str) -> Result<()> {
    use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
    use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
    let params = wide(format!(
        "{option} {} {}",
        URL_SAFE_NO_PAD.encode(serde_json::to_vec(request)?),
        dialogs::mode(theme)
    ));
    let exe = wide(env::current_exe()?);
    let verb = wide("runas");
    let mut se = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as _,
        lpFile: exe.as_ptr(),
        lpParameters: params.as_ptr(),
        lpVerb: verb.as_ptr(),
        fMask: SEE_MASK_NOCLOSEPROCESS | SEE_MASK_NOASYNC,
        nShow: 1,
        ..Default::default()
    };
    // Only this explicitly requested transaction is elevated. No persistent privileged job.
    unsafe {
        if ShellExecuteExW(&mut se) == 0 {
            let error = std::io::Error::last_os_error();
            ensure!(
                error.raw_os_error() != Some(ERROR_CANCELLED as i32),
                "Windows approval cancelled"
            );
            return Err(error).context("Could not launch the protected operation");
        }
        ensure!(
            !se.hProcess.is_null(),
            "Windows did not return a process handle"
        );
        // SEE_MASK_NOCLOSEPROCESS transfers ownership of the process handle to us.
        let process = OwnedHandle::from_raw_handle(se.hProcess);
        if WaitForSingleObject(process.as_raw_handle(), INFINITE) != WAIT_OBJECT_0 {
            return Err(std::io::Error::last_os_error())
                .context("Could not wait for the protected operation");
        }
        let mut code = 0;
        if GetExitCodeProcess(process.as_raw_handle(), &mut code) == 0 {
            return Err(std::io::Error::last_os_error())
                .context("Could not read the protected operation result");
        }
        ensure!(code != 2, "Cancelled. No changes were made.");
        ensure!(code == 0, "The protected operation failed");
    }
    Ok(())
}

pub fn recovery_folder(root: &Path) -> PathBuf {
    root.join("KPAU Removed Plugins")
}
#[derive(Serialize, Deserialize)]
struct Removal {
    root: PathBuf,
    file: String,
    before: String,
    stamp: u64,
}
impl Removal {
    fn source(&self) -> Result<PathBuf> {
        let path = target(&self.root, &self.file)?;
        ensure!(
            valid_hash(&self.before) && hash(&read(&path)?) == self.before,
            "The plugin changed. Rescan the folder first."
        );
        ensure!(
            !running()?,
            "Exit KeePass, including its tray icon, then choose Remove plugin again."
        );
        Ok(path)
    }
    fn folder(&self) -> PathBuf {
        recovery_folder(&self.root)
    }
    fn destination(&self) -> PathBuf {
        self.folder()
            .join(format!("{}.{}.disabled", self.file, self.stamp))
    }
    fn apply(&self) -> Result<()> {
        let src = self.source()?;
        let dir = self.folder();
        if !dir.try_exists()? {
            fs::create_dir(&dir)?;
        }
        ensure!(plain(&dir)?.is_dir(), "Invalid recovery folder");
        // No replacement and no cross-volume copy. Leave previous removals intact.
        if unsafe { MoveFileExW(wide(&src).as_ptr(), wide(self.destination()).as_ptr(), 0) } == 0 {
            return Err(std::io::Error::last_os_error())
                .context("Could not move the plugin to the recovery folder");
        }
        Ok(())
    }
}
pub fn remove_plugin(
    root: &Path,
    file: &str,
    before: &str,
    stamp: u64,
    theme: &str,
) -> Result<PathBuf> {
    let removal = Removal {
        root: root.into(),
        file: file.into(),
        before: before.into(),
        stamp,
    };
    if protected(root) && !can_write(root) {
        removal.source()?;
        elevate("--remove-plugin", &removal, theme)?;
    } else {
        removal.apply()?;
    }
    let dest = removal.destination();
    ensure!(
        plain(&removal.folder())?.is_dir() && hash(&read(&dest)?) == before,
        "Check the recovery file at {}",
        dest.display()
    );
    Ok(dest)
}
pub fn approve_removal(arg: &str, theme: &str) -> Result<()> {
    use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
    let removal: Removal = serde_json::from_slice(&URL_SAFE_NO_PAD.decode(arg)?)?;
    ensure!(protected(&removal.root), "Unsupported installation");
    let src = removal.source()?;
    dialogs::confirm(
        theme,
        dialogs::Action::Remove,
        &[
            ("Plugin", &src.display().to_string()),
            ("Move to", &removal.destination().display().to_string()),
            ("SHA-256", &removal.before),
        ],
    )?;
    removal.apply()
}
pub(crate) fn protected(root: &Path) -> bool {
    programs().any(|p| root.parent().is_some_and(|d| d == p))
        && root
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| matches!(n, "KeePass Password Safe 2" | "KeePass" | "KeePass 2"))
}
pub fn approve(arg: &str, theme: &str) -> Result<()> {
    use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
    let s: Swap = serde_json::from_slice(&URL_SAFE_NO_PAD.decode(arg)?)?;
    ensure!(
        protected(&s.root)
            && s.stage.is_absolute()
            && s.stage.to_string_lossy().as_bytes().get(1) == Some(&b':')
            && s.stage.extension().is_some_and(|v| v == "kau")
            && valid_hash(&s.after)
            && s.origin.len() < 200
            && s.origin.bytes().all(|c| c.is_ascii_graphic()),
        "Unsupported transaction"
    );
    let p = s.destination()?;
    use dialogs::Action;
    let action = match s.before {
        PriorFile::New => Action::Install,
        PriorFile::Removed { .. } => Action::Restore,
        PriorFile::Installed(_) if s.rollback => Action::Rollback,
        PriorFile::Installed(_) => Action::Update,
    };
    dialogs::confirm(
        theme,
        action,
        &[
            ("Destination", &p.display().to_string()),
            ("Source", &s.origin),
            ("SHA-256", &s.after),
        ],
    )?;
    for dir in s.stage.ancestors().skip(1) {
        ensure!(plain(dir)?.is_dir(), "Unsafe staging directory")
    }
    let data = read(&s.stage)?;
    s.apply(&data)
}
pub fn task_name() -> Result<String> {
    let user = env::var("USERNAME")?;
    ensure!(
        user.chars()
            .all(|c| c.is_alphanumeric() || " ._-".contains(c)),
        "Unsupported account name"
    );
    Ok(format!("KeeAutoUpdate - {user}"))
}
pub fn change_existing_schedule(previous: u32, hours: u32) -> Result<()> {
    ensure!(
        crate::scheduler::status(previous) == "ready",
        "The Windows schedule changed. Refresh KPAU."
    );
    ensure!([0, 1, 6, 12, 24].contains(&hours), "Unsupported schedule");
    let task = task_name()?;
    let mut cmd = Command::new(
        env::var("SystemRoot")
            .map(PathBuf::from)?
            .join("System32/schtasks.exe"),
    );
    if hours == 0 {
        cmd.args(["/Delete", "/TN", &task, "/F"]);
    } else {
        let exe = env::current_exe()?;
        cmd.args([
            "/Create",
            "/SC",
            "HOURLY",
            "/MO",
            &hours.to_string(),
            "/TN",
            &task,
            "/TR",
            &format!("\"{}\" --scheduled", exe.display()),
            "/IT",
            "/RL",
            "LIMITED",
            "/F",
        ]);
    }
    let o = cmd.creation_flags(0x08000000).output()?;
    ensure!(
        o.status.success(),
        "Windows Task Scheduler: {}",
        String::from_utf8_lossy(&o.stderr)
    );
    Ok(())
}
pub fn accent() -> String {
    let reg = winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER);
    if let Ok(key) = reg.open_subkey("Software\\Microsoft\\Windows\\DWM")
        && let Ok(v) = key.get_value::<u32, _>("AccentColor")
    {
        return format!(
            "#{:02x}{:02x}{:02x}",
            v & 255,
            (v >> 8) & 255,
            (v >> 16) & 255
        );
    }
    "#0067c0".into()
}
