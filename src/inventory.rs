//! Display-only metadata. Never load a plugin or extract its files to disk.
use crate::{source::*, windows::*};
use anyhow::{Context, Result, ensure};
use flate2::read::GzDecoder;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{fs, io::Read, path::Path};

const FAVICON_PAGE: &str = "https://github.com/cantwalkwontrun/KeepassFaviconExtractor/releases";

#[derive(Default, Serialize, Deserialize)]
pub struct FaviconCheck {
    pub(crate) latest: String,
    error: String,
    checked: String,
}

fn feed_version(bytes: &[u8]) -> Result<String> {
    let mut values = std::str::from_utf8(bytes)?
        .lines()
        .filter_map(|line| line.strip_prefix("Favicon Extractor:"));
    let value = values
        .next()
        .context("Missing Favicon Extractor version")?
        .trim();
    ensure!(
        values.next().is_none() && value.len() <= 32,
        "Ambiguous Favicon Extractor version"
    );
    version(value)?;
    Ok(value.into())
}

impl FaviconCheck {
    pub fn newer(&self, current: &str) -> bool {
        matches!((version(current),version(&self.latest)),(Ok(a),Ok(b)) if b>a)
    }
    pub fn refresh(&mut self) -> Result<()> {
        self.checked = crate::manager::now();
        let result = fetch(FAVICON_FEED, false, 4096).and_then(|b| feed_version(&b));
        self.latest = result.as_ref().ok().cloned().unwrap_or_default();
        self.error = result
            .as_ref()
            .err()
            .map(|e| e.to_string())
            .unwrap_or_default();
        result.map(|_| ())
    }
}

// Each PLGX record is a little-endian type, length and value.
fn record<'a>(input: &mut &'a [u8]) -> Option<(u16, &'a [u8])> {
    let kind = u16::from_le_bytes(input.get(..2)?.try_into().ok()?);
    let len = u32::from_le_bytes(input.get(2..6)?.try_into().ok()?) as usize;
    let (data, tail) = input.get(6..)?.split_at_checked(len)?;
    *input = tail;
    Some((kind, data))
}

fn assembly_version(data: &[u8]) -> Option<String> {
    const LIMIT: u64 = 64 * 1024;
    if data.len() > LIMIT as usize {
        return None;
    }
    let mut text = String::new();
    GzDecoder::new(data)
        .take(LIMIT + 1)
        .read_to_string(&mut text)
        .ok()?;
    if text.len() as u64 > LIMIT {
        return None;
    }
    let mut lines = text
        .trim_start_matches('\u{feff}')
        .lines()
        .filter_map(|l| l.trim().strip_prefix("[assembly:"))
        .filter_map(|l| l.trim().strip_prefix("AssemblyVersion"))
        .filter_map(|l| l.trim().strip_prefix('('));
    let value = lines.next()?.trim().strip_prefix('"')?.split_once('"')?.0;
    if lines.next().is_some() || value.len() > 32 {
        return None;
    }
    let [a, b, c, d] = version(value).ok()?;
    Some(if d != 0 {
        format!("{a}.{b}.{c}.{d}")
    } else if c != 0 {
        format!("{a}.{b}.{c}")
    } else {
        format!("{a}.{b}")
    })
}

pub fn plgx_version(data: &[u8]) -> Option<String> {
    payload(data, "Plugin.plgx").ok()?;
    validated_plgx_version(data)
}

// Both entry points validate the PLGX header and size with payload first.
fn validated_plgx_version(data: &[u8]) -> Option<String> {
    let mut input = data.get(12..)?;
    let mut found = None;
    for _ in 0..4096 {
        let (kind, mut file) = record(&mut input)?;
        match kind {
            0 | 5 => return found,
            4 => {
                let (1, path) = record(&mut file)? else {
                    continue;
                };
                let leaf = path.rsplit(|c| matches!(c, b'/' | b'\\')).next()?;
                if !leaf.eq_ignore_ascii_case(b"AssemblyInfo.cs") {
                    continue;
                }
                if found.is_some() {
                    return None;
                }
                let (2, compressed) = record(&mut file)? else {
                    return None;
                };
                found = Some(assembly_version(compressed)?);
            }
            _ => {}
        }
    }
    None
}

fn bundled(file: &str, folder: &str, path: &Path, check: &FaviconCheck) -> Option<Value> {
    let data = read(path).ok()?;
    payload(&data, file).ok()?;
    let dll = file.to_ascii_lowercase().ends_with(".dll");
    // Support DLLs in a bundle usually have their own version resources too.
    // A reference to KeePass.Plugins is a discovery hint only.
    if dll
        && !data
            .windows(b"KeePass.Plugins\0".len())
            .any(|s| s == b"KeePass.Plugins\0")
    {
        return None;
    }
    let current = if dll {
        file_version(path)
    } else {
        validated_plgx_version(&data).unwrap_or_default()
    };
    let mut row = json!({"file":file,"folder":folder,"current":current,"pending":false});
    if file.eq_ignore_ascii_case("FaviconExtractor.dll") {
        // The same filename is used by other builds. Never follow a URL supplied by a DLL.
        if crate::bundle::supported(&data) {
            row["bundle"] = json!(folder == crate::bundle::FOLDER && file == crate::bundle::MAIN);
            let newer = check.newer(&current);
            row["website"] = json!(FAVICON_PAGE);
            row["manual"] = json!(check);
            row["newer"] = json!(newer);
        }
    }
    Some(row)
}

