//! Native prompts shared by the desktop and one-shot elevated helper.
//! No web runtime, external markup or plugin code in the privileged process.
use super::{accent, wide};
use anyhow::{Result, ensure};
use std::ptr::{null, null_mut};
use windows_sys::Win32::{
    Foundation::*,
    Graphics::{Dwm::*, Gdi::*},
    System::SystemServices::SS_NOPREFIX,
    UI::{
        Accessibility::*, Controls::*, HiDpi::*, Input::KeyboardAndMouse::SetFocus,
        WindowsAndMessaging::*,
    },
};

#[derive(Debug)]
pub struct Cancelled;
impl std::fmt::Display for Cancelled {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Cancelled")
    }
}
impl std::error::Error for Cancelled {}

pub enum Action {
    Install,
    Update,
    Restore,
    Rollback,
    Remove,
}
pub fn confirm(theme: &str, action: Action, fields: &[(&str, &str)]) -> Result<()> {
    let (title, button) = match action {
        Action::Install => ("Install this plugin?", "Install plugin"),
        Action::Update => ("Update this plugin?", "Update plugin"),
        Action::Restore => ("Restore this plugin?", "Restore plugin"),
        Action::Rollback => ("Restore the previous version?", "Roll back"),
        Action::Remove => ("Remove this plugin?", "Remove plugin"),
    };
    let choice = Dialog::new(theme, title, Some(button), fields).show();
    ensure!(
        choice != -1,
        "Could not display the approval window. No changes were made."
    );
    if choice != IDYES as isize {
        return Err(Cancelled.into());
    }
    Ok(())
}

pub fn error(theme: &str, helper: bool, message: &str) {
    let title = if helper {
        "Couldn’t complete the plugin change"
    } else {
        "KPAU couldn’t start"
    };
    if Dialog::new(theme, title, None, &[("", message)]).show() == -1 {
        // Last resort for a failure creating the error window itself. Never asks for approval.
        unsafe {
            MessageBoxW(
                null_mut(),
                wide(message).as_ptr(),
                wide(title).as_ptr(),
                MB_OK | MB_ICONERROR,
            );
        }
    }
}

// Only fixed tokens can enter the ShellExecute parameter string.
pub fn mode(theme: &str) -> &'static str {
    match theme {
        "light" => "light",
        "dark" => "dark",
        _ => "system",
    }
}

pub(crate) fn dark(theme: &str) -> bool {
    match mode(theme) {
        "dark" => true,
        "light" => false,
        _ => winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER)
            .open_subkey(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize")
            .and_then(|key| key.get_value::<u32, _>("AppsUseLightTheme"))
            .is_ok_and(|v| v == 0),
    }
}

// Keep the same contrast thresholds as colors() in ui/app.js.
fn tint(rgb: u32, dark: bool) -> u32 {
    let [_, r, g, b] = rgb.to_be_bytes();
    let mut channels = [r, g, b];
    for _ in 0..24 {
        let [r, g, b] = channels.map(|c| {
            let v = f64::from(c) / 255.;
            if v <= 0.04045 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        });
        let l = 0.2126 * r + 0.7152 * g + 0.0722 * b;
        if (dark && l >= 0.51) || (!dark && l <= 0.14) {
            break;
        }
        channels = channels.map(|c| {
            let v = f64::from(c);
            (if dark {
                v + (255. - v) * 0.12
            } else {
                v * 0.88
            })
            .round() as u8
        });
    }
    let [r, g, b] = channels;
    u32::from_le_bytes([r, g, b, 0])
}
fn color(rgb: u32) -> u32 {
    rgb.swap_bytes() >> 8
}

pub(crate) fn high_contrast() -> bool {
    unsafe {
        let size = size_of::<HIGHCONTRASTW>() as u32;
        let mut hc = HIGHCONTRASTW {
            cbSize: size,
            ..Default::default()
        };
        SystemParametersInfoW(SPI_GETHIGHCONTRAST, size, (&raw mut hc).cast(), 0) != 0
            && hc.dwFlags & HCF_HIGHCONTRASTON != 0
    }
}

