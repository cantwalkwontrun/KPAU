//! Directory text and project identifiers are for display. Installation rechecks the live entry.
use crate::{
    source::{fetch, repo},
    windows::{open_website, read, save},
};
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{collections::HashMap, path::Path};

const PAGE: &str = "https://keepass.info/plugins.html";
const LIMIT: usize = 2 * 1024 * 1024;
#[derive(Serialize, Deserialize)]
struct Entry {
    id: String,
    name: String,
    group: String,
    summary: String,
    details: String,
    v1: bool,
    v2: bool,
    obsolete: bool,
    project: Option<String>,
}
#[derive(Serialize, Deserialize)]
struct Catalogue {
    schema: u8,
    updated: u64,
    entries: Vec<Entry>,
}

fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 80
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-_".contains(&b))
}
pub fn open(id: &str) -> Result<()> {
    ensure!(valid_id(id), "Invalid directory entry");
    open_website(&format!("{PAGE}#{id}"))
}
fn text(input: &str) -> String {
    let mut plain = String::new();
    let mut tag = false;
    for c in input.chars() {
        match c {
            '<' => {
                tag = true;
                plain.push(' ')
            }
            '>' => tag = false,
            _ if !tag => plain.push(c),
            _ => {}
        }
    }
    plain
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .replace(" .", ".")
        .replace(" ,", ",")
        .replace("&amp;", "&")
        .replace("&quot;", "\"")
        .replace("&nbsp;", " ")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&uuml;", "ü")
        .replace("&ouml;", "ö")
        .replace("&auml;", "ä")
        .replace("&eacute;", "é")
        .replace("&euml;", "ë")
}
// Accept exactly one unambiguous project website, never a download or arbitrary link.
fn project(html: &str) -> Option<String> {
    let mut sites = html.split("<a href=\"").skip(1).filter_map(|link| {
        let (url, tag) = link.split_once('"')?;
        tag.split_once('>')?
            .1
            .starts_with("[Website]</a>")
            .then_some(url)
    });
    let site = sites.next()?;
    if sites.next().is_some() || !site.starts_with("https://github.com/") {
        return None;
    }
    repo(site).ok()
}
pub fn verify_entry(id: &str, name: &str, project: &str) -> Result<()> {
    ensure!(valid_id(id) && repo(project)? == project, "Invalid project");
    let html = fetch(PAGE, false, LIMIT)?;
    let list = parse(std::str::from_utf8(&html)?)?;
    let mut found = list.iter().filter(|e| e.id == id);
    let entry = found
        .next()
        .context("Listing unavailable. Refresh Discover.")?;
    ensure!(
        found.next().is_none()
            && entry.v2
            && !entry.obsolete
            && entry.name == name
            && entry.project.as_deref() == Some(project),
        "This project has changed or requires manual installation. Refresh Discover."
    );
    Ok(())
}
fn parse(page: &str) -> Result<Vec<Entry>> {
    let (index, body) = page
        .split_once("id=\"extindex\"")
        .and_then(|(_, s)| s.split_once("</table>"))
        .context("KeePass directory layout changed")?;
    let details: HashMap<_, _> = body
        .split("<table class=\"tablebox\" id=\"")
        .skip(1)
        .filter_map(|t| {
            let (id, t) = t.split_once('"')?;
            let (_, t) = t.split_once("<tr><td>")?;
            Some((id, t.split_once("</td>")?.0))
        })
        .collect();
    let mut entries = vec![];
    for section in index.split("<span class=\"extindexgroup\">").skip(1) {
        let (group, list) = section.split_once("</span>").context("Missing category")?;
        for item in list.split("<a href=\"#").skip(1) {
            let (id, rest) = item.split_once("\">").context("Missing directory link")?;
            let (name, rest) = rest.split_once("</a>").context("Missing plugin name")?;
            let v1 = rest.contains("alt=\"1.x\"");
            let v2 = rest.contains("alt=\"2.x\"");
            if !valid_id(id) || !(v1 || v2) {
                continue;
            }
            let Some((_, desc)) = rest.split_once("<br />") else {
                continue;
            };
            let summary = text(desc.split("<br />").next().unwrap_or_default());
            let description = details
                .get(id)
                .map(|s| {
                    let body = s.split("Download plugin:").next().unwrap_or(s);
                    let mut clean = String::new();
                    for part in body.split("</span>") {
                        let meta = part.split("<b>Language").next().unwrap_or(part);
                        clean.push_str(&text(meta));
                        clean.push(' ');
                    }
                    clean.replace("[Website]", "").trim().to_owned()
                })
                .unwrap_or_default();
            entries.push(Entry {
                id: id.into(),
                name: text(name),
                group: text(group),
                summary,
                details: description.chars().take(2200).collect(),
                v1,
                v2,
                obsolete: name.contains("<s>"),
                project: if v2 && !name.contains("<s>") {
                    details.get(id).and_then(|s| project(s))
                } else {
                    None
                },
            });
        }
    }
    Ok(entries)
}