// Call only after check_root. Read one level below Plugins, without following links.
pub fn subfolder(root: &Path, check: &FaviconCheck, names: &mut Vec<String>) -> Vec<Value> {
    let mut rows = Vec::new();
    if !plain(root).is_ok_and(|m| m.is_dir()) {
        return rows;
    }
    let Some(folder) = root.file_name().and_then(|n| n.to_str()) else {
        return rows;
    };
    let Ok(children) = fs::read_dir(root) else {
        return rows;
    };
    for child in children.flatten() {
        let name = child.file_name().to_string_lossy().into_owned();
        if filename(&name) && plain(&child.path()).is_ok_and(|m| m.is_file()) {
            if let Some(row) = bundled(&name, folder, &child.path(), check) {
                rows.push(row);
            }
            names.push(name);
        }
    }
    rows
}

#[cfg(test)]
mod tests {
    use super::*;
    use flate2::{Compression, write::GzEncoder};
    use std::io::Write;

    fn entry(kind: u16, value: &[u8]) -> Vec<u8> {
        [
            kind.to_le_bytes().as_slice(),
            (value.len() as u32).to_le_bytes().as_slice(),
            value,
        ]
        .concat()
    }
    fn package(source: &str) -> Vec<u8> {
        let mut encoder = GzEncoder::new(vec![], Compression::fast());
        encoder.write_all(source.as_bytes()).unwrap();
        let file = [
            entry(1, b"Properties/AssemblyInfo.cs"),
            entry(2, &encoder.finish().unwrap()),
            entry(0, &[]),
        ]
        .concat();
        let mut data = vec![0x19, 7, 0xd9, 0x65, 3, 5, 0xdd, 0x3d, 0, 0, 1, 0];
        data.extend(entry(3, &[]));
        data.extend(entry(4, &file));
        data.extend(entry(5, &[]));
        data.extend(entry(0, &[]));
        data
    }
    #[test]
    fn reads_bounded_plgx_metadata() {
        let line = r#"[assembly: AssemblyVersion( "3.0.5.0" )]"#;
        let mut bytes = package(line);
        assert_eq!(plgx_version(&bytes).as_deref(), Some("3.0.5"));
        for n in 0..bytes.len() - 6 {
            assert!(plgx_version(&bytes[..n]).is_none());
        }
        bytes[20..24].fill(255);
        assert!(plgx_version(&bytes).is_none());
        for text in [
            format!("{line}\n{line}"),
            format!("{line}\n{}", " ".repeat(65536)),
            line.replace("5.0", "*"),
            format!("//{line}"),
        ] {
            assert!(plgx_version(&package(&text)).is_none());
        }
    }
    #[test]
    fn manual_feed_requires_one_numeric_version() {
        let latest = feed_version(b":\r\nFavicon Extractor:1.2.0\r\n:\r\n").unwrap();
        let check = FaviconCheck {
            latest,
            ..Default::default()
        };
        assert!(check.newer("1.0.0.4"));
        for old in ["1.2", "1.2.1", "", "unknown"] {
            assert!(!check.newer(old));
        }
        for body in [
            "Other:1.3",
            "Favicon Extractor:1.2\nFavicon Extractor:1.3",
            "Favicon Extractor:https://example.org",
        ] {
            assert!(feed_version(body.as_bytes()).is_err());
        }
    }
    #[test]
    fn subfolder_is_display_only() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let root = temp.path();
        let dir = root.join("Plugins/Bundle");
        fs::create_dir_all(&dir)?;
        fs::write(root.join("KeePass.exe"), b"test")?;
        let bytes = package(r#"[assembly: AssemblyVersion("1.3.2.0")]"#);
        fs::write(dir.join("Sample.plgx"), &bytes)?;
        let mut invalid = bytes.clone();
        invalid[0] ^= 1;
        assert!(plgx_version(&invalid).is_none());
        fs::write(dir.join("Invalid.plgx"), invalid)?;
        fs::write(dir.join("Library.dll"), b"dependency")?;
        let rows = subfolder(&dir, &Default::default(), &mut vec![]);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0]["folder"], "Bundle");
        assert_eq!(rows[0]["current"], "1.3.2");
        assert_eq!(rows[0]["pending"], false);
        assert!(rows[0]["rule"].is_null());
        assert!(target(root, "Sample.plgx").is_err());
        assert!(target(root, "Bundle\\Sample.plgx").is_err());
        Ok(())
    }
}
