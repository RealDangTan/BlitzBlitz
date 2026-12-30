//! `SettingsScreen`. `ui.rs` giữ đồ dùng chung; mỗi trang là một file; `desk.rs` và `phone.rs` vẽ khung của hai bản.

mod bin;
mod brain;
mod desk;
mod devices;
mod general;
mod keys;
mod links;
mod looks;
mod panels;
mod phone;
mod popups;
mod remote;
mod support;
mod tongues;
mod ui;
mod widget_list;
mod widgets;

use crate::prelude::*;
use desk::Desk;
use phone::Phone;
use ui::{Card, Ui};

/// Một mục trong danh sách trang.
#[derive(Clone, PartialEq)]
struct Entry {
    tab: Tab,
    title: &'static str,
    icon: &'static str,
    hue: &'static str,
    on: bool,
    count: String,
    /// Đường kẻ ngăn với mục trên, chỉ điện thoại có.
    rule: &'static str,
}

impl Ui {
    /// Trang đang mở. Máy tính luôn có một trang; điện thoại mở vào danh sách.
    fn page(self) -> Option<Tab> {
        self.st.page.get().or((!self.phone).then_some(Tab::General))
    }

    fn entries(self) -> Vec<Entry> {
        let count = self.bin_count();
        let page = self.page();
        // Thanh widget và phím dùng ở mọi nơi là của PC. Android chưa có widget nào, nên bản thật cũng bỏ trang đó.
        // Linux cũng chưa có lớp widget.
        let shown = |t: &Tab| !(*t == Tab::Widget && bridge::is_linux()) && (!self.touch || !(*t == Tab::Keys || *t == Tab::Widget && bridge::is_native()));
        let entry = |(i, t): (usize, Tab)| Entry {
            tab: t,
            title: t.title(),
            icon: t.icon(),
            hue: t.hue(),
            on: page == Some(t),
            count: if t == Tab::Bin && count > 0 { count.to_string() } else { String::new() },
            rule: if i > 0 { "2px solid var(--line)" } else { "0" },
        };
        Tab::ALL.into_iter().filter(shown).enumerate().map(entry).collect()
    }

    fn cards(self) -> Vec<Card> {
        match self.page() {
            Some(Tab::General) => self.general(),
            Some(Tab::Remind) => self.reminders(),
            Some(Tab::Keys) => self.keys(),
            Some(Tab::Ai) => self.brain(),
            Some(Tab::Devices) => self.devices(),
            Some(Tab::Bin) => self.bin(),
            Some(Tab::Widget) | None => Vec::new(),
        }
    }

    fn agree(self) {
        let ask = self.st.ask.get_untracked();
        self.st.ask.set(None);
        if let Some(ask) = ask {
            ask.act.call(());
        }
    }

    fn escape(self) {
        let st = self.st;
        if st.menu.with_untracked(Option::is_some) {
            st.menu.set(None);
        } else if st.setup.with_untracked(Option::is_some) {
            st.setup.set(None);
        } else if st.ask.with_untracked(Option::is_some) {
            st.ask.set(None);
        } else if st.panel.with_untracked(Option::is_some) {
            st.panel.set(None);
        }
    }
}

#[component]
pub fn SettingsScreen() -> impl IntoView {
    let app = App::here();
    let st = expect_context::<State>();
    let Frame { phone, touch, .. } = Frame::here();
    let root = NodeRef::new();
    let u = Ui { app, st, phone, touch, root };

    // Nơi khác nhờ mở một trang, như "Đăng nhập AI" trong khung chat với Zét.
    Effect::new(move |_| {
        if let Some(Go::Settings(page)) = app.go.get() {
            // Widget Flashcard trên màn hình chính của Android nhờ mở thẳng bảng tùy chỉnh của nó.
            let flash = page == WidgetKind::Flash.as_str();
            // Màn chào nhờ mở hướng dẫn nối máy, cho người muốn dùng trên nhiều máy.
            let pair = page == PAIR;
            let tab = if flash {
                Some(Tab::Widget)
            } else if pair {
                Some(Tab::Devices)
            } else {
                Tab::parse(&page)
            };
            st.open(Way::Swap, tab);
            if pair {
                u.open_pair();
            }
            if flash {
                // Điện thoại mở tấm trượt nên không cần chỗ; tablet nằm ngang thì cần.
                st.setup.set(Some((WidgetKind::Flash, Spot { x: 260.0, y: 60.0, w: 430.0 })));
            }
            app.go.set(None);
        }
    });
    // Vào trang nào thì mới hỏi phần nền những gì trang đó cần.
    let page = Memo::new(move |_| u.page());
    Effect::new(move |_| match page.get() {
        Some(Tab::Ai) => u.load_ai(),
        Some(Tab::Devices) => u.load_devices(),
        _ => {}
    });
    // Khớp xong một lượt thì danh sách máy, giờ khớp và chỗ đã dùng đều có thể đã khác.
    Effect::new(move |before: Option<SyncState>| {
        let now = app.sync.get();
        if before.is_some_and(|b| b != now) && page.get_untracked() == Some(Tab::Devices) && bridge::is_native() {
            u.load_pair();
        }
        now
    });

    let cards = Memo::new(move |_| u.cards());
    let on_key = move |e: ev::KeyboardEvent| {
        if e.key() == "Escape" {
            u.escape();
        }
    };
    // Những thứ mà `escape` đóng.
    let can_escape = move || st.menu.with(Option::is_some) || st.setup.with(Option::is_some) || st.ask.with(Option::is_some) || st.panel.with(Option::is_some);
    view! {
        <style>{SMALL}</style>
        <Screen tab="settings" root=root on_key=on_key>
            {if phone { view! { <Phone u=u cards=cards /> }.into_any() } else { view! { <Desk u=u cards=cards /> }.into_any() }}
            {back_escapes(root, can_escape)}
        </Screen>
    }
}

/// Bản vẽ rộng 1440, cao 900. Cửa sổ nhỏ hơn thì bớt lề, để không gì tràn ra ngoài.
const SMALL: &str = "[data-screen]:not([data-phone]),[data-screen]:not([data-phone])>*>nav{min-width:0!important;min-height:0!important}\
@media (max-width:1330px){.set-page{padding:20px 24px 80px!important}}";
