use super::*;

impl State {
    pub(super) fn choose_root(&mut self, q: &Value) -> Result<bool> {
        let Some(mut d) = rfd::FileDialog::new()
            .set_title("Choose the folder containing KeePass.exe")
            .pick_folder()
        else {
            return Ok(false);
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
        Ok(true)
    }
    pub(super) fn save_rule(&mut self, file: &str, q: &Value) -> Result<String> {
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
        let msg = format!("Saved update preferences for {file}");
        self.log(&msg, "success");
        Ok(msg)
    }
    pub(super) fn export_sources(&self, dir: &Path) -> Result<Value> {
        let Some(path) = rfd::FileDialog::new()
            .set_file_name("KPAU-sources.json")
            .add_filter("JSON", &["json"])
            .save_file()
        else {
            return Ok(json!({}));
        };
        validate_export_path(dir, &path)?;
        let list: Vec<_> = self
            .rules
            .iter()
            .map(|r| json!({"file":r.file,"feed":r.feed}))
            .collect();
        save(&path, &serde_json::to_vec_pretty(&list)?)?;
        Ok(json!({"message":"Exported plugin sources"}))
    }
    pub(super) fn import_sources(&mut self) -> Result<Option<String>> {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("JSON", &["json"])
            .pick_file()
        else {
            return Ok(None);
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
        let msg = format!("Imported {n} matching sources. Review each to enable it.");
        self.log(&msg, "check");
        Ok(Some(msg))
    }
}

fn validate_export_path(dir: &Path, path: &Path) -> Result<()> {
    ensure!(
        path.extension()
            .is_some_and(|v| v.eq_ignore_ascii_case("json")),
        "Choose another JSON filename"
    );
    if let Some(name) = path.file_name()
        && ["state.json", "catalogue.json"]
            .iter()
            .any(|reserved| name.eq_ignore_ascii_case(reserved))
    {
        let parent = path.parent().context("Missing directory")?.canonicalize()?;
        ensure!(
            !parent
                .as_os_str()
                .eq_ignore_ascii_case(dir.canonicalize()?.as_os_str()),
            "Choose another JSON filename"
        );
    }
    Ok(())
}

#[test]
fn protects_local_data_files_when_exporting() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let dir = tmp.path();
    for name in ["STATE.json", "Catalogue.JSON", "data.txt"] {
        assert!(validate_export_path(dir, &dir.join(name)).is_err());
    }
    validate_export_path(dir, &dir.join("sources.json"))?;
    validate_export_path(dir, &dir.parent().unwrap().join("state.json"))
}
