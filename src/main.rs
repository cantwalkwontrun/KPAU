#![windows_subsystem = "windows"]
mod background;
mod bundle;
mod catalogue;
mod install;
mod inventory;
mod manager;
mod recovery;
mod scheduler;
mod self_update;
mod source;
mod tray;
mod tray_menu;
mod windows;
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use std::{env, sync::mpsc, thread};
use tao::{
    dpi::LogicalSize,
    event::{Event, WindowEvent},
    event_loop::ControlFlow,
    platform::{run_return::EventLoopExtRunReturn, windows::WindowBuilderExtWindows},
    window::{Icon, WindowBuilder},
};
use tray::Event as DesktopEvent;
use wry::{NewWindowResponse, WebContext, WebViewBuilder, WebViewBuilderExtWindows};
fn html() -> String {
    include_str!("../ui/app.html")
        .replace("/*STYLE*/", include_str!("../ui/style.css"))
        .replace("/*SCRIPT*/", include_str!("../ui/app.js"))
        .replace("<!--LOGO-->", include_str!("../ui/logo.svg"))
}
fn run() -> Result<()> {
    let args: Vec<_> = env::args().collect();
    let theme = args.get(3).map_or("system", String::as_str);
    if args.get(1).map(String::as_str) == Some("--approve-bundle") {
        return bundle::approve(args.get(2).context("Missing bundle data")?, theme);
    }
    if args.get(1).map(String::as_str) == Some("--approve") {
        return windows::approve(args.get(2).context("Missing approval data")?, theme);
    }
    if args.get(1).map(String::as_str) == Some("--remove-plugin") {
        return windows::approve_removal(args.get(2).context("Missing removal data")?, theme);
    }
    let dir = manager::data_dir()?;
    if args.get(1).map(String::as_str) == Some("--scheduled") {
        manager::dispatch(&dir, &json!({"op":"scheduled"}))?;
        return Ok(());
    }
    ensure!(args.len() == 1, "Unknown launch option");
    let Some((desktop_lock, mut events)) = tray::desktop(&dir)? else {
        return Ok(());
    };
    let mut tray_icon = tray::Tray::new(&events).ok();
    let proxy = events.create_proxy();
    let menu_proxy = events.create_proxy();
    let icon = Icon::from_rgba(include_bytes!("../ui/logo.rgba").to_vec(), 64, 64)?;
    let window = WindowBuilder::new()
        .with_window_classname(tray::CLASS)
        .with_title("KPAU  •  KeePass Auto Update")
        .with_inner_size(LogicalSize::new(1140., 780.))
        .with_min_inner_size(LogicalSize::new(810., 560.))
        .with_window_icon(Some(icon))
        .build(&events)?;
    let mut ctx = WebContext::new(Some(dir.join("WebView")));
    let inflight = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let busy = inflight.clone();
    let has_draft = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let draft = has_draft.clone();
    let window_proxy = events.create_proxy();
    let worker_draft = has_draft.clone();
    let (tx, rx) = mpsc::sync_channel::<String>(2);
    let _worker = thread::Builder::new()
        .name("KPAU worker".into())
        .spawn(move || {
            for body in rx {
                if body == "discard:install" {
                    install::discard();
                    bundle::discard();
                    continue;
                }
                let mut installing = false;
                let result = (|| -> Result<Value> {
                    let q: Value = serde_json::from_str(&body)?;
                    ensure!(
                        !matches!(q["op"].as_str(), Some("scheduled" | "approve")),
                        "Unavailable command"
                    );
                    installing = q["op"] == "appInstall";
                    ensure!(
                        !installing || !worker_draft.load(std::sync::atomic::Ordering::Acquire),
                        "Save or discard your settings before updating KPAU."
                    );
                    manager::dispatch(&dir, &q)
                })()
                .unwrap_or_else(|e| json!({"error":format!("{e:#}")}));
                if installing && let Some(digest) = result["restart"].as_str() {
                    let _ = proxy.send_event(DesktopEvent::Restart(digest.to_owned()));
                    break;
                }
                let ready = result["state"]["items"].as_array().map(|items| {
                    items
                        .iter()
                        .filter(|x| x["pending"] == true || x["newer"] == true)
                        .count()
                });
                let theme = ["state", "preferences", "saved"]
                    .into_iter()
                    .find_map(|key| result[key]["theme"].as_str())
                    .map(windows::dialogs::mode);
                if proxy
                    .send_event(DesktopEvent::Response(result.to_string(), ready, theme))
                    .is_err()
                {
                    break;
                }
            }
        })?;
    let web = WebViewBuilder::new_with_web_context(&mut ctx)
        .with_custom_protocol("kpau".into(), |_, request| {
            if request.uri().path() != "/" {
                return wry::http::Response::builder()
                    .status(404)
                    .body(Vec::new().into())
                    .unwrap();
            }
            wry::http::Response::builder()
                .header("Content-Type", "text/html; charset=utf-8")
                .header("Cache-Control", "no-store")
                .body(html().into_bytes().into())
                .unwrap()
        })
        .with_url("kpau://localhost/")
        .with_background_color((244, 246, 250, 255))
        .with_devtools(false)
        .with_browser_accelerator_keys(false)
        .with_default_context_menus(false)
        .with_navigation_handler(|url| url == "http://kpau.localhost/")
        .with_new_window_req_handler(|_, _| NewWindowResponse::Deny)
        .with_ipc_handler(move |q| {
            if q.uri() != "http://kpau.localhost/" {
                return;
            }
            match q.body().as_str() {
                "draft:on" | "draft:off" => {
                    draft.store(q.body() == "draft:on", std::sync::atomic::Ordering::Release);
                    return;
                }
                "discard:install" => {
                    let _ = tx.try_send(q.into_body());
                    return;
                }
                "tray:show" => {
                    let _ = window_proxy.send_event(DesktopEvent::Open);
                    return;
                }
                "discard:close" => {
                    let _ = window_proxy.send_event(DesktopEvent::Discard);
                    return;
                }
                _ => {}
            }
            if q.body().len() < 60000 && tx.try_send(q.into_body()).is_ok() {
                busy.store(true, std::sync::atomic::Ordering::Release);
            }
        })
        .build(&window)?;
    let mut restart = None;
    events.run_return(|event, _, flow| {
        *flow = ControlFlow::Wait;
        match event {
            Event::UserEvent(DesktopEvent::Restart(digest)) => {
                restart = Some(digest);
                *flow = ControlFlow::Exit;
            }
            Event::UserEvent(DesktopEvent::Discard) => {
                if !inflight.load(std::sync::atomic::Ordering::Acquire) {
                    *flow = ControlFlow::Exit
                }
            }
            Event::UserEvent(DesktopEvent::Menu(x, y)) => {
                if let Some(action) = tray_icon.as_ref().and_then(|tray| tray.popup(x, y)) {
                    let _ = menu_proxy.send_event(action);
                }
            }
            Event::UserEvent(DesktopEvent::Response(s, ready, theme)) => {
                if let Some(tray) = &mut tray_icon {
                    tray.update(ready, theme);
                }
                inflight.store(false, std::sync::atomic::Ordering::Release);
                let _ = web.evaluate_script(&format!("window.receive({s})"));
            }
            Event::UserEvent(DesktopEvent::Open) => tray::show(&window),
            Event::UserEvent(DesktopEvent::PluginsFolder) => {
                // Leave the desktop hidden when Explorer opens successfully.
                let _ = web.evaluate_script("window.trayAction?.('openPlugins')");
            }
            Event::UserEvent(
                command @ (DesktopEvent::Updates | DesktopEvent::Check | DesktopEvent::Settings),
            ) => {
                tray::show(&window);
                let script = match command {
                    DesktopEvent::Check => "window.trayAction?.('check')",
                    DesktopEvent::Settings => "window.trayAction?.('settings')",
                    _ => "window.trayAction?.('updates')",
                };
                let _ = web.evaluate_script(script);
            }
            Event::WindowEvent {
                event: WindowEvent::Resized(_),
                ..
            } if window.is_minimized() => {
                if let Some(tray) = &tray_icon {
                    tray.hide(&window);
                }
            }
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } if tray_icon.as_ref().is_some_and(|tray| tray.hide(&window)) => {}
            Event::UserEvent(DesktopEvent::Quit)
            | Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                if inflight.load(std::sync::atomic::Ordering::Acquire)
                    || has_draft.load(std::sync::atomic::Ordering::Acquire)
                {
                    tray::show(&window);
                }
                if !inflight.load(std::sync::atomic::Ordering::Acquire) {
                    if has_draft.load(std::sync::atomic::Ordering::Acquire) {
                        let _ = web.evaluate_script("window.confirmClose()");
                    } else {
                        *flow = ControlFlow::Exit
                    }
                } else {
                    let _ = web
                        .evaluate_script("toast('Please wait for KPAU to finish this operation.')");
                }
            }
            Event::LoopDestroyed => {
                drop(tray_icon.take());
            }
            _ => {}
        }
    });
    if let Some(digest) = restart {
        // Release the WebView and single-instance lock before starting the
        // verified replacement. Never relaunch a path supplied by the UI.
        drop(web);
        drop(ctx);
        drop(window);
        drop(desktop_lock);
        self_update::restart(&digest)?;
    }
    Ok(())
}
fn main() {
    if let Err(e) = run() {
        if e.is::<windows::dialogs::Cancelled>() {
            std::process::exit(2)
        }
        let command = env::args().nth(1);
        if command.as_deref() != Some("--scheduled") {
            let helper = matches!(
                command.as_deref(),
                Some("--approve" | "--remove-plugin" | "--approve-bundle")
            );
            // The elevated process never loads the desktop settings.
            let theme = if helper {
                env::args().nth(3)
            } else {
                manager::data_dir()
                    .and_then(|dir| manager::State::load(&dir))
                    .ok()
                    .map(|s| s.theme)
            };
            windows::dialogs::error(
                theme.as_deref().unwrap_or("system"),
                helper,
                &format!("{e:#}"),
            );
        }
        std::process::exit(1)
    }
}
#[cfg(test)]
mod tests;
