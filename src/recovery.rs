//! Recovery records stay separate from active update rules.
use crate::{
    manager::{Rule, State, suggestion},
    source::*,
    windows::*,
};
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{fs, path::PathBuf};

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Removed {
    pub root: PathBuf,
    pub file: String,
    pub stamp: u64,
    pub digest: String,
    pub verified: bool,
    pub version: String,
    pub feed: Option<Feed>,
}
impl Removed {
    fn path(&self) -> PathBuf {
        recovery_folder(&self.root).join(format!("{}.{}.disabled", self.file, self.stamp))
    }
    fn source(&self) -> Option<Feed> {
        if let Some(feed) = &self.feed {
            return Some(feed.clone());
        }
        let repo = suggestion(&self.file);
        if repo.is_empty() {
            return None;
        }
        Some(Feed {
            repo: repo.into(),
            asset: self.file.clone(),
            ..Default::default()
        })
    }
    fn available(&self) -> bool {
        let dir = recovery_folder(&self.root);
        plain(&dir).is_ok_and(|m| m.is_dir())
            && plain(&self.path()).is_ok_and(|m| m.is_file() && m.len() <= MAX as u64)
    }
    fn preview(&self, remote: bool) -> Result<(Value, Option<(Feed, Release)>)> {
        if remote {
            let feed = self
                .source()
                .context("No saved download source. Use a local copy or the plugin directory.")?;
            Rule {
                file: self.file.clone(),
                feed: feed.clone(),
                mode: "ask".into(),
                ..Default::default()
            }
            .validate()?;
            let r = resolve(&feed).context(
                "No matching verified download. Try the saved copy or plugin directory.",
            )?;
            let source = if feed.repo.is_empty() {
                r.url.as_str()
            } else {
                &feed.repo
            };
            let preview = json!({"source":source,"version":r.tag,"asset":r.asset,"digest":r.digest,"beta":r.beta});
            Ok((preview, Some((feed, r))))
        } else {
            ensure!(
                self.available(),
                "Recovery file unavailable. Try downloading again."
            );
            let p = self.path();
            let bytes = read(&p)?;
            let digest = hash(&bytes);
            ensure!(
                self.digest.is_empty() || self.digest == digest,
                "Recovery file changed since removal. Try downloading again."
            );
            payload(&bytes, &self.file)?;
            let sig = if self.file.to_ascii_lowercase().ends_with(".dll") {
                signature(&p)
            } else {
                "PLGX package"
            };
            ensure!(
                sig != "Unverified" && (!self.verified || sig == "Verified"),
                "Could not validate the original signature."
            );
            Ok((
                json!({"source":p,"version":self.version,"digest":digest,"legacy":self.digest.is_empty(),"signature":sig}),
                None,
            ))
        }
    }
}

impl State {
    fn candidates(&self) -> Result<Vec<Removed>> {
        check_root(&self.root)?;
        let folder = recovery_folder(&self.root);
        let mut entries: Vec<_> = self
            .removed
            .iter()
            .filter(|x| x.root == self.root && filename(&x.file) && valid_hash(&x.digest))
            .cloned()
            .collect();
        // Older KPAU versions kept the files but no hash or source record.
        if folder.try_exists()? {
            ensure!(plain(&folder)?.is_dir(), "Invalid recovery folder");
            let mut seen: std::collections::HashSet<_> = entries
                .iter()
                .map(|r| (r.file.to_ascii_lowercase(), r.stamp))
                .collect();
            for f in fs::read_dir(&folder)? {
                let f = f?;
                let name = f.file_name();
                let Some((file, t)) = name
                    .to_str()
                    .and_then(|s| s.strip_suffix(".disabled"))
                    .and_then(|s| s.rsplit_once('.'))
                else {
                    continue;
                };
                let Ok(stamp) = t.parse::<u64>() else {
                    continue;
                };
                if !filename(file)
                    || stamp > 253402300799
                    || stamp.to_string() != t
                    || !seen.insert((file.to_ascii_lowercase(), stamp))
                {
                    continue;
                }
                let legacy = Removed {
                    root: self.root.clone(),
                    file: file.into(),
                    stamp,
                    ..Default::default()
                };
                if legacy.available() {
                    entries.push(legacy)
                }
            }
        }
        entries.retain(|x| {
            !self
                .root
                .join("Plugins")
                .join(&x.file)
                .try_exists()
                .unwrap_or(true)
        });
        entries.sort_by_key(|x| std::cmp::Reverse(x.stamp));
        Ok(entries)
    }
    pub fn recovery_list(&self) -> Result<Vec<Value>> {
        if self.root.as_os_str().is_empty() {
            return Ok(vec![]);
        }
        Ok(self.candidates()?.iter().map(|r|json!({"file":r.file,"stamp":r.stamp,"version":r.version,"local":r.available(),"download":r.source().is_some()})).collect())
    }
    pub fn recover(&self, q: &Value, install: bool) -> Result<Value> {
        ensure!(
            q["root"] == json!(self.root),
            "KeePass installation changed. Refresh first."
        );
        let r = self
            .candidates()?
            .into_iter()
            .find(|r| q["file"] == r.file && q["stamp"] == r.stamp)
            .context(
                "This recovery is unavailable or the plugin is already installed. Refresh first.",
            )?;
        let remote = q["download"]
            .as_bool()
            .context("Choose a recovery method")?;
        if install {
            ensure!(
                q["confirmed"] == true && !running()?,
                "Confirm recovery after exiting KeePass, including its tray icon."
            )
        }
        let (preview, release) = r.preview(remote)?;
        if !install {
            return Ok(json!({"review":preview}));
        }
        ensure!(
            q["review"] == preview,
            "The recovery source changed. Review it again."
        );
        let (bytes, origin, version) = if let Some((feed, release)) = release {
            let origin = if feed.repo.is_empty() {
                url::Url::parse(&release.url)?
                    .host_str()
                    .context("Missing host")?
                    .to_owned()
            } else {
                feed.repo.clone()
            };
            (
                download_resolved(&feed, &r.file, &release)?,
                origin,
                release.tag,
            )
        } else {
            let bytes = read(&r.path())?;
            ensure!(hash(&bytes) == preview["digest"], "Recovery file changed");
            (bytes, "KPAU-local-recovery".into(), String::new())
        };
        payload(&bytes, &r.file)?;
        Swap {
            root: self.root.clone(),
            file: r.file.clone(),
            before: PriorFile::Removed {
                verified: r.verified,
            },
            after: hash(&bytes),
            origin,
            version,
            rollback: false,
            stage: PathBuf::new(),
        }
        .execute(&bytes, true, &self.theme)?;
        let verb = if remote {
            "Downloaded and installed"
        } else {
            "Restored"
        };
        Ok(json!({"message":format!("{verb} {}. Tracking is off.",r.file)}))
    }
}
