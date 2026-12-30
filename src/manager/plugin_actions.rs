use super::*;

impl State {
    pub(super) fn remove_plugin(&mut self, dir: &Path, file: &str, q: &Value) -> Result<Value> {
        ensure!(
            q["confirmed"] == true && q["root"] == json!(self.root),
            "Confirm removal for the current installation first."
        );
        let before = q["local"].as_str().context("Missing plugin hash")?;
        let path = target(&self.root, file)?;
        let rule = self
            .rules
            .iter()
            .find(|r| r.file.eq_ignore_ascii_case(file) && r.local == before);
        let record = crate::recovery::Removed {
            root: self.root.clone(),
            file: file.into(),
            stamp: epoch(),
            digest: before.into(),
            verified: file.to_ascii_lowercase().ends_with(".dll") && signature(&path) == "Verified",
            version: rule
                .map(|r| r.installed.clone())
                .unwrap_or_else(|| file_version(&path)),
            feed: rule.map(|r| r.feed.clone()),
        };
        let saved = remove_plugin(&self.root, file, before, record.stamp, &self.theme)?;
        self.removed.push(record);
        self.rules.retain(|r| !r.file.eq_ignore_ascii_case(file));
        let mut msg = format!("Removed {file}. You can restore it from Removed.");
        self.log(
            &format!("Removed {file}. Recovery file • {}", saved.display()),
            "success",
        );
        if !cfg!(test)
            && file.eq_ignore_ascii_case(DLL)
            && crate::background::interval().is_some_and(|h| h > 0)
            && let Err(e) = crate::background::configure(0)
        {
            msg = format!("Removed {file}. Could not pause background checks • {e}");
            self.log(&msg, "error");
        }
        self.save(dir).with_context(|| {
            format!(
                "Plugin moved to {}. Could not save tracking changes. Rescan the folder.",
                saved.display()
            )
        })?;
        Ok(json!({"message":msg}))
    }
    pub(super) fn update_plugin(
        &mut self,
        dir: &Path,
        op: &str,
        file: &str,
        q: &Value,
    ) -> Result<Value> {
        let r = self
            .rules
            .iter_mut()
            .find(|a| a.file.eq_ignore_ascii_case(file))
            .context("Unknown plugin")?;
        ensure!(
            q["local"] == r.local,
            "The installed version changed. Refresh KPAU."
        );
        if op != "restore" {
            ensure!(
                r.latest.as_ref().is_some_and(|a| a.digest == q["digest"]),
                "Release changed. Check again."
            );
            if op != "update" || running()? {
                r.validate()?;
                ensure!(
                    r.mode != "off" && r.pending() && r.error.is_empty(),
                    "This update is no longer available. Check again."
                );
                ensure!(
                    hash(&read(&target(&self.root, file)?)?) == r.local,
                    "The plugin changed. Refresh KPAU before updating."
                );
                let open = running()?;
                if op == "closeKeePass" {
                    ensure!(q["confirmed"] == true, "Confirm closing KeePass first.");
                    let sent = open && request_exit(&self.root).is_ok();
                    return Ok(json!({"running":open,"requested":sent}));
                }
                if op == "prepareUpdate" || open {
                    return Ok(
                        json!({"running":open,"canAsk":open && supports_exit(&self.root),"needsClose":open}),
                    );
                }
            }
        }
        let msg = r.install(&self.root, op == "restore", true, &self.theme)?;
        self.log(&msg, "success");
        self.save(dir)?;
        Ok(json!({"message":msg}))
    }
}
