//! Check signed desktop releases without installing until the user confirms.
use crate::{
    source::*,
    windows::{file_version, read},
};
use anyhow::{Context, Result, ensure};
use base64::{Engine, engine::general_purpose::STANDARD};
use ring::signature::{ED25519, UnparsedPublicKey};
use serde::{Deserialize, Serialize};
use std::{fs, io::Write, path::Path};
use url::Url;
const KEY: &[u8; 32] = include_bytes!("release.pub");

#[derive(Deserialize)]
struct Manifest {
    version: String,
    sha256: String,
    signature: String,
    #[serde(default)]
    notes: String,
    #[serde(default)]
    notes_signature: String,
}

// Only verified release information crosses into the review dialog. Confirmation
// is tied to the selected source, exact build and notes that were displayed.
#[derive(Serialize)]
pub struct Offer {
    pub version: String,
    notes: String,
    review: String,
}
impl Manifest {
    fn newer(&self, key: &[u8], current: &str) -> Result<bool> {
        ensure!(valid_hash(&self.sha256), "Invalid KPAU checksum");
        let msg = format!("KPAU-win64-v1\n{}\n{}\n", self.version, self.sha256);
        UnparsedPublicKey::new(&ED25519, key)
            .verify(msg.as_bytes(), &STANDARD.decode(&self.signature)?)
            .map_err(|_| anyhow::anyhow!("Invalid KPAU release signature"))?;
        if !self.notes.is_empty() || !self.notes_signature.is_empty() {
            let notes = format!(
                "KPAU-notes-v1\n{}\n{}\n{}",
                self.version, self.sha256, self.notes
            );
            UnparsedPublicKey::new(&ED25519, key)
                .verify(notes.as_bytes(), &STANDARD.decode(&self.notes_signature)?)
                .map_err(|_| anyhow::anyhow!("Invalid KPAU release notes signature"))?;
        }
        Ok(version(&self.version)? > version(current)?)
    }
    fn review(&self, feed: &str) -> String {
        hash(format!("{feed}\0{}\0{}\0{}", self.version, self.sha256, self.notes).as_bytes())
    }
    fn install(&self, exe: &Path, bytes: &[u8]) -> Result<()> {
        ensure!(
            hash(bytes) == self.sha256 && bytes.starts_with(b"MZ"),
            "KPAU download failed verification"
        );
        let dir = exe.parent().context("KPAU folder unavailable")?;
        let mut tmp = tempfile::Builder::new()
            .suffix(".kau-stage")
            .tempfile_in(dir)?;
        tmp.write_all(bytes)?;
        tmp.as_file().sync_all()?;
        let tmp = tmp.into_temp_path();
        ensure!(
            version(&file_version(&tmp))? == version(&self.version)?
                && hash(&read(&tmp)?) == self.sha256,
            "KPAU version or digest mismatch"
        );
        ensure!(
            version(&file_version(exe))? < version(&self.version)?,
            "KPAU already updated on disk"
        );
        let backup = dir.join("KPAU.previous.exe");
        fs::rename(exe, &backup).context("Cannot move KPAU. Run from a writable folder.")?;
        if let Err(e) = tmp.persist_noclobber(exe) {
            if !exe.try_exists()? {
                fs::rename(&backup, exe)
                    .context("Restore KPAU.previous.exe to KPAU.exe before reopening")?;
            }
            anyhow::bail!("Could not install KPAU. Previous copy retained. {e}");
        }
        Ok(())
    }
}
pub fn validate(feed: &str) -> Result<()> {
    if !feed.is_empty() {
        let u = Url::parse(feed)?;
        ensure!(
            feed.len() <= 512 && allowed(&u) && u.query().is_none() && u.path().ends_with('/'),
            "Use a public HTTPS folder URL ending in /"
        );
    }
    Ok(())
}
struct Source<'a> {
    feed: &'a str,
    exe: std::path::PathBuf,
}

impl<'a> Source<'a> {
    fn new(feed: &'a str) -> Result<Self> {
        validate(feed)?;
        let exe = std::env::current_exe()?;
        ensure!(
            exe.file_name()
                .is_some_and(|n| n.eq_ignore_ascii_case("KPAU.exe")),
            "Keep the application named KPAU.exe"
        );
        Ok(Self { feed, exe })
    }

    fn get(&self, name: &str, max: usize) -> Result<Vec<u8>> {
        if self.feed.is_empty() {
            let p = self.exe.with_file_name("Updates").join(name);
            ensure!(
                fs::metadata(&p)?.len() <= max as u64,
                "KPAU release file too large"
            );
            read(&p)
        } else {
            fetch(Url::parse(self.feed)?.join(name)?.as_ref(), false, max)
        }
    }

    fn latest(&self, key: &[u8], current: &str) -> Result<Option<Manifest>> {
        if self.feed.is_empty()
            && !self
                .exe
                .with_file_name("Updates")
                .join("KPAU.json")
                .try_exists()?
        {
            return Ok(None);
        }
        let manifest: Manifest = serde_json::from_slice(&self.get("KPAU.json", 4096)?)?;
        Ok(manifest.newer(key, current)?.then_some(manifest))
    }

    fn install(&self, key: &[u8], current: &str, review: &str) -> Result<Manifest> {
        ensure!(
            valid_hash(review),
            "Review the KPAU update before installing."
        );
        let manifest = self
            .latest(key, current)?
            .context("Update no longer available. Check again.")?;
        ensure!(
            manifest.review(self.feed) == review,
            "The release changed. Check again to review the new version."
        );
        manifest.install(&self.exe, &self.get("KPAU.exe", MAX)?)?;
        Ok(manifest)
    }
}

