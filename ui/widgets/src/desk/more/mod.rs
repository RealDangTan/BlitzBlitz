//! Ba mươi widget D1 tới D30 trên bản vẽ. Mỗi file một widget, ai cần sửa cái nào thì mở đúng file đó.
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

mod air;
mod board;
mod breather;
mod close;
mod day;
mod days;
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
mod weeks;
mod year;

use super::pins::{Holder, Tag};
use super::state::{State, Thing, hosts};
use crate::prelude::*;
use blitz_core::wire::{WidgetGroup, WidgetKind};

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

/// Ba việc ở đầu khung của mọi widget: thu nhỏ, tắt, và cầm để kéo.
#[derive(Clone, Copy)]
pub struct Head {
    pub fold: On,
    pub off: On,
    pub grab: On<ev::PointerEvent>,
}

impl State {
    pub fn head(self, kind: WidgetKind) -> Head {
        Head {
            fold: On::from(move |_: ev::MouseEvent| self.fold(kind, true)),
            off: On::from(move |_: ev::MouseEvent| self.unpin(kind)),
            grab: On::from(move |e: ev::PointerEvent| self.lift(Thing::Widget(kind), false, e)),
        }
    }
}

/// Vừa bấm Enter xong một chữ. Đang gõ dở một chữ có dấu thì Enter là của bộ gõ.
pub fn is_enter(e: &ev::KeyboardEvent) -> bool {
    e.key() == "Enter" && !e.is_composing()
}

/// Khung của một widget: đứng đâu, đang được kéo, nép vào mép hay thu nhỏ. `children` là hình lúc mở ra.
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
    let seat = Memo::new(move |_| if shown.get() { s.pin(kind, 1) } else { None });
    let here = calc(move || seat.with(Option::is_some));
    let small = Memo::new(move |_| s.widget(kind).fold);
    let big = calc(move || !small.get());
    let tag = calc(move || {
        let b = brief.get();
        Tag { icon: b.icon, hue: b.hue, say: b.say(kind), text: b.short, ring: b.ring }
    });
    let tone = calc(move || if brief.with(|b| b.bright) { "color" } else { "white" });
    let children = StoredValue::new(children);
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
}

/// Mọi widget của nhóm này đang bật.
#[component]
pub fn More() -> impl IntoView {
    let s = State::here();
    let list = Memo::new(move |_| {
        // Thứ tự chọn chỗ hiện thì mỗi máy chỉ có một cái, ở lớp trên cùng của màn hình chính.
        let first = s.stage.with(|stage| stage.primary && !stage.low);
        // Nhắc to phủ lên màn hình Zét đang đứng, cùng chỗ với thẻ nhắc.
        let zet = hosts(s.app, s.stage);
        let here = |kind: WidgetKind| if kind == WidgetKind::Loud { zet } else { first || !kind.is_fixed() };
        let on = |kind: &WidgetKind| s.widget(*kind).on && kind.group() != WidgetGroup::Main && here(*kind);
        WidgetKind::ALL.into_iter().filter(on).collect::<Vec<_>>()
    });
    view! {
        <Each list=list key=|_, kind| *kind let:kind>
            {mount(kind.get_untracked())}
        </Each>
    }
}

fn mount(kind: WidgetKind) -> AnyView {
    match kind {
        WidgetKind::Now => view! { <now::NowPin /> }.into_any(),
        WidgetKind::Resume => view! { <resume::ResumePin /> }.into_any(),
        WidgetKind::Pile => view! { <pile::PilePin /> }.into_any(),
        WidgetKind::Three => view! { <three::ThreePin /> }.into_any(),
        WidgetKind::Free => view! { <free::FreePin /> }.into_any(),
        WidgetKind::Line => view! { <line::TimeLine /> }.into_any(),
        WidgetKind::Flow => view! { <flow::FlowPin /> }.into_any(),
        WidgetKind::Day => view! { <day::DayPin /> }.into_any(),
        WidgetKind::Soon => view! { <soon::SoonPin /> }.into_any(),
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
