//! Ba mươi widget D1 tới D30 trên bản vẽ, thêm Tuần này và Bốc một việc bán trong Shop. Mỗi file một widget, ai cần sửa cái nào thì mở đúng file đó.
//!
//! Sáu điều chung cho mọi widget ở đây, theo `reports/Widget desktop giúp tập trung.md`:
//!
//! 1. Thu nhỏ được thành một thẻ con, và nép được vào mép màn hình. [`Pinned`] lo cả hai.
//! 2. Tắt được từng cái, và ẩn khi có app phủ kín màn hình.
//! 3. Vạch thay cho số nhảy từng giây.
//! 4. Người dùng đang gõ thì đợi, không chen vào.
//! 5. Đổi theo tình huống: không có gì đáng nói thì không hiện (`shown`).
//! 6. Đọc được trên nền sáng lẫn nền tối.
//!
//! Widget đang tắt thì không được dựng, nên phần tính toán của nó không tốn gì.
//!
//! Hầu hết nằm được cả trong thanh lẫn ngoài desktop ([`WidgetKind::places`]), và bật cả hai chỗ thì được dựng hai lần.
//! Vẫn là một component: [`Host::here`] cho nó biết đang ở đâu, [`State::head`] và [`Pinned`] lo phần khác nhau. Trong thanh
//! thì rộng 314 px. Thứ gì dùng chung cả cửa sổ, như tên hẹn giờ, thì hai bản phải tách nhau ra.

mod air;
mod board;
mod breather;
mod close;
mod day;
mod days;
mod dice;
mod done;
mod flow;
mod free;
mod jar;
mod line;
mod log;
mod loud;
mod mate;
mod month;
mod music;
mod now;
mod old;
mod pace;
mod park;
mod photo;
mod pile;
mod quick;
mod resume;
mod shelf;
mod soon;
mod strip;
mod three;
mod week;
mod weeks;
mod year;

use super::bar::peek;
use super::pins::{Holder, Tag, is_pinned};
use super::pomo::Host;
use super::state::{State, Thing, hosts};
use crate::prelude::*;
use blitz_core::wire::{WidgetGroup, WidgetKind};
use leptos::context::Provider;

/// Điều duy nhất cần biết khi widget đang nhỏ: chữ trên thẻ con, và trên cái tai ở mép màn hình.
#[derive(Clone, Default, PartialEq)]
pub struct Brief {
    pub icon: &'static str,
    pub hue: Word,
    /// Con số, hiện to: "42 phút". Để trống được.
    pub value: String,
    /// Mấy chữ theo sau: "đang làm".
    pub text: String,
    /// Chữ trên cái tai, dài nhất chừng 4 chữ cái: "42". Trống thì chỉ có icon.
    pub short: String,
    /// Vòng tiến độ quanh chữ của cái tai, phần trăm đã đi.
    pub ring: Option<f64>,
    /// Tô màu cả thẻ, khi có điều đáng nhìn.
    pub bright: bool,
}

impl Brief {
    /// Icon và màu quen của widget, chưa có chữ nào.
    pub fn of(kind: WidgetKind) -> Brief {
        let (icon, hue) = kind.look();
        Brief { icon, hue: hue.as_str(), ..Brief::default() }
    }

    fn say(&self, kind: WidgetKind) -> String {
        let words = [self.value.as_str(), self.text.as_str()].join(" ");
        match words.trim() {
            "" => kind.label().into(),
            words => format!("{}: {words}", kind.label()),
        }
    }
}

/// Các nút ở đầu khung của mọi widget, và chỗ cầm để kéo.
#[derive(Clone, Copy)]
pub struct Head {
    /// Đang ghim ngoài desktop, chứ không phải nằm trong thanh.
    pub float: bool,
    /// Bản trong thanh: widget này cũng đang ghim ngoài desktop.
    pub pinned: Signal<bool>,
    /// Trong thanh thì không có nút này.
    pub fold: On,
    /// Ngoài desktop là nút x, trong thanh là nút ghim.
    pub off: On,
    pub grab: On<ev::PointerEvent>,
}

impl Head {
    /// Lời mách khi rê chuột vào chỗ cầm.
    pub fn how(self) -> &'static str {
        if self.float { t!("Kéo để dời chỗ") } else { t!("Kéo ra desktop để ghim") }
    }

    /// Tên hẹn giờ của bản này. Hai bản trong một cửa sổ mà trùng tên thì hẹn của bản này xóa mất hẹn của bản kia.
    pub fn timer(self, pin: &'static str, bar: &'static str) -> &'static str {
        if self.float { pin } else { bar }
    }
}

impl State {
    pub fn head(self, kind: WidgetKind) -> Head {
        let float = Host::here() == Host::Pin;
        Head {
            float,
            pinned: if float { Signal::stored(false) } else { is_pinned(self, kind) },
            fold: if float { On::from(move |_: ev::MouseEvent| self.fold(kind, true)) } else { On::default() },
            off: On::from(move |_: ev::MouseEvent| if float { self.unpin(kind) } else { self.toggle_pin(kind) }),
            grab: On::from(move |e: ev::PointerEvent| self.lift(Thing::Widget(kind), !float, e)),
        }
    }
}