pub fn check(feed: &str) -> Result<Option<Offer>> {
    Ok(Source::new(feed)?
        .latest(KEY, env!("CARGO_PKG_VERSION"))?
        .map(|m| Offer {
            review: m.review(feed),
            version: m.version,
            notes: m.notes,
        }))
}

pub fn install(feed: &str, review: &str) -> Result<(String, String)> {
    let m = Source::new(feed)?.install(KEY, env!("CARGO_PKG_VERSION"), review)?;
    Ok((m.version, m.sha256))
}

pub fn restart(digest: &str) -> Result<()> {
    use std::os::windows::fs::OpenOptionsExt;
    let exe = std::env::current_exe()?;
    // Prevent replacement between the final content check and CreateProcess.
    let file = fs::File::options()
        .read(true)
        .share_mode(windows_sys::Win32::Storage::FileSystem::FILE_SHARE_READ)
        .open(&exe)?;
    ensure!(
        hash(&read_limit(&file, MAX)?) == digest,
        "The installed file changed. Check KPAU.exe before reopening it."
    );
    std::process::Command::new(&exe)
        .spawn()
        .context("KPAU was updated. Reopen it from your shortcut.")?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use ring::{
        rand::SystemRandom,
        signature::{Ed25519KeyPair, KeyPair},
    };
    #[test]
    fn review_is_bound_to_signed_notes_source_and_binary() -> Result<()> {
        let key = Ed25519KeyPair::from_pkcs8(
            Ed25519KeyPair::generate_pkcs8(&SystemRandom::new())
                .unwrap()
                .as_ref(),
        )
        .unwrap();
        let pubkey = key.public_key().as_ref();
        let dir = tempfile::tempdir()?;
        let source = Source {
            feed: "",
            exe: dir.path().join("KPAU.exe"),
        };
        let updates = dir.path().join("Updates");
        fs::create_dir(&updates)?;
        fs::write(&source.exe, b"original")?;
        assert!(source.latest(pubkey, "1.0")?.is_none());
        let digest = hash(b"new build");
        let signed = |msg: String| STANDARD.encode(key.sign(msg.as_bytes()).as_ref());
        let mut metadata = serde_json::json!({
            "version":"1.1","sha256":digest,
            "signature": signed(format!("KPAU-win64-v1\n1.1\n{digest}\n")),
            "notes":"New feature",
            "notes_signature":signed(format!("KPAU-notes-v1\n1.1\n{digest}\nNew feature"))
        });
        let manifest = updates.join("KPAU.json");
        fs::write(&manifest, serde_json::to_vec(&metadata)?)?;
        let offer = source.latest(pubkey, "1.0")?.unwrap();
        let review = offer.review("");
        assert_ne!(review, offer.review("https://example.org/releases/"));
        assert!(source.latest(pubkey, "1.1")?.is_none());
        assert!(source.install(pubkey, "1.0", "").is_err());
        metadata["notes"] = "Changed notes".into();
        fs::write(&manifest, serde_json::to_vec(&metadata)?)?;
        assert!(source.latest(pubkey, "1.0").is_err());
        metadata["notes_signature"] =
            signed(format!("KPAU-notes-v1\n1.1\n{digest}\nChanged notes")).into();
        fs::write(&manifest, serde_json::to_vec(&metadata)?)?;
        assert!(
            source
                .install(pubkey, "1.0", &review)
                .err()
                .unwrap()
                .to_string()
                .contains("release changed")
        );
        let latest = source.latest(pubkey, "1.0")?.unwrap();
        fs::write(updates.join("KPAU.exe"), b"MZunexpected")?;
        assert!(source.install(pubkey, "1.0", &latest.review("")).is_err());
        assert_eq!(fs::read(&source.exe)?, b"original");
        assert!(!dir.path().join("KPAU.previous.exe").exists());
        Ok(())
    }

    #[test]
    fn signed_newer_releases_only() -> Result<()> {
        let key = Ed25519KeyPair::from_pkcs8(
            Ed25519KeyPair::generate_pkcs8(&SystemRandom::new())
                .unwrap()
                .as_ref(),
        )
        .unwrap();
        let pubkey = key.public_key().as_ref();
        let digest = hash(b"payload");
        let sig = key.sign(format!("KPAU-win64-v1\n1.2.3\n{digest}\n").as_bytes());
        let mut m = Manifest {
            version: "1.2.3".into(),
            sha256: digest,
            signature: STANDARD.encode(sig.as_ref()),
            notes: String::new(),
            notes_signature: String::new(),
        };
        assert!(m.newer(pubkey, "1.2.2")?);
        assert!(!m.newer(pubkey, "1.2.3")?);
        assert!(!m.newer(pubkey, "1.3")?);
        assert!(m.newer(KEY, "1.2").is_err());
        assert!(m.install(Path::new("unreachable"), b"MZwrong").is_err());
        m.version = "1.2.4".into();
        assert!(m.newer(pubkey, "1.2").is_err());
        for url in [
            "http://example.com/",
            "https://localhost/",
            "https://example.net/x?key=test",
            "file:///test",
        ] {
            assert!(validate(url).is_err())
        }
        validate("https://example.com/releases/")?;
        Ok(())
    }
}
