//! Native popup tracking keeps keyboard navigation, capture and dismissal in Windows.
use crate::{tray::Event, windows::dialogs};
use std::{
    cell::Cell,
    ptr::{null, null_mut},
};
use windows_sys::{
    Win32::{
        Foundation::*,
        Graphics::Gdi::*,
        UI::{Controls::*, HiDpi::*, Shell::*, WindowsAndMessaging::*},
    },
    w,
};

fn scaled(dip: i32, dpi: u32) -> i32 {
    (dip * dpi as i32 + 48) / 96
}

// Anchor to the nearest reserved edge, including clicks inside the overflow
// panel. Leave eight physical pixels plus the two-pixel native frame we clip.
fn anchor(mut p: POINT, work: RECT, screen: RECT) -> (POINT, u32) {
    let mut flags = TPM_WORKAREA | TPM_RIGHTBUTTON | TPM_RETURNCMD;
    let gap = 8;
    let edges = [
        (
            ABE_BOTTOM,
            work.bottom < screen.bottom,
            p.y.abs_diff(work.bottom),
        ),
        (ABE_TOP, work.top > screen.top, p.y.abs_diff(work.top)),
        (ABE_LEFT, work.left > screen.left, p.x.abs_diff(work.left)),
        (
            ABE_RIGHT,
            work.right < screen.right,
            p.x.abs_diff(work.right),
        ),
    ];
    let edge = edges
        .into_iter()
        .filter(|(_, reserved, _)| *reserved)
        .min_by_key(|(_, _, distance)| *distance)
        .map_or(ABE_BOTTOM, |(edge, _, _)| edge);
    match edge {
        ABE_LEFT => p.x = work.left,
        ABE_RIGHT => p.x = work.right,
        ABE_TOP => p.y = work.top,
        _ => p.y = work.bottom,
    }
    for (v, lo, hi, align) in [
        (&mut p.x, work.left, work.right, TPM_RIGHTALIGN),
        (&mut p.y, work.top, work.bottom, TPM_BOTTOMALIGN),
    ] {
        if hi <= lo {
            continue;
        }
        let half = (hi - lo) / 2;
        if *v >= lo + half {
            flags |= align;
        }
        let margin = gap.min(half);
        *v = (*v).clamp(lo + margin, hi - margin);
    }
    (p, flags)
}

fn reserve(work: &mut RECT, screen: RECT, edge: u32, bar: RECT) {
    let width = bar.right - bar.left;
    let height = bar.bottom - bar.top;
    match edge {
        ABE_BOTTOM => work.bottom = work.bottom.min(screen.bottom - height),
        ABE_TOP => work.top = work.top.max(screen.top + height),
        ABE_RIGHT => work.right = work.right.min(screen.right - width),
        ABE_LEFT => work.left = work.left.max(screen.left + width),
        _ => {}
    }
}

fn placement(p: POINT) -> (POINT, u32) {
    unsafe {
        let monitor = MonitorFromPoint(p, MONITOR_DEFAULTTONEAREST);
        let mut info = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if GetMonitorInfoW(monitor, &mut info) != 0 {
            // Auto-hidden bars can slide over rcWork. Reserve their full thickness
            // even if the taskbar has already started sliding away from the click.
            for edge in [ABE_BOTTOM, ABE_TOP, ABE_LEFT, ABE_RIGHT] {
                let mut data = APPBARDATA {
                    cbSize: size_of::<APPBARDATA>() as u32,
                    uEdge: edge,
                    rc: info.rcMonitor,
                    ..Default::default()
                };
                let bar = SHAppBarMessage(ABM_GETAUTOHIDEBAREX, &mut data) as HWND;
                let mut r = RECT::default();
                if !bar.is_null() && GetWindowRect(bar, &mut r) != 0 {
                    reserve(&mut info.rcWork, info.rcMonitor, edge, r);
                }
            }
        } else {
            return (
                p,
                TPM_WORKAREA | TPM_RIGHTBUTTON | TPM_RETURNCMD | TPM_BOTTOMALIGN,
            );
        }
        anchor(p, info.rcWork, info.rcMonitor)
    }
}