/// Các nút của một khung không có đầu đề: thu nhỏ và tắt. Trong thanh thì chỉ còn nút ghim.
#[component]
pub fn FrameTools(kind: WidgetKind, #[prop(default = 30.0)] size: f64) -> impl IntoView {
    let head = State::here().head(kind);
    view! {
        <div style="flex: none; display: flex">
            <Show when=move || head.float>
                <IconButton icon="minus" label=t!("Thu nhỏ {}", kind.label()) kind="plain" size=size glyph=glyph(size) w=3.0 on_press=head.fold />
            </Show>
            <PinTool kind=kind size=size />
        </div>
    }
}

/// Nút x của widget ghim ngoài desktop, hay nút ghim của widget nằm trong thanh.
#[component]
pub fn PinTool(kind: WidgetKind, #[prop(default = 30.0)] size: f64) -> impl IntoView {
    let Head { float, pinned, off, .. } = State::here().head(kind);
    let icon = if float { "x" } else { "pin" };
    let look = calc(move || if pinned.get() { "box" } else { "plain" });
    let label = calc(move || match float || pinned.get() {
        true => t!("Bỏ ghim {}", kind.label()),
        false => t!("Ghim {} ra desktop", kind.label()),
    });
    view! { <IconButton icon=icon label=label kind=look on=pinned size=size glyph=glyph(size) w=2.4 on_press=off /> }
}

fn glyph(size: f64) -> f64 {
    (size / 2.0).max(16.0)
}

/// Vừa bấm Enter xong một chữ. Đang gõ dở một chữ có dấu thì Enter là của bộ gõ.
pub fn is_enter(e: &ev::KeyboardEvent) -> bool {
    e.key() == "Enter" && !e.is_composing()
}

/// Khung của một widget: đứng đâu, đang được kéo, nép vào mép hay thu nhỏ. `children` là hình lúc mở ra. Trong thanh thì
/// chỉ có hình đó.
#[component]
pub fn Pinned(
    kind: WidgetKind,
    #[prop(into)] brief: Signal<Brief>,
    /// Lúc này có gì để hiện không. Không thì widget lặng lẽ biến mất, chỗ đứng vẫn được giữ.
    #[prop(into, default = true.into())]
    shown: Signal<bool>,
    children: ChildrenFn,
) -> impl IntoView {
    let s = State::here();
    let children = StoredValue::new(children);
    if Host::here() == Host::Bar {
        // Ô gõ vừa hiện ra có thể nằm khuất dưới đáy thanh.
        let typing = move |e: ev::FocusEvent| {
            if event_target::<web_sys::Element>(&e).tag_name() == "INPUT" {
                in_view(s, kind);
            }
        };
        return view! {
            <Show when=yes!(shown)>
                <div data-in-bar=kind.as_str() on:focusin=typing>{children.with_value(|c| c())}</div>
            </Show>
        }
        .into_any();
    }
    let seat = Memo::new(move |_| if shown.get() { s.pin(kind, 1) } else { None });
    let here = calc(move || seat.with(Option::is_some));
    let small = Memo::new(move |_| s.widget(kind).fold);
    let big = calc(move || !small.get());
    let tag = calc(move || {
        let b = brief.get();
        Tag { icon: b.icon, hue: b.hue, say: b.say(kind), text: b.short, ring: b.ring }
    });
    let tone = calc(move || if brief.with(|b| b.bright) { "color" } else { "white" });
    // Hiện hay ẩn theo tình huống thì vùng nhận chuột phải đo lại.
    Effect::new(move |_| {
        here.track();
        small.track();
        untrack(|| s.redraw());
    });
    view! {
        <Show when=yes!(here)>
            <Holder thing=Thing::Widget(kind) seat=seat tag=tag>
                <Show when=yes!(small)>
                    <WidgetMini icon=calc(move || brief.with(|b| b.icon.to_owned())) hue=sig!(brief.hue) value=sig!(brief.value) text=sig!(brief.text) tone=tone
                        say=calc(move || brief.with(|b| b.say(kind))) on_press=move |_: ev::MouseEvent| s.fold(kind, false) on_grab=s.head(kind).grab />
                </Show>
                <Show when=yes!(big)>
                    {children.with_value(|c| c())}
                </Show>
            </Holder>
        </Show>
    }
    .into_any()
}

/// Cuộn thanh cho thấy trọn widget này, sau khi nó vừa dài ra.
fn in_view(s: State, kind: WidgetKind) {
    s.later("peek", 40, move || peek(s, &format!("[data-in-bar=\"{}\"]", kind.as_str())));
}

