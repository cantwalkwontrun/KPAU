//! Windows service. No desktop interaction, download of executables, or access
//! to KeePass, user profiles or databases. The only request is release metadata.
#[allow(dead_code)]
mod background;
#[allow(dead_code)]
mod source;
use background::{RESULTS, Report, clock, interval, valid};
use source::{DLL, FLUENT, Feed, resolve};
use std::{
    ffi::c_void,
    ptr,
    sync::atomic::{AtomicBool, Ordering},
    thread,
    time::Duration,
};
use windows_sys::Win32::System::Services::*;
use winreg::{RegKey, enums::*};

static STOP: AtomicBool = AtomicBool::new(false);
static MAIN: std::sync::OnceLock<thread::Thread> = std::sync::OnceLock::new();
const NAME: *const u16 = windows_sys::w!("KPAUCheck");

fn due(hours: u32, now: u64, last: u64) -> bool {
    matches!(hours, 1 | 6 | 12 | 24)
        && (last == 0 || last > now || now - last >= hours as u64 * 3600)
}
fn check() -> Report {
    let release = resolve(&Feed {
        repo: FLUENT.into(),
        asset: DLL.into(),
        ..Default::default()
    })
    .ok()
    .filter(valid);
    Report {
        at: clock(),
        release,
    }
}
fn serve(out: &RegKey) -> std::io::Result<()> {
    let mut last = Report::load().map_or(0, |r| r.at);
    let mut worker: Option<thread::JoinHandle<Report>> = None;
    let _ = MAIN.set(thread::current());
    while !STOP.load(Ordering::Acquire) {
        if worker.is_none() {
            out.set_value("Heartbeat", &clock())?;
            let h = interval().unwrap_or(0);
            if due(h, clock(), last) {
                worker = Some(thread::spawn(check));
            }
        }
        if worker.as_ref().is_some_and(|w| w.is_finished()) {
            let report = worker.take().unwrap().join().unwrap_or_else(|_| Report {
                at: clock(),
                release: None,
            });
            if interval().unwrap_or(0) > 0 {
                out.set_value("Report", &serde_json::to_string(&report)?)?;
                last = report.at;
            }
        }
        if !STOP.load(Ordering::Acquire) {
            thread::park_timeout(Duration::from_secs(if worker.is_some() { 1 } else { 30 }));
        }
    }
    Ok(())
}
unsafe extern "system" fn control(code: u32, _: u32, _: *mut c_void, _: *mut c_void) -> u32 {
    match code {
        SERVICE_CONTROL_STOP | SERVICE_CONTROL_SHUTDOWN => {
            STOP.store(true, Ordering::Release);
            if let Some(t) = MAIN.get() {
                t.unpark();
            }
        }
        SERVICE_CONTROL_INTERROGATE => {}
        _ => return 120,
    }
    0
}
unsafe extern "system" fn service_main(_: u32, _: *mut *mut u16) {
    let handle = unsafe { RegisterServiceCtrlHandlerExW(NAME, Some(control), ptr::null()) };
    if handle.is_null() {
        return;
    }
    let report = |state, err| {
        let status = SERVICE_STATUS {
            dwServiceType: SERVICE_WIN32_OWN_PROCESS,
            dwCurrentState: state,
            dwControlsAccepted: if state == SERVICE_RUNNING {
                SERVICE_ACCEPT_STOP | SERVICE_ACCEPT_SHUTDOWN
            } else {
                0
            },
            dwWin32ExitCode: err,
            ..Default::default()
        };
        unsafe { SetServiceStatus(handle, &status) != 0 }
    };
    let result = RegKey::predef(HKEY_LOCAL_MACHINE)
        .open_subkey_with_flags(RESULTS, KEY_SET_VALUE)
        .and_then(|out| {
            out.set_value("Heartbeat", &clock())?;
            if !report(SERVICE_RUNNING, 0) {
                return Err(std::io::Error::last_os_error());
            }
            let res = serve(&out);
            let _ = out.set_value("Heartbeat", &0u64);
            res
        });
    report(
        SERVICE_STOPPED,
        result
            .err()
            .map_or(0, |e| e.raw_os_error().unwrap_or(1) as u32),
    );
}
fn main() -> std::io::Result<()> {
    let table = [
        SERVICE_TABLE_ENTRYW {
            lpServiceName: NAME.cast_mut(),
            lpServiceProc: Some(service_main),
        },
        SERVICE_TABLE_ENTRYW::default(),
    ];
    if unsafe { StartServiceCtrlDispatcherW(table.as_ptr()) } == 0 {
        return Err(std::io::Error::last_os_error());
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn timer_honours_interval() {
        assert!(!due(0, 5000, 0));
        assert!(!due(2, 5000, 0));
        assert!(due(1, 1, 0));
        assert!(!due(1, 3600, 1));
        assert!(due(1, 3601, 1));
        assert!(!due(6, 3601, 1));
    }
    #[test]
    #[ignore = "requires live GitHub access"]
    fn live_metadata() {
        let r = check();
        let release = r.release.as_ref().expect("no verified release metadata");
        assert!(valid(release));
        assert!(serde_json::to_string(&r).unwrap().len() < 65536);
        println!("{}", release.tag);
    }
}