// Menu IDs are one-based positions. Keep labels, icons and dispatch in sync
// for both owner-drawn and standard high-contrast menus.
type Item = (&'static str, u16, Option<Event>);
const DIVIDER: Item = ("", 0, None);
const ITEMS: [Item; 8] = [
    ("Open KPAU", 0xe8a7, Some(Event::Open)),
    ("Check for updates", 0xe72c, Some(Event::Check)),
    ("View updates", 0xe896, Some(Event::Updates)),
    DIVIDER,
    ("Open Plugins folder", 0xed25, Some(Event::PluginsFolder)),
    ("Settings", 0xe713, Some(Event::Settings)),
    DIVIDER,
    ("Quit KPAU", 0xe711, Some(Event::Quit)),
];
const LAST: u32 = ITEMS.len() as u32;

fn labels(count: usize) -> [Vec<u16>; ITEMS.len()] {
    ITEMS.map(|(text, _, event)| {
        let mut label: Vec<u16> = text.encode_utf16().collect();
        if count > 0 && matches!(event, Some(Event::Updates)) {
            label.extend(format!(" ({count})").encode_utf16());
        }
        label.push(0);
        label
    })
}

fn selected(id: i32) -> Option<Event> {
    let index = usize::try_from(id).ok()?.checked_sub(1)?;
    let (_, _, command) = ITEMS.into_iter().nth(index)?;
    command
}

struct Style {
    dpi: u32,
    font: HFONT,
    icons: HFONT,
    background: HBRUSH,
    ink: u32,
    hover: u32,
    line: u32,
    width: u32,
    row: u32,
    labels: [Vec<u16>; ITEMS.len()],
    rounded: Cell<bool>,
}
impl Drop for Style {
    fn drop(&mut self) {
        unsafe {
            for resource in [self.font, self.icons, self.background] {
                if !resource.is_null() {
                    DeleteObject(resource);
                }
            }
        }
    }
}
impl Style {
    fn new(dpi: u32, theme: &str, labels: [Vec<u16>; ITEMS.len()]) -> Option<Self> {
        if dialogs::high_contrast() {
            return None;
        }
        let (bg, ink, hover, line) = if dialogs::dark(theme) {
            (0x202020, 0xf6f6f6, 0x393939, 0x383838)
        } else {
            (0xfafafa, 0x191919, 0xe9e9e9, 0xdedede)
        };
        unsafe {
            let mut metrics = NONCLIENTMETRICSW {
                cbSize: size_of::<NONCLIENTMETRICSW>() as u32,
                ..Default::default()
            };
            if SystemParametersInfoForDpi(
                SPI_GETNONCLIENTMETRICS,
                metrics.cbSize,
                (&raw mut metrics).cast(),
                0,
                dpi,
            ) == 0
            {
                return None;
            }
            let mut icon = LOGFONTW {
                lfHeight: -scaled(16, dpi),
                ..Default::default()
            };
            for (slot, c) in icon
                .lfFaceName
                .iter_mut()
                .zip("Segoe MDL2 Assets".encode_utf16())
            {
                *slot = c;
            }
            let mut style = Self {
                dpi,
                font: CreateFontIndirectW(&metrics.lfMenuFont),
                icons: CreateFontIndirectW(&icon),
                background: CreateSolidBrush(bg),
                ink,
                hover,
                line,
                width: scaled(190, dpi) as u32,
                row: scaled(36, dpi) as u32,
                labels,
                rounded: Cell::new(false),
            };
            if style.font.is_null() || style.icons.is_null() || style.background.is_null() {
                return None;
            }
            let dc = CreateCompatibleDC(null_mut());
            if dc.is_null() {
                return None;
            }
            let old = SelectObject(dc, style.font);
            for label in &style.labels {
                let mut size = SIZE::default();
                if GetTextExtentPoint32W(dc, label.as_ptr(), label.len() as i32 - 1, &mut size) != 0
                {
                    style.width = style.width.max((size.cx + scaled(62, dpi)) as u32);
                    style.row = style.row.max((size.cy + scaled(14, dpi)) as u32);
                }
            }
            SelectObject(dc, old);
            DeleteDC(dc);
            Some(style)
        }
    }
    fn padding(&self, id: u32) -> (i32, i32) {
        match id {
            1 => (scaled(5, self.dpi), 0),
            LAST => (0, scaled(5, self.dpi)),
            _ => (0, 0),
        }
    }
    fn draw(&self, item: &DRAWITEMSTRUCT) {
        let dc = item.hDC;
        let mut r = item.rcItem;
        let px = |n| scaled(n, self.dpi);
        let index = (item.itemID - 1) as usize;
        let (top, bottom) = self.padding(item.itemID);
        unsafe {
            let saved = SaveDC(dc);
            if saved == 0 {
                return;
            }
            FillRect(dc, &r, self.background);
            let brush = GetStockObject(DC_BRUSH);
            if ITEMS[index].2.is_none() {
                SetDCBrushColor(dc, self.line);
                let y = (r.top + r.bottom) / 2;
                let line = RECT {
                    left: r.left + px(14),
                    right: r.right - px(14),
                    top: y,
                    bottom: y + px(1),
                };
                FillRect(dc, &line, brush);
                RestoreDC(dc, saved);
                return;
            }
            r.top += top;
            r.bottom -= bottom;
            if item.itemState & ODS_SELECTED != 0 {
                SelectObject(dc, brush);
                SelectObject(dc, GetStockObject(NULL_PEN));
                SetDCBrushColor(dc, self.hover);
                RoundRect(
                    dc,
                    r.left + px(6),
                    r.top + px(1),
                    r.right - px(6),
                    r.bottom - px(1),
                    px(9),
                    px(9),
                );
            }
            SetBkMode(dc, TRANSPARENT as i32);
            SetTextColor(dc, self.ink);
            let format = DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX;
            let glyph = ITEMS[index].1;
            SelectObject(dc, self.icons);
            let mut icon = RECT {
                left: r.left + px(11),
                right: r.left + px(37),
                ..r
            };
            DrawTextW(dc, &glyph, 1, &mut icon, format | DT_CENTER);
            SelectObject(dc, self.font);
            r.left += px(45);
            DrawTextW(dc, self.labels[index].as_ptr(), -1, &mut r, format);
            RestoreDC(dc, saved);
        }
    }
}

// Clip only this menu's own window, leaving the native shadow and input handling.
unsafe extern "system" fn round_popup(hwnd: HWND, param: LPARAM) -> i32 {
    unsafe {
        let mut name = [0u16; 16];
        let mut rect = RECT::default();
        if GetClassNameW(hwnd, name.as_mut_ptr(), 16) == 6
            && name[..6].iter().copied().eq("#32768".encode_utf16())
            && SendMessageW(hwnd, MN_GETHMENU, 0, 0) == param
            && GetWindowRect(hwnd, &mut rect) != 0
        {
            let d = scaled(16, GetDpiForWindow(hwnd).max(96));
            let region = CreateRoundRectRgn(
                2,
                2,
                rect.right - rect.left - 1,
                rect.bottom - rect.top - 1,
                d,
                d,
            );
            if !region.is_null() && SetWindowRgn(hwnd, region, 0) == 0 {
                DeleteObject(region);
            }
            return 0;
        }
        1
    }
}

unsafe extern "system" fn owner_proc(
    hwnd: HWND,
    msg: u32,
    wp: WPARAM,
    lp: LPARAM,
    _id: usize,
    data: usize,
) -> LRESULT {
    // The owner is private to the synchronous TrackPopupMenu call. Its subclass
    // is removed before the style, fonts or menu can be dropped.
    unsafe {
        let style = &*(data as *const Style);
        if msg == WM_MEASUREITEM && wp == 0 && lp != 0 {
            let m = &mut *(lp as *mut MEASUREITEMSTRUCT);
            if m.CtlType == ODT_MENU && (1..=LAST).contains(&m.itemID) {
                let (top, bottom) = style.padding(m.itemID);
                m.itemWidth = style.width;
                m.itemHeight = if ITEMS[m.itemID as usize - 1].2.is_none() {
                    scaled(11, style.dpi) as u32
                } else {
                    style.row + (top + bottom) as u32
                };
                return 1;
            }
        }
        if msg == WM_DRAWITEM && wp == 0 && lp != 0 {
            let item = &*(lp as *const DRAWITEMSTRUCT);
            if item.CtlType == ODT_MENU && (1..=LAST).contains(&item.itemID) {
                if !style.rounded.replace(true) {
                    EnumThreadWindows(
                        windows_sys::Win32::System::Threading::GetCurrentThreadId(),
                        Some(round_popup),
                        item.hwndItem as LPARAM,
                    );
                }
                style.draw(item);
                return 1;
            }
        }
        DefSubclassProc(hwnd, msg, wp, lp)
    }
}

pub fn show(x: i32, y: i32, theme: &str, count: usize) -> Option<Event> {
    let labels = labels(count);
    unsafe {
        // A temporary owner on the clicked display picks up that monitor's DPI,
        // even when the desktop window is hidden on another display.
        let owner = CreateWindowExW(
            WS_EX_TOOLWINDOW,
            w!("STATIC"),
            null(),
            WS_POPUP,
            x,
            y,
            1,
            1,
            null_mut(),
            null_mut(),
            null_mut(),
            null(),
        );
        if owner.is_null() {
            return Some(Event::Open);
        }
        let menu = CreatePopupMenu();
        if menu.is_null() {
            DestroyWindow(owner);
            return Some(Event::Open);
        }
        let dpi = GetDpiForWindow(owner).max(96);
        let style = Style::new(dpi, theme, labels.clone());
        let custom = style.as_ref().is_some_and(|s| {
            let info = MENUINFO {
                cbSize: size_of::<MENUINFO>() as u32,
                fMask: MIM_BACKGROUND,
                hbrBack: s.background,
                ..Default::default()
            };
            SetWindowSubclass(owner, Some(owner_proc), 1, std::ptr::from_ref(s) as usize) != 0
                && SetMenuInfo(menu, &info) != 0
        });
        let mut ok = true;
        for (i, label) in labels.iter().enumerate() {
            let id = i + 1;
            if ITEMS[i].2.is_none() {
                let separator = MENUITEMINFOW {
                    cbSize: size_of::<MENUITEMINFOW>() as u32,
                    fMask: MIIM_FTYPE | MIIM_ID,
                    fType: MFT_SEPARATOR | if custom { MFT_OWNERDRAW } else { 0 },
                    wID: id as u32,
                    ..Default::default()
                };
                ok &= InsertMenuItemW(menu, i as u32, 1, &separator) != 0;
                continue;
            }
            // Retain real strings for assistive technology even with custom paint.
            ok &= AppendMenuW(menu, MF_STRING, id, label.as_ptr()) != 0;
            if custom {
                let info = MENUITEMINFOW {
                    cbSize: size_of::<MENUITEMINFOW>() as u32,
                    fMask: MIIM_FTYPE,
                    fType: MFT_OWNERDRAW,
                    ..Default::default()
                };
                ok &= SetMenuItemInfoW(menu, id as u32, 0, &info) != 0;
            }
        }
        let choice = if ok {
            let (p, flags) = placement(POINT { x, y });
            SetForegroundWindow(owner);
            let cmd = TrackPopupMenu(menu, flags, p.x, p.y, 0, owner, null());
            PostMessageW(owner, WM_NULL, 0, 0);
            cmd
        } else {
            1
        };
        RemoveWindowSubclass(owner, Some(owner_proc), 1);
        DestroyMenu(menu);
        DestroyWindow(owner);
        selected(choice)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tray_commands_keep_labels_and_dispatch_together() {
        let rows = labels(2);
        let names = rows.map(|r| String::from_utf16(&r[..r.len() - 1]).unwrap());
        assert_eq!(
            names,
            [
                "Open KPAU",
                "Check for updates",
                "View updates (2)",
                "",
                "Open Plugins folder",
                "Settings",
                "",
                "Quit KPAU"
            ]
        );
        assert_eq!(
            labels(0)[2],
            "View updates\0".encode_utf16().collect::<Vec<_>>()
        );
        assert!(matches!(selected(1), Some(Event::Open)));
        assert!(matches!(selected(2), Some(Event::Check)));
        assert!(matches!(selected(3), Some(Event::Updates)));
        assert!(matches!(selected(5), Some(Event::PluginsFolder)));
        assert!(matches!(selected(6), Some(Event::Settings)));
        assert!(matches!(selected(8), Some(Event::Quit)));
        for id in [-1, 0, 4, 7, 9] {
            assert!(selected(id).is_none());
        }
    }

    #[test]
    fn anchors_overflow_clicks_to_each_reserved_edge_on_secondary_displays() {
        let work = RECT {
            left: -1920,
            top: -1080,
            right: -48,
            bottom: -60,
        };
        let click = POINT { x: -200, y: -220 };
        for (screen, x, y, align) in [
            (RECT { bottom: 0, ..work }, -200, -68, TPM_BOTTOMALIGN),
            (RECT { top: -1140, ..work }, -200, -1072, TPM_TOPALIGN),
            (
                RECT {
                    left: -1980,
                    ..work
                },
                -1912,
                -220,
                TPM_LEFTALIGN,
            ),
            (RECT { right: 0, ..work }, -56, -220, TPM_RIGHTALIGN),
        ] {
            let (p, flags) = anchor(click, work, screen);
            assert_eq!((p.x, p.y), (x, y));
            assert_eq!(
                flags
                    & if y == click.y {
                        TPM_RIGHTALIGN
                    } else {
                        TPM_BOTTOMALIGN
                    },
                align
            );
            assert_ne!(flags & TPM_WORKAREA, 0);
        }
    }

    #[test]
    fn keeps_the_same_physical_gap_for_different_taskbar_sizes() {
        let screen = RECT {
            left: 0,
            top: 0,
            right: 1920,
            bottom: 1080,
        };
        for height in [40, 48, 72, 96] {
            let work = RECT {
                bottom: 1080 - height,
                ..screen
            };
            for y in [1070, 920, 760] {
                let (p, flags) = anchor(POINT { x: 1650, y }, work, screen);
                assert_eq!((p.x, p.y), (1650, work.bottom - 8));
                assert_ne!(flags & TPM_BOTTOMALIGN, 0);
            }
        }
    }

    #[test]
    fn reserves_sliding_taskbar_once_even_if_partially_hidden() {
        let screen = RECT {
            left: 0,
            top: 0,
            right: 1920,
            bottom: 1080,
        };
        let mut work = screen;
        work.bottom -= 2;
        let bar = RECT {
            left: 0,
            top: 1078,
            right: 1920,
            bottom: 1126,
        };
        reserve(&mut work, screen, ABE_BOTTOM, bar);
        reserve(&mut work, screen, ABE_BOTTOM, bar);
        assert_eq!(work.bottom, 1032);
        let (p, _) = anchor(POINT { x: 1900, y: 1076 }, work, screen);
        assert_eq!(p.y, 1024);
        let side = RECT {
            left: -54,
            top: 0,
            right: 2,
            bottom: 1080,
        };
        reserve(&mut work, screen, ABE_LEFT, side);
        assert_eq!(work.left, 56);
    }
}
