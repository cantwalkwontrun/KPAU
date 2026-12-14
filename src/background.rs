//! Only the check interval is user-writable. A service result is an advisory,
//! never permission to install. The installer grants no plugin directory access.
use crate::source::{DLL, FLUENT, Release, valid_hash, version};
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};
use winreg::{RegKey, enums::*};

const PREFS: &str = r"SOFTWARE\KPAU\Preferences";
pub const RESULTS: &str = r"SOFTWARE\KPAU\Results";

pub fn clock() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
pub fn interval() -> Option<u32> {
    let h: u32 = RegKey::predef(HKEY_LOCAL_MACHINE)
        .open_subkey(PREFS)
        .ok()?
        .get_value("Hours")
        .ok()?;
    matches!(h, 0 | 1 | 6 | 12 | 24).then_some(h)
}
pub fn configure(h: u32) -> Result<()> {
    ensure!(
        matches!(h, 0 | 1 | 6 | 12 | 24),
        "Invalid background interval"
    );
    RegKey::predef(HKEY_LOCAL_MACHINE)
        .open_subkey_with_flags(PREFS, KEY_SET_VALUE)?
        .set_value("Hours", &h)?;
    ensure!(
        interval() == Some(h),
        "Could not verify background settings"
    );
    Ok(())
}
#[derive(Serialize, Deserialize, Default, Clone)]
pub struct Report {
    pub at: u64,
    pub release: Option<Release>,
}
impl Report {
    pub fn confirms(&self, expected: &Release, now: u64) -> bool {
        self.at != 0
            && now.checked_sub(self.at).is_some_and(|age| age <= 3600)
            && valid(expected)
            && self.release.as_ref() == Some(expected)
    }
    pub fn load() -> Option<Self> {
        let data: String = RegKey::predef(HKEY_LOCAL_MACHINE)
            .open_subkey(RESULTS)
            .ok()?
            .get_value("Report")
            .ok()?;
        if data.len() > 65536 {
            return None;
        }
        let result: Self = serde_json::from_str(&data).ok()?;
        (result.at > 0 && result.at <= clock() && result.release.as_ref().is_none_or(valid))
            .then_some(result)
    }
}
pub fn valid(r: &Release) -> bool {
    !r.beta
        && r.asset == DLL
        && version(&r.tag).is_ok()
        && valid_hash(&r.digest)
        && r.url
            == format!(
                "https://github.com/{FLUENT}/releases/download/{}/{DLL}",
                r.tag
            )
}
pub fn healthy() -> bool {
    let last: Option<u64> = RegKey::predef(HKEY_LOCAL_MACHINE)
        .open_subkey(RESULTS)
        .ok()
        .and_then(|k| k.get_value("Heartbeat").ok());
    last.is_some_and(|t| t > 0 && clock().checked_sub(t).is_some_and(|age| age < 100))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fixed_source_only() {
        let mut r = Release {
            tag: "v1.66".into(),
            url: format!("https://github.com/{FLUENT}/releases/download/v1.66/{DLL}"),
            asset: DLL.into(),
            digest: "0".repeat(64),
            ..Default::default()
        };
        assert!(valid(&r));
        let report = Report {
            at: 100,
            release: Some(r.clone()),
        };
        assert!(report.confirms(&r, 3700));
        assert!(!report.confirms(&r, 3701));
        assert!(!report.confirms(&r, 99));
        let mut changed = r.clone();
        changed.digest = "a".repeat(64);
        assert!(!report.confirms(&changed, 101));
        changed = r.clone();
        changed.url.push_str(".exe");
        assert!(!report.confirms(&changed, 101));
        r.beta = true;
        assert!(!valid(&r));
        r.beta = false;
        r.url.push_str(".zip");
        assert!(!valid(&r));
    }
}