pub fn load(dir: &Path, refresh: bool) -> Result<Value> {
    let path = dir.join("catalogue.json");
    let cached = read(&path)
        .ok()
        .and_then(|b| serde_json::from_slice::<Catalogue>(&b).ok())
        .filter(|c| {
            c.schema == 2 && c.entries.len() >= 100 && c.entries.iter().all(|e| valid_id(&e.id))
        });
    let now = crate::background::clock();
    if !refresh
        && let Some(c) = &cached
        && now.saturating_sub(c.updated) < 86400
    {
        return Ok(json!({"catalogue":c}));
    }
    let fresh = (|| -> Result<_> {
        let html = fetch(PAGE, false, LIMIT)?;
        let entries = parse(std::str::from_utf8(&html)?)?;
        ensure!(
            entries.len() >= 100 && entries.iter().filter(|x| x.v2).count() >= 50,
            "Incomplete KeePass directory"
        );
        Ok(Catalogue {
            schema: 2,
            updated: now,
            entries,
        })
    })();
    match fresh {
        Ok(c) => {
            let saved = save(&path, &serde_json::to_vec(&c)?).is_ok();
            Ok(json!({"catalogue":c,"cacheFailed":!saved}))
        }
        Err(e) => {
            if let Some(c) = cached {
                Ok(json!({"catalogue":c,"offline":true}))
            } else {
                Ok(json!({"directoryError":format!("Could not load the KeePass directory. {e}")}))
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn project_requires_one_official_website() {
        let site = r#"<a href="https://github.com/Owner/Plugin/" target="_blank">[Website]</a>"#;
        assert_eq!(project(site).as_deref(), Some("Owner/Plugin"));
        assert!(project(&site.repeat(2)).is_none());
        assert!(project(&site.replace("github.com", "github.com.invalid")).is_none());
        assert!(project(&site.replace("[Website]", "[Download]")).is_none());
        assert!(project(&site.replace("Plugin/", "Plugin/tree/main")).is_none());
    }
    #[test]
    fn index_is_data_only() -> Result<()> {
        let html = r##"id="extindex"><span class="extindexgroup">I/O &amp; Sync</span><a href="#sync">Test</a><img alt="2.x"/><br />Cloud <b>backup</b>.<br /><a href="#../bad">Bad</a><img alt="1.x"/><br />Ignore.<br /></table><table class="tablebox" id="sync"><tr><td>Example</td>"##;
        let entries = parse(html)?;
        assert_eq!(entries.len(), 1);
        let e = &entries[0];
        assert!(e.v2 && !e.v1);
        assert_eq!(
            (&*e.group, &*e.summary, &*e.details),
            ("I/O & Sync", "Cloud backup.", "Example")
        );
        assert!(parse("<html></html>").is_err());
        assert!(!valid_id("x?url=https://example.com"));
        Ok(())
    }
    #[test]
    #[ignore = "requires live KeePass directory"]
    fn live_directory() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let result = load(tmp.path(), true)?;
        let entries = result["catalogue"]["entries"]
            .as_array()
            .context("Directory unavailable")?;
        assert!(
            entries
                .iter()
                .any(|e| e["id"] == "fluenttheme"
                    && e["details"].as_str().unwrap().contains("Fluent"))
        );
        assert!(
            entries
                .iter()
                .any(|e| e["id"] == "qrcodegen" && e["v2"] == true)
        );
        assert_eq!(load(tmp.path(), false)?["catalogue"], result["catalogue"]);
        println!("{} directory entries", entries.len());
        Ok(())
    }
}