struct Palette {
    layer: u32,
    pane: u32,
    ink: u32,
    muted: u32,
    edge: u32,
    line: u32,
    accent: u32,
    on_accent: u32,
    red: u32,
}
impl Palette {
    fn new(dark: bool) -> Self {
        unsafe {
            if high_contrast() {
                let ink = GetSysColor(COLOR_WINDOWTEXT);
                let layer = GetSysColor(COLOR_WINDOW);
                return Self {
                    layer,
                    pane: layer,
                    ink,
                    muted: ink,
                    edge: ink,
                    line: ink,
                    accent: GetSysColor(COLOR_HIGHLIGHT),
                    on_accent: GetSysColor(COLOR_HIGHLIGHTTEXT),
                    red: ink,
                };
            }
        }
        let [layer, pane, ink, muted, edge, line, on_accent, red] = if dark {
            [
                0x192437, 0x151f31, 0xf3f6fa, 0xadbed5, 0x40536b, 0x2b3950, 0x142535, 0xffacb4,
            ]
        } else {
            [
                0xffffff, 0xf8fafe, 0x162441, 0x52627d, 0xd2dce7, 0xdfe6f1, 0xffffff, 0xab2a37,
            ]
        }
        .map(color);
        let accent = tint(
            u32::from_str_radix(accent().trim_start_matches('#'), 16).unwrap_or(0x0067c0),
            dark,
        );
        Self {
            layer,
            pane,
            ink,
            muted,
            edge,
            line,
            accent,
            on_accent,
            red,
        }
    }
}

// The three trailing WORDs select no menu, the dialog class and an empty title.
#[repr(C, align(4))]
struct Template(DLGTEMPLATE, [u16; 3]);
const GLYPH: i32 = 10;
const LABEL: i32 = 20;
const DETAIL: i32 = 30;
const HEADING: i32 = 40;
const NOTICE: i32 = 41;

const DIVIDER: i32 = 43;

struct Dialog<'a> {
    dark: bool,
    colors: Palette,
    title: &'a str,
    action: Option<&'a str>,
    fields: &'a [(&'a str, &'a str)],
    dpi: i32,
    fonts: [HFONT; 5],
}
impl Drop for Dialog<'_> {
    fn drop(&mut self) {
        for f in self.fonts {
            unsafe {
                DeleteObject(f);
            }
        }
    }
}

