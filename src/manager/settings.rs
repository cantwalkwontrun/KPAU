use super::*;

impl State {
    pub(super) fn apply_settings(
        &mut self,
        dir: &Path,
        q: &Value,
        pause: impl FnOnce() -> Result<()>,
    ) -> Result<String> {
        let h = u32::try_from(q["hours"].as_u64().context("Choose a schedule")?)?;
        ensure!([0, 1, 6, 12, 24].contains(&h), "Unsupported schedule");
        let old_hours = self.hours;
        let previous = (self.hours, self.auto_plugins, self.auto_app);
        if h == 0 {
            self.hours = 0;
        }
        if q["auto_plugins"] != true || h == 0 {
            self.auto_plugins = false;
        }
        if q["auto_app"] != true {
            self.auto_app = false;
        }
        // Attempt both independent opt-outs even when one destination is unavailable.
        let saved = if previous != (self.hours, self.auto_plugins, self.auto_app) {
            self.save(dir)
        } else {
            Ok(())
        };
        if h == 0 || q["background"] == false {
            pause().context("Could not pause background checks")?;
        }
        saved?;
        let mut msg = String::new();
        let feed = q["app_feed"].as_str().unwrap_or(&self.app_feed).trim();
        if q["auto_app"] == true {
            crate::self_update::validate(feed)?;
        }
        if old_hours != h && crate::scheduler::status(old_hours) == "ready" {
            if h == 0 {
                if let Err(e) = change_existing_schedule(old_hours, 0) {
                    msg =
                        format!("Checks are off. Windows could not remove the existing task. {e}");
                }
            } else {
                change_existing_schedule(old_hours, h)?;
            }
        }
        self.app_feed = feed.to_owned();
        self.auto_plugins = h > 0 && q["auto_plugins"] == true;
        self.auto_app = q["auto_app"] == true;
        self.notify = q["notify"] == true;
        self.hours = h;
        self.theme = match q["theme"].as_str() {
            Some("light") => "light",
            Some("dark") => "dark",
            _ => "system",
        }
        .into();
        if msg.is_empty() {
            msg = "Preferences saved".into();
        }
        Ok(msg)
    }
}

pub(super) fn pause_service() -> Result<()> {
    if !cfg!(test) && crate::background::interval().is_some_and(|v| v != 0) {
        crate::background::configure(0)?;
    }
    Ok(())
}

#[test]
fn opt_out_survives_failed_service_pause() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let mut state = State {
        hours: 6,
        auto_plugins: true,
        auto_app: true,
        ..Default::default()
    };
    state.save(tmp.path())?;
    let result = state.apply_settings(tmp.path(), &json!({"hours":0, "auto_app":false}), || {
        bail!("service unavailable")
    });
    assert!(result.is_err());
    let saved = State::load(tmp.path())?;
    assert_eq!(saved.hours, 0);
    assert!(!saved.auto_plugins && !saved.auto_app);
    Ok(())
}

#[test]
fn service_pause_survives_failed_settings_write() -> Result<()> {
    let file = tempfile::NamedTempFile::new()?;
    let mut state = State {
        hours: 6,
        ..Default::default()
    };
    let mut paused = false;
    let result = state.apply_settings(file.path(), &json!({"hours":0}), || {
        paused = true;
        Ok(())
    });
    assert!(result.is_err());
    assert!(paused);
    Ok(())
}
