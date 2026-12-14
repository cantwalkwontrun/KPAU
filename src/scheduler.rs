//! Read the live registration. Saved preferences alone cannot establish that a job runs.
use winapi_ui::{
    Win32::{
        Foundation::VARIANT_BOOL,
        System::{Com::*, TaskScheduler::*, Variant::VARIANT},
    },
    core::{BSTR, Interface, Result},
};

pub fn status(hours: u32) -> &'static str {
    if hours == 0 {
        return "off";
    }
    let (Ok(name), Ok(exe)) = (crate::windows::task_name(), std::env::current_exe()) else {
        return "unknown";
    };
    inspect(&name, &exe.to_string_lossy(), hours).unwrap_or("unknown")
}

fn interval_matches(s: &str, hours: u32) -> bool {
    s == format!("PT{hours}H") || s == format!("PT{}M", hours * 60) || (hours == 24 && s == "P1D")
}
fn matches_action(path: &str, args: &str, expected: &str) -> bool {
    let clean = path
        .strip_prefix('"')
        .and_then(|s| s.strip_suffix('"'))
        .unwrap_or(path);
    clean.eq_ignore_ascii_case(expected) && args.trim() == "--scheduled"
}
struct Apartment;
impl Drop for Apartment {
    fn drop(&mut self) {
        unsafe { CoUninitialize() }
    }
}
fn inspect(name: &str, exe: &str, hours: u32) -> Result<&'static str> {
    // All COM pointers stay on this worker and are released before CoUninitialize.
    unsafe {
        CoInitializeEx(None, COINIT_MULTITHREADED).ok()?;
        let _apartment = Apartment;
        let service: ITaskService = CoCreateInstance(&TaskScheduler, None, CLSCTX_INPROC_SERVER)?;
        let empty = VARIANT::default();
        service.Connect(&empty, &empty, &empty, &empty)?;
        let folder = service.GetFolder(&BSTR::from("\\"))?;
        let task = match folder.GetTask(&BSTR::from(name)) {
            Ok(t) => t,
            Err(e) if e.code().0 as u32 == 0x80070002 => return Ok("missing"),
            Err(e) => return Err(e),
        };
        let state = task.State()?;
        if !task.Enabled()?.as_bool() || state == TASK_STATE_DISABLED {
            return Ok("disabled");
        }
        if !matches!(
            state,
            TASK_STATE_READY | TASK_STATE_QUEUED | TASK_STATE_RUNNING
        ) {
            return Ok("unknown");
        }
        let definition = task.Definition()?;
        let mut level = TASK_RUNLEVEL_TYPE::default();
        definition.Principal()?.RunLevel(&mut level)?;
        if level != TASK_RUNLEVEL_LUA {
            return Ok("mismatch");
        }
        let actions = definition.Actions()?;
        let mut n = 0;
        actions.Count(&mut n)?;
        if n != 1 {
            return Ok("mismatch");
        }
        let Ok(action) = actions.get_Item(1)?.cast::<IExecAction>() else {
            return Ok("mismatch");
        };
        let mut path = BSTR::new();
        let mut args = BSTR::new();
        action.Path(&mut path)?;
        action.Arguments(&mut args)?;
        if !matches_action(&path.to_string(), &args.to_string(), exe) {
            return Ok("mismatch");
        }
        let triggers = definition.Triggers()?;
        triggers.Count(&mut n)?;
        if n != 1 {
            return Ok("mismatch");
        }
        let trigger = triggers.get_Item(1)?;
        let mut enabled = VARIANT_BOOL::default();
        trigger.Enabled(&mut enabled)?;
        if !enabled.as_bool() {
            return Ok("disabled");
        }
        let mut kind = TASK_TRIGGER_TYPE2::default();
        trigger.Type(&mut kind)?;
        if !matches!(kind, TASK_TRIGGER_TIME | TASK_TRIGGER_DAILY) {
            return Ok("mismatch");
        }
        let mut interval = BSTR::new();
        trigger.Repetition()?.Interval(&mut interval)?;
        let daily = if kind == TASK_TRIGGER_DAILY {
            let mut days = 0;
            trigger.cast::<IDailyTrigger>()?.DaysInterval(&mut days)?;
            if days != 1 {
                return Ok("mismatch");
            }
            true
        } else {
            false
        };
        if !(interval_matches(&interval.to_string(), hours)
            || (daily && hours == 24 && interval.is_empty()))
        {
            return Ok("mismatch");
        }
        if state == TASK_STATE_READY && task.NextRunTime()? <= 0.0 {
            return Ok("inactive");
        }
        Ok("ready")
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn old_or_changed_job_cannot_be_reported_as_current() {
        let exe = r"C:\Program Files\KPAU\KPAU.exe";
        assert!(matches_action(&format!("\"{exe}\""), "--scheduled", exe));
        assert!(!matches_action(
            r"C:\Program Files\KPAU\KAU.exe",
            "--scheduled",
            exe
        ));
        assert!(!matches_action(exe, "--scheduled /extra", exe));
        assert!(!matches_action(exe, "", exe));
        assert!(interval_matches("PT1H", 1));
        assert!(interval_matches("PT60M", 1));
        assert!(!interval_matches("PT6H", 1));
        assert_eq!(status(0), "off");
    }
}