impl<'a> Dialog<'a> {
    fn new(
        theme: &str,
        title: &'a str,
        action: Option<&'a str>,
        fields: &'a [(&'a str, &'a str)],
    ) -> Self {
        let dark = dark(theme);
        Self {
            dark,
            colors: Palette::new(dark),
            title,
            action,
            fields,
            dpi: 96,
            fonts: [null_mut(); 5],
        }
    }
    fn px(&self, n: i32) -> i32 {
        (n * self.dpi + 48) / 96
    }
    fn show(mut self) -> isize {
        let template = Template(
            DLGTEMPLATE {
                style: WS_POPUP | WS_CAPTION | WS_SYSMENU | (DS_MODALFRAME | DS_CENTER) as u32,
                ..Default::default()
            },
            [0; 3],
        );
        unsafe {
            let previous = SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_SYSTEM_AWARE);
            self.dpi = GetDpiForSystem().max(96) as i32;
            self.fonts = [
                ("Segoe UI", 14, 400),
                ("Segoe UI Semibold", 13, 600),
                ("Segoe UI Semibold", 21, 600),
                ("Segoe MDL2 Assets", 23, 400),
                ("Consolas", 13, 400),
            ]
            .map(|(name, size, weight)| {
                CreateFontW(
                    -self.px(size),
                    0,
                    0,
                    0,
                    weight,
                    0,
                    0,
                    0,
                    DEFAULT_CHARSET as _,
                    0,
                    0,
                    CLEARTYPE_QUALITY as _,
                    0,
                    wide(name).as_ptr(),
                )
            });
            // DialogBox is synchronous. All controls and callbacks finish before self drops.
            let result = DialogBoxIndirectParamW(
                null_mut(),
                &template.0,
                null_mut(),
                Some(proc),
                (&raw const self) as isize,
            );
            if !previous.is_null() {
                SetThreadDpiAwarenessContext(previous);
            }
            result
        }
    }

    fn init(&self, h: HWND) -> Option<()> {
        let scale = |n| self.px(n);
        let approval = self.action.is_some();
        let caption = if approval {
            "KPAU  •  Administrator approval"
        } else {
            "KPAU  •  KeePass Auto Update"
        };
        let mut work = RECT::default();
        let mut frame = RECT::default();
        unsafe {
            SetWindowTextW(h, wide(caption).as_ptr());
            for (attribute, value) in [
                (DWMWA_USE_IMMERSIVE_DARK_MODE, self.dark as u32),
                (DWMWA_CAPTION_COLOR, self.colors.layer),
                (DWMWA_TEXT_COLOR, self.colors.ink),
            ] {
                DwmSetWindowAttribute(h, attribute as _, (&raw const value).cast(), 4);
            }
            if SystemParametersInfoW(SPI_GETWORKAREA, 0, (&raw mut work).cast(), 0) == 0
                || AdjustWindowRectEx(
                    &mut frame,
                    GetWindowLongW(h, GWL_STYLE) as u32,
                    0,
                    GetWindowLongW(h, GWL_EXSTYLE) as u32,
                ) == 0
            {
                return None;
            }
        }
        let dw = frame.right - frame.left;
        let dh = frame.bottom - frame.top;
        let width = scale(540).min(work.right - work.left - dw - scale(12));
        let margin = scale(24);
        let inner = width - 2 * margin;
        let available = work.bottom - work.top - dh - scale(12);
        if inner < scale(320) || self.fonts.iter().any(|f| f.is_null()) {
            return None;
        }
        let control = |id: i32,
                       class: &str,
                       text: &str,
                       style: u32,
                       font: usize,
                       x: i32,
                       y: i32,
                       w: i32,
                       height: i32| {
            unsafe {
                let child = CreateWindowExW(
                    0,
                    wide(class).as_ptr(),
                    wide(text).as_ptr(),
                    WS_CHILD | WS_VISIBLE | style,
                    x,
                    y,
                    w,
                    height,
                    h,
                    id as HMENU,
                    null_mut(),
                    null(),
                );
                if child.is_null() {
                    return None;
                }
                SendMessageW(child, WM_SETFONT, self.fonts[font] as usize, 0);
                Some(child)
            }
        };
        control(
            GLYPH,
            "STATIC",
            if approval { "\u{E83D}" } else { "\u{E7BA}" },
            SS_NOPREFIX,
            3,
            margin,
            scale(24),
            scale(29),
            scale(30),
        )?;
        let heading = if inner < scale(421) { 68 } else { 53 };
        control(
            HEADING,
            "STATIC",
            self.title,
            SS_NOPREFIX,
            2,
            margin + scale(35),
            scale(18),
            inner - scale(35),
            scale(heading - 16),
        )?;
        let mut y = scale(heading);
        if approval {
            let height = scale(if inner < scale(366) { 42 } else { 24 });
            control(
                NOTICE,
                "STATIC",
                "Only continue if you requested this exact change in KPAU.",
                SS_NOPREFIX,
                0,
                margin,
                y,
                inner,
                height,
            )?;
            y += height + scale(9);
        }
        let n = self.fields.len() as i32;
        let limit = available - scale(69);
        let label_height = if approval { scale(21) } else { 0 };
        let gap = scale(14);
        let min_height = scale(22);
        for (i, &(label, value)) in self.fields.iter().enumerate() {
            let i = i as i32;
            if !label.is_empty() {
                control(
                    LABEL + i,
                    "STATIC",
                    label,
                    SS_NOPREFIX,
                    1,
                    margin,
                    y,
                    inner,
                    label_height,
                )?;
                y += label_height;
            }
            // Read-only edit controls allow copying, wrap unbroken hashes and retain
            // keyboard scrolling even with a long path or a small work area.
            let max_height = limit - y - gap - (n - i - 1) * (label_height + min_height + gap);
            if max_height < min_height {
                return None;
            }
            let edit = control(
                DETAIL + i,
                "EDIT",
                value,
                WS_TABSTOP | (ES_MULTILINE | ES_READONLY | ES_AUTOVSCROLL) as u32,
                if label == "SHA-256" { 4 } else { 0 },
                margin,
                y,
                inner,
                min_height,
            )?;
            unsafe {
                SendMessageW(
                    edit,
                    EM_SETMARGINS,
                    (EC_LEFTMARGIN | EC_RIGHTMARGIN) as usize,
                    0,
                );
                let count = SendMessageW(edit, EM_GETLINECOUNT, 0, 0) as i32;
                let height = (count * scale(19) + scale(3)).clamp(min_height, max_height);
                if count * scale(19) > height {
                    SetWindowLongW(
                        edit,
                        GWL_STYLE,
                        GetWindowLongW(edit, GWL_STYLE) | WS_VSCROLL as i32,
                    );
                    ShowScrollBar(edit, SB_VERT, 1);
                }
                if MoveWindow(edit, margin, y, inner, height, 0) == 0 {
                    return None;
                }
                y += height + gap;
            }
        }
        y += scale(5);
        let footer = scale(64);
        control(DIVIDER, "STATIC", "", 0, 0, 0, y, width, scale(1))?;
        let right = width - margin;
        let button_style = WS_TABSTOP | (BS_NOTIFY | BS_OWNERDRAW) as u32;
        let cancel = control(
            IDCANCEL,
            "BUTTON",
            if approval { "Cancel" } else { "Close" },
            button_style,
            1,
            right - scale(94),
            y + scale(14),
            scale(94),
            scale(36),
        )?;
        if let Some(action) = self.action {
            control(
                IDYES,
                "BUTTON",
                action,
                button_style,
                1,
                right - scale(237),
                y + scale(14),
                scale(134),
                scale(36),
            )?;
        }
        let w = width + dw;
        let height = y + footer + dh;
        unsafe {
            if SetWindowPos(
                h,
                null_mut(),
                (work.right + work.left - w) / 2,
                (work.bottom + work.top - height) / 2,
                w,
                height,
                SWP_NOZORDER | SWP_NOACTIVATE,
            ) == 0
            {
                return None;
            }
            SendMessageW(h, DM_SETDEFID, IDCANCEL as usize, 0);
            SetFocus(cancel);
        }
        Some(())
    }

    fn draw_button(&self, item: &DRAWITEMSTRUCT) {
        let c = &self.colors;
        let primary = item.CtlID == IDYES as u32 || self.action.is_none();
        let label = if !primary {
            "Cancel"
        } else {
            self.action.unwrap_or("Close")
        };
        let dc = item.hDC;
        let mut rect = item.rcItem;
        unsafe {
            let saved = SaveDC(dc);
            let brush = GetStockObject(DC_BRUSH);
            SelectObject(dc, brush);
            SelectObject(dc, GetStockObject(NULL_PEN));
            SetDCBrushColor(dc, c.pane);
            FillRect(dc, &rect, brush);
            let round = |r: RECT, fill| {
                SetDCBrushColor(dc, fill);
                RoundRect(
                    dc,
                    r.left,
                    r.top,
                    r.right,
                    r.bottom,
                    self.px(16),
                    self.px(16),
                );
            };
            let focus = item.itemState & ODS_FOCUS != 0;
            round(
                rect,
                if focus {
                    c.ink
                } else if primary {
                    c.accent
                } else {
                    c.edge
                },
            );
            let border = self.px(if focus { 2 } else { 1 });
            InflateRect(&mut rect, -border, -border);
            if primary && focus {
                round(rect, c.pane);
                InflateRect(&mut rect, -self.px(1), -self.px(1));
            }
            round(rect, if primary { c.accent } else { c.layer });
            if item.itemState & ODS_SELECTED != 0 {
                OffsetRect(&mut rect, 0, self.px(1));
            }
            SelectObject(dc, self.fonts[1]);
            SetBkMode(dc, TRANSPARENT as _);
            SetTextColor(dc, if primary { c.on_accent } else { c.ink });
            DrawTextW(
                dc,
                wide(label).as_ptr(),
                -1,
                &mut rect,
                DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
            );
            RestoreDC(dc, saved);
        }
    }
}