/// Mọi widget của nhóm này đang ghim ngoài desktop, hay đang được kéo từ thanh ra.
#[component]
pub fn More() -> impl IntoView {
    let s = State::here();
    air::speaker(s);
    let carried = Memo::new(move |_| {
        s.carry.with(|c| match c.as_ref().map(|c| &c.thing) {
            Some(Thing::Widget(kind)) => Some(*kind),
            _ => None,
        })
    });
    let list = Memo::new(move |_| {
        // Thứ tự chọn chỗ hiện thì mỗi máy chỉ có một cái, ở lớp trên cùng của màn hình chính.
        let first = s.stage.with(|stage| stage.primary && !stage.low);
        // Nhắc to phủ lên màn hình Zét đang đứng, cùng chỗ với thẻ nhắc.
        let zet = hosts(s.app, s.stage);
        let here = |kind: WidgetKind| if kind == WidgetKind::Loud { zet } else { first || !kind.is_fixed() };
        let on = |kind: &WidgetKind| {
            let w = s.widget(*kind);
            let out = w.desk || kind.is_fixed() || carried.get() == Some(*kind);
            w.on && out && kind.group() != WidgetGroup::Main && here(*kind)
        };
        WidgetKind::ALL.into_iter().filter(on).collect::<Vec<_>>()
    });
    view! {
        <Each list=list key=|_, kind| *kind let:kind>
            {mount(kind.get_untracked())}
        </Each>
    }
}

/// Mọi widget của nhóm này đang nằm trong thanh.
#[component]
pub fn MoreInBar() -> impl IntoView {
    let s = State::here();
    let list = Memo::new(move |_| {
        let on = |kind: &WidgetKind| {
            let w = s.widget(*kind);
            w.on && w.bar && kind.places().0 && kind.group() != WidgetGroup::Main
        };
        WidgetKind::ALL.into_iter().filter(on).collect::<Vec<_>>()
    });
    view! {
        <Provider value=Host::Bar>
            <Each list=list key=|_, kind| *kind let:kind>
                {mount(kind.get_untracked())}
            </Each>
        </Provider>
    }
}

fn mount(kind: WidgetKind) -> AnyView {
    match kind {
        WidgetKind::Now => view! { <now::NowPin /> }.into_any(),
        WidgetKind::Resume => view! { <resume::ResumePin /> }.into_any(),
        WidgetKind::Pile => view! { <pile::PilePin /> }.into_any(),
        WidgetKind::Three => view! { <three::ThreePin /> }.into_any(),
        WidgetKind::Free => view! { <free::FreePin /> }.into_any(),
        WidgetKind::Dice => view! { <dice::DicePin /> }.into_any(),
        WidgetKind::Line => view! { <line::TimeLine /> }.into_any(),
        WidgetKind::Flow => view! { <flow::FlowPin /> }.into_any(),
        WidgetKind::Day => view! { <day::DayPin /> }.into_any(),
        WidgetKind::Soon => view! { <soon::SoonPin /> }.into_any(),
        WidgetKind::Week => view! { <week::WeekPin /> }.into_any(),
        WidgetKind::Days => view! { <days::DaysPin /> }.into_any(),
        WidgetKind::Pace => view! { <pace::PacePin /> }.into_any(),
        WidgetKind::Loud => view! { <loud::LoudCall /> }.into_any(),
        WidgetKind::Quick => view! { <quick::QuickBar /> }.into_any(),
        WidgetKind::Park => view! { <park::ParkPin /> }.into_any(),
        WidgetKind::Log => view! { <log::LogPin /> }.into_any(),
        WidgetKind::Shelf => view! { <shelf::ShelfPin /> }.into_any(),
        WidgetKind::Month => view! { <month::MonthPin /> }.into_any(),
        WidgetKind::Board => view! { <board::BoardPin /> }.into_any(),
        WidgetKind::Break => view! { <breather::Breather /> }.into_any(),
        WidgetKind::Mate => view! { <mate::MatePin /> }.into_any(),
        WidgetKind::Sound => view! { <air::AirPin /> }.into_any(),
        WidgetKind::Music => view! { <music::MusicPin /> }.into_any(),
        WidgetKind::Done => view! { <done::DonePin /> }.into_any(),
        WidgetKind::Jar => view! { <jar::JarPin /> }.into_any(),
        WidgetKind::Old => view! { <old::OldPin /> }.into_any(),
        WidgetKind::Close => view! { <close::ClosePin /> }.into_any(),
        WidgetKind::Year => view! { <year::YearPin /> }.into_any(),
        WidgetKind::Weeks => view! { <weeks::WeeksPin /> }.into_any(),
        WidgetKind::Strip => view! { <strip::IsleShore /> }.into_any(),
        WidgetKind::Photo => view! { <photo::PhotoPin /> }.into_any(),
        // Bảy widget có từ đầu nằm ở `pins.rs`, `zet.rs` và trong thanh.
        WidgetKind::Note
        | WidgetKind::Today
        | WidgetKind::Pomo
        | WidgetKind::Habit
        | WidgetKind::Zet
        | WidgetKind::Game
        | WidgetKind::Isle => ().into_any(),
    }
}
