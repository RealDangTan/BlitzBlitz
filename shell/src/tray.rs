//! Biểu tượng ở khay hệ thống.

use blitz_core::t;
use crate::{Shell, window};
use blitz_core::wire::{Desk, Event, Go, WidgetKind};
use std::sync::Arc;
use tauri::image::Image;
use tauri::menu::{Menu, MenuBuilder, MenuItemBuilder};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Wry};

const ID: &str = "blitz";

fn menu(app: &AppHandle) -> tauri::Result<Menu<Wry>> {
    let item = |id: &str, text: &str| MenuItemBuilder::with_id(id, text).build(app);
    let menu = MenuBuilder::new(app).items(&[&item("open", t!("Mở BlitzBlitz"))?, &item("add", t!("Thêm task"))?]);
    // Linux chưa có thanh widget, xem `desk_off.rs`.
    let menu = if cfg!(target_os = "linux") { menu } else { menu.item(&item("bar", t!("Mở thanh widget"))?) };
    menu.separator()
        .item(&item("quit", t!("Thoát"))?)
        .build()
}

/// Đổi hình ở khay sang một ảnh PNG.
pub fn paint(app: &AppHandle, png: &[u8]) -> tauri::Result<()> {
    match app.tray_by_id(ID) {
        Some(tray) => tray.set_icon(Some(Image::from_bytes(png)?)),
        None => Ok(()),
    }
}

/// Dựng lại menu khi đổi ngôn ngữ.
pub fn rename(app: &AppHandle) -> tauri::Result<()> {
    match app.tray_by_id(ID) {
        Some(tray) => tray.set_menu(Some(menu(app)?)),
        None => Ok(()),
    }
}

pub fn build(shell: &Arc<Shell>) -> tauri::Result<()> {
    let app = &shell.app;
    let (picked, clicked) = (shell.clone(), shell.clone());
    let mut tray = TrayIconBuilder::with_id(ID)
        .tooltip("BlitzBlitz")
        .menu(&menu(app)?)
        .show_menu_on_left_click(false)
        .on_menu_event(move |app, e| match e.id().as_ref() {
            "open" => window::open_soon(picked.clone(), None),
            "add" => add(&picked),
            "bar" => bar(&picked),
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(move |_, e| {
            if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = e {
                window::open_soon(clicked.clone(), None);
            }
        });
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app)?;
    Ok(())
}

/// Mở hoặc đóng thanh widget ở màn hình người dùng đang nhìn.
pub fn bar(shell: &Shell) {
    send(shell, Desk::Bar);
}

pub fn note(shell: &Shell) {
    send(shell, Desk::Note);
}

/// Mở ô thêm nhanh ngay trên app đang dùng. Người dùng đã tắt ô đó, hay có app đang phủ kín màn hình, thì mở cửa sổ chính.
pub fn add(shell: &Arc<Shell>) {
    let on = shell.home().local.widget(WidgetKind::Quick).on;
    match shell.desks.main().filter(|_| on) {
        Some(label) => shell.tell_to(&label, Event::Desk(Desk::Add)),
        None => window::open_soon(shell.clone(), Some(Go::QuickAdd)),
    }
}

fn send(shell: &Shell, what: Desk) {
    if let Some(label) = shell.desks.at_cursor() {
        shell.tell_to(&label, Event::Desk(what));
    }
}
