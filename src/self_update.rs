//! Only an interactive launch may check for signed KPAU releases.
use crate::{
    source::*,
    windows::{file_version, read},
};
use anyhow::{Context, Result, ensure};
use base64::{Engine, engine::general_purpose::STANDARD};
use ring::signature::{ED25519, UnparsedPublicKey};
use serde::Deserialize;
use std::{fs, io::Write, path::Path};
use url::Url;
const KEY: &[u8; 32] = include_bytes!("release.pub");

#[derive(Deserialize)]
struct Manifest {
    version: String,
    sha256: String,
    signature: String,
}
impl Manifest {
    fn newer(&self, key: &[u8], current: &str) -> Result<bool> {
        ensure!(valid_hash(&self.sha256), "Invalid KPAU checksum");
        let msg = format!("KPAU-win64-v1\n{}\n{}\n", self.version, self.sha256);
        UnparsedPublicKey::new(&ED25519, key)
            .verify(msg.as_bytes(), &STANDARD.decode(&self.signature)?)
            .map_err(|_| anyhow::anyhow!("Invalid KPAU release signature"))?;
        Ok(version(&self.version)? > version(current)?)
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
pub fn check(feed: &str) -> Result<Option<String>> {
    validate(feed)?;
    let exe = std::env::current_exe()?;
    ensure!(
        exe.file_name()
            .is_some_and(|n| n.eq_ignore_ascii_case("KPAU.exe")),
        "Keep the application named KPAU.exe"
    );
    let local = exe.with_file_name("Updates");
    if feed.is_empty() && !local.join("KPAU.json").try_exists()? {
        return Ok(None);
    }
    let get = |name: &str, max: usize| -> Result<Vec<u8>> {
        if feed.is_empty() {
            let p = local.join(name);
            ensure!(
                fs::metadata(&p)?.len() <= max as u64,
                "KPAU release file too large"
            );
            read(&p)
        } else {
            fetch(Url::parse(feed)?.join(name)?.as_ref(), false, max)
        }
    };
    let manifest: Manifest = serde_json::from_slice(&get("KPAU.json", 4096)?)?;
    if !manifest.newer(KEY, env!("CARGO_PKG_VERSION"))? {
        return Ok(None);
    }
    manifest.install(&exe, &get("KPAU.exe", MAX)?)?;
    Ok(Some(format!(
        "KPAU {} installed. Reopen KPAU to use it.",
        manifest.version
    )))
}

#[cfg(test)]
mod tests {
    use super::*;
    use ring::{
        rand::SystemRandom,
        signature::{Ed25519KeyPair, KeyPair},
    };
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