unsafe extern "system" fn proc(h: HWND, msg: u32, w: WPARAM, l: LPARAM) -> isize {
    unsafe {
        if msg == WM_INITDIALOG {
            SetWindowLongPtrW(h, GWLP_USERDATA, l);
        }
        let Some(d) = (GetWindowLongPtrW(h, GWLP_USERDATA) as *const Dialog).as_ref() else {
            return 0;
        };
        let c = &d.colors;
        match msg {
            WM_INITDIALOG => {
                if d.init(h).is_none() {
                    EndDialog(h, -1);
                }
                // init explicitly sets keyboard focus to Cancel.
                return 0;
            }
            // Owner-drawn buttons do not change the default command themselves.
            // Enter may confirm only while the action button has keyboard focus.
            WM_COMMAND
                if w as u16 == IDYES as u16
                    && matches!((w >> 16) as u32, BN_SETFOCUS | BN_KILLFOCUS) =>
            {
                let id = if (w >> 16) as u32 == BN_SETFOCUS {
                    IDYES
                } else {
                    IDCANCEL
                };
                SendMessageW(h, DM_SETDEFID, id as usize, 0);
            }
            WM_COMMAND if w == IDCANCEL as usize || w == IDOK as usize => {
                EndDialog(h, IDCANCEL as isize);
            }
            WM_CLOSE => {
                EndDialog(h, IDCANCEL as isize);
            }
            WM_COMMAND
                if w == IDYES as usize
                    && d.action.is_some()
                    && l != 0
                    && l as HWND == GetDlgItem(h, IDYES) =>
            {
                EndDialog(h, IDYES as isize);
            }
            WM_ERASEBKGND => {
                let mut rect = RECT::default();
                GetClientRect(h, &mut rect);
                let dc = w as HDC;
                let brush = GetStockObject(DC_BRUSH);
                SetDCBrushColor(dc, c.layer);
                FillRect(dc, &rect, brush);
                rect.top = rect.bottom - d.px(64);
                SetDCBrushColor(dc, c.pane);
                FillRect(dc, &rect, brush);
            }
            WM_CTLCOLORSTATIC | WM_CTLCOLOREDIT | WM_CTLCOLORDLG => {
                let dc = w as HDC;
                let id = GetDlgCtrlID(l as HWND);
                let bg = if id == DIVIDER { c.line } else { c.layer };
                let fg = match id {
                    GLYPH if d.action.is_none() => c.red,
                    GLYPH => c.accent,
                    NOTICE | LABEL..=22 => c.muted,
                    _ => c.ink,
                };
                SetTextColor(dc, fg);
                SetBkColor(dc, bg);
                SetDCBrushColor(dc, bg);
                return GetStockObject(DC_BRUSH) as isize;
            }
            WM_DRAWITEM if (w == IDYES as usize || w == IDCANCEL as usize) && l != 0 => {
                d.draw_button(&*(l as *const DRAWITEMSTRUCT));
            }
            _ => return 0,
        }
        1
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn theme_tokens_and_contrast() {
        assert_eq!(mode("light"), "light");
        assert_eq!(mode("dark"), "dark");
        assert_eq!(mode("dark --approve"), "system");
        assert_eq!(tint(0xffffff, true), 0xffffff);
        assert_eq!(tint(0x123456, false), color(0x123456));
        assert!(tint(0, true) > color(0xaaaaaa));
        assert!(tint(0xffffff, false) < color(0x888888));
    }
}
