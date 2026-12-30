//! Only the interactive desktop instance owns the notification icon.
use anyhow::{Context, Result, bail, ensure};
use std::{
    cell::{Cell, OnceCell},
    fs::{File, TryLockError},
    path::Path,
    rc::Rc,
    time::Duration,
};
use tao::{
    event_loop::{EventLoop, EventLoopBuilder, EventLoopProxy},
    platform::windows::EventLoopBuilderExtWindows,
    window::Window,
};
use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    FindWindowW, MSG, PostMessageW, RegisterWindowMessageW,
};

pub const CLASS: &str = "KPAU.Desktop.Window";
pub enum Event {
    Response(String, Option<usize>, Option<&'static str>),
    Restart(String),
    Menu(i32, i32),
    Open,
    Check,
    Updates,
    PluginsFolder,
    Settings,
    Quit,
    Discard,
}

pub fn desktop(dir: &Path) -> Result<Option<(File, EventLoop<Event>)>> {
    let lock = File::options()
        .create(true)
        .read(true)
        .write(true)
        .truncate(false)
        .open(dir.join("desktop.lock"))?;
    // A second shortcut launch sends one show request, never an install command.
    let message = unsafe { RegisterWindowMessageW(windows_sys::w!("KPAU.Desktop.ShowWindow")) };
    ensure!(message != 0, "Could not register the KPAU window message");
    match lock.try_lock() {
        Ok(()) => {}
        Err(TryLockError::Error(e)) => return Err(e.into()),
        Err(TryLockError::WouldBlock) => {
            let name: Vec<u16> = CLASS.encode_utf16().chain([0]).collect();
            for _ in 0..40 {
                let hwnd = unsafe { FindWindowW(name.as_ptr(), std::ptr::null()) };
                if !hwnd.is_null() && unsafe { PostMessageW(hwnd, message, 0, 0) } != 0 {
                    return Ok(None);
                }
                std::thread::sleep(Duration::from_millis(50));
            }
            bail!("KPAU is already open. Use its notification icon to restore the window.");
        }
    }
    let sender = Rc::new(OnceCell::<EventLoopProxy<Event>>::new());
    let target = sender.clone();
    let mut builder = EventLoopBuilder::with_user_event();
    builder.with_msg_hook(move |msg| {
        // Tao passes a pointer to the active MSG for the duration of this call.
        if !msg.is_null()
            && unsafe { (*msg.cast::<MSG>()).message } == message
            && let Some(proxy) = target.get()
        {
            let _ = proxy.send_event(Event::Open);
            return true;
        }
        false
    });
    let events = builder.build();
    let _ = sender.set(events.create_proxy());
    Ok(Some((lock, events)))
}

fn tooltip(n: Option<usize>) -> String {
    match n {
        Some(1) => "KPAU • 1 update available".into(),
        Some(n) if n > 1 => format!("KPAU • {n} updates available"),
        _ => "KPAU • KeePass Auto Update".into(),
    }
}
pub struct Tray {
    icon: TrayIcon,
    tip: String,
    tip_pending: Cell<bool>,
    theme: &'static str,
    count: usize,
}
impl Tray {
    pub fn new(events: &EventLoop<Event>) -> Result<Self> {
        let tip = tooltip(None);
        let icon = TrayIconBuilder::new()
            .with_tooltip(&tip)
            // The tray library requests the Windows small-icon dimensions.
            // Resource 2 has dedicated artwork rendered at each target size.
            .with_icon(Icon::from_resource(2, None)?)
            .with_menu_on_left_click(false)
            .with_menu_on_right_click(false)
            .build()
            .context("Tray icon unavailable")?;
        let proxy = events.create_proxy();
        TrayIconEvent::set_event_handler(Some(move |event| {
            if let TrayIconEvent::Click {
                button,
                button_state: MouseButtonState::Up,
                position,
                ..
            } = event
            {
                let command = match button {
                    MouseButton::Left => Event::Open,
                    MouseButton::Right => Event::Menu(position.x as i32, position.y as i32),
                    _ => return,
                };
                let _ = proxy.send_event(command);
            }
        }));
        Ok(Self {
            icon,
            tip,
            tip_pending: Cell::new(false),
            theme: "system",
            count: 0,
        })
    }
    pub fn popup(&self, x: i32, y: i32) -> Option<Event> {
        crate::tray_menu::show(x, y, self.theme, self.count)
    }
    pub fn update(&mut self, count: Option<usize>, theme: Option<&'static str>) {
        if let Some(mode) = theme {
            self.theme = mode;
        }
        let Some(n) = count else {
            return;
        };
        if n != self.count {
            self.count = n;
            self.tip = tooltip(Some(n));
        } else if !self.tip_pending.get() {
            return;
        }
        self.sync_tooltip();
    }
    fn sync_tooltip(&self) -> bool {
        // Retry a rejected shell notification even if the next count is unchanged.
        let delivered = self.icon.set_tooltip(Some(&self.tip)).is_ok();
        self.tip_pending.set(!delivered);
        delivered
    }
    pub fn hide(&self, window: &Window) -> bool {
        // Never hide the only window if Explorer cannot reach the icon.
        if !self.sync_tooltip() {
            return false;
        }
        window.set_visible(false);
        true
    }
}
pub fn show(window: &Window) {
    window.set_visible(true);
    if window.is_minimized() {
        window.set_minimized(false);
    }
    window.set_focus();
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tray_resource_has_native_sizes() {
        let ico = include_bytes!("../ui/tray.ico");
        let count = u16::from_le_bytes([ico[4], ico[5]]) as usize;
        assert!(Icon::from_resource(2, None).is_ok());
        for size in [16u8, 20, 24, 28, 32, 36, 40, 44, 48, 56, 64, 80, 96] {
            assert!((0..count).any(|i| ico[6 + i * 16..8 + i * 16] == [size, size]));
            assert!(Icon::from_resource(2, Some((size.into(), size.into()))).is_ok());
        }
    }
    #[test]
    fn count_is_cleared_after_updates() {
        assert!(tooltip(Some(2)).contains("2 updates"));
        assert!(tooltip(Some(1)).contains("1 update available"));
        assert_eq!(tooltip(Some(0)), tooltip(None));
    }
}
