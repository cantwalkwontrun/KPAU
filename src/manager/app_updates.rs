use super::*;

impl State {
    pub(super) fn app_check(&mut self, dir: &Path, q: &Value) -> Result<Value> {
        let manual = q["manual"] == true;
        if !self.auto_app && !manual {
            return Ok(json!({}));
        }
        match crate::self_update::check(&self.app_feed) {
            Ok(Some(offer)) => Ok(json!({"appUpdate":offer})),
            Ok(None) if manual => Ok(json!({"message":"No newer KPAU release found."})),
            Ok(None) => Ok(json!({})),
            Err(e) => {
                let msg = format!("KPAU update check failed • {e:#}");
                self.log(&msg, "error");
                self.save(dir)?;
                Ok(json!({"message":msg}))
            }
        }
    }
    pub(super) fn app_install(&mut self, dir: &Path, q: &Value) -> Result<Value> {
        let review = q["review"]
            .as_str()
            .context("Review the KPAU update first.")?;
        match crate::self_update::install(&self.app_feed, review) {
            Ok((version, digest)) => {
                self.log(&format!("Installed KPAU {version}"), "success");
                // The verified binary is already on disk. A history write
                // failure must not make the UI offer to install it again.
                let _ = self.save(dir);
                Ok(json!({"restart":digest}))
            }
            Err(e) => {
                let message = format!("KPAU update failed • {e:#}");
                self.log(&message, "error");
                self.save(dir)?;
                Ok(json!({"error":message,"history":self.history}))
            }
        }
    }
}
