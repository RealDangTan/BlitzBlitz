//! Menu chuột phải của Zét.

use super::state::{Pop, State};
use crate::prelude::*;
use blitz_core::wire::{Go, Size, WidgetKind};

/// Bề ngang của menu, và chiều cao tính dư một chút để nó luôn nằm trọn trong màn.
const SIZE: (f64, f64) = (222.0, 374.0);

impl State {
    pub fn open_zet_menu(self, e: ev::MouseEvent) {
        e.prevent_default();
        if !untrack(|| self.has_zet()) {
            return;
        }
        self.close_pop();
        self.pop.set(Some(Pop::Menu((e.client_x() as f64, e.client_y() as f64))));
        self.wake();
        self.take_focus();
    }

    fn turn_off_zet(self) {
        let turn = move |on: bool| self.tune(WidgetKind::Zet, |w| w.on = on);
        turn(false);
        self.offer_undo(t!("Đã tắt Zét. Bật lại trong Cài đặt, mục Widget"), move || turn(true));
    }
}

#[component]
pub fn ZetMenu(at: (f64, f64)) -> impl IntoView {
    let s = State::here();
    // Chọn gì thì menu cũng đóng.
    let item = move |label: &str, icon: &str, f: Box<dyn Fn() + Send + Sync>| {
        MenuItem::new(label, icon, move |_| {
            s.close_pop();
            f();
        })
    };
    let items = calc(move || {
        let now = s.widget(WidgetKind::Zet).options;
        let size = |label: &str, size: Size| item(label, "", Box::new(move || s.tune(WidgetKind::Zet, |w| w.options.size = size))).on(now.size == size);
        let walk = item(t!("Đi dạo"), "footprints", Box::new(move || s.tune(WidgetKind::Zet, |w| w.options.walk = !w.options.walk)));
        vec![
            item(t!("Mở Inbox"), "inbox", Box::new(move || s.toggle_inbox())),
            item(t!("Cài đặt của Zét"), "settings", Box::new(move || s.open_main(Go::Settings("widget".into())))),
            MenuItem::head(t!("Cỡ")),
            size(t!("Nhỏ"), Size::Small),
            size(t!("Vừa"), Size::Medium),
            size(t!("Lớn"), Size::Large),
            MenuItem::head(t!("Trên desktop")),
            if now.walk { walk.with_sub(t!("Khi đứng trên taskbar")).on(true) } else { walk },
            item(t!("Tắt Zét"), "eye-off", Box::new(move || s.turn_off_zet())),
        ]
    });
    let look = calc(move || {
        let (x, y) = s.stage.get().menu(at, SIZE);
        format!("position: absolute; left: {x}px; top: {y}px; width: {}px; z-index: 46; animation: bz-drop .14s ease", SIZE.0)
    });
    view! {
        <div class="hit" data-pop style=look>
            <Menu label=t!("Zét") items=items dense=true />
        </div>
    }
}
