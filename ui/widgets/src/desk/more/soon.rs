//! D9. Sắp tới giờ: việc có giờ kế tiếp của hôm nay, đổi màu khi gần tới.

use super::{Brief, Pinned};
use crate::desk::State;
use crate::prelude::*;
use blitz_core::fmt;
use blitz_core::glance::{self, Soon, Wait};
use blitz_core::wire::WidgetKind;

const KIND: WidgetKind = WidgetKind::Soon;

/// Bản vẽ của widget này và của Vạch của ngày không có thanh đầu, nên hai nút chỉ hiện khi chuột hay con trỏ ở trong.
const TOOLS: &str = "[data-tools]{opacity:0;transition:opacity .15s ease}[data-widget]:is(:hover,:focus-within) [data-tools]{opacity:1}";

/// Nút thu nhỏ và nút tắt ở góc một widget không có thanh đầu. Khối bọc ngoài phải có `data-widget` và `position: relative`.
#[component]
pub fn Tools(kind: WidgetKind) -> impl IntoView {
    let head = State::here().head(kind);
    view! {
        <div>
            <style>{TOOLS}</style>
            <div data-tools style="position: absolute; z-index: 3; right: 7px; top: 7px; display: flex; border-radius: 11px; background: var(--paper); box-shadow: 0 0 0 2px var(--line-2)">
                <IconButton icon="minus" label=t!("Thu nhỏ {}", kind.label()) kind="plain" size=32.0 glyph=16.0 w=3.0 on_press=head.fold />
                <IconButton icon="x" label=t!("Bỏ ghim {}", kind.label()) kind="plain" size=32.0 glyph=16.0 w=2.6 on_press=head.off />
            </div>
        </div>
    }
}

/// Mọi chữ của widget, tính sẵn để chỉ vẽ lại khi có chữ thật sự đổi.
#[derive(Clone, Default, PartialEq)]
struct Face {
    id: Id,
    title: String,
    hue: Word,
    big: String,
    small: String,
    /// Cho cái tai ở mép: "3h", "15".
    short: String,
}

fn face(next: Soon, clock: &Clock) -> Face {
    let time = fmt::time(Clock { now: next.task.at, ..*clock }.minute());
    let at = t!("lúc {time}", time);
    let (hue, small, short) = match next.wait {
        Wait::Far if next.minutes < 60 => ("sky", at, (next.minutes / 5 * 5).to_string()),
        Wait::Far => ("sky", at, format!("{}h", (next.minutes + 30) / 60)),
        Wait::Near => ("yellow", t!("chuẩn bị dần nhé").into(), next.minutes.to_string()),
        Wait::Now => ("coral", at, String::new()),
    };
    Face { big: next.text(), id: next.task.id, title: next.task.title, hue, small, short }
}

#[component]
pub fn SoonPin() -> impl IntoView {
    let s = State::here();
    let next = s.app.memo(|d, clock| glance::soon(d, clock).map(|n| face(n, clock)));
    let shown = calc(move || next.with(Option::is_some));
    let face = calc(move || next.get().unwrap_or_default());
    let brief = calc(move || {
        let f = face.get();
        Brief { hue: f.hue, bright: f.hue != "sky", value: f.big, text: f.title, short: f.short, ..Brief::of(KIND) }
    });
    let grab = s.head(KIND).grab;
    view! {
        <Pinned kind=KIND brief=brief shown=shown>
            <section data-widget=KIND.label() data-hue=at!(face.hue) style="position: relative; width: 100%; box-sizing: border-box; overflow: hidden; background: var(--paper); border: 2px solid var(--edge); border-bottom-width: 6px; border-radius: 22px; color: var(--ink); transition: border-color .4s ease">
                <Tools kind=KIND />
                <div on:pointerdown=fire!(grab) title=t!("Kéo để dời chỗ") style="padding: 11px 15px 10px; background: var(--face); color: var(--hink); cursor: grab; touch-action: none; transition: background .4s ease">
                    <div style="font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; font-size: 27px; line-height: 34px; white-space: nowrap; font-variant-numeric: tabular-nums">
                        <span>{txt!(face.big)}</span>
                    </div>
                    <div style="font: 800 14px/20px Nunito, sans-serif">
                        <span>{txt!(face.small)}</span>
                    </div>
                </div>
                <button type="button" on:click=move |_| s.open_task(face.with_untracked(|f| f.id.clone())) style="width: 100%; min-height: 58px; box-sizing: border-box; padding: 9px 15px; border: 0; background: transparent; display: flex; align-items: center; color: inherit; text-align: left; font: 800 16px/20px Nunito, sans-serif; cursor: pointer">
                    <span style="min-width: 0; overflow-wrap: anywhere; text-wrap: balance; display: -webkit-box; -webkit-line-clamp: 3; -webkit-box-orient: vertical; overflow: hidden">
                        <span>{txt!(face.title)}</span>
                    </span>
                </button>
            </section>
        </Pinned>
    }
}
