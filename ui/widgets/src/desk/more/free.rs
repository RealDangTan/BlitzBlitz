//! D5. Bạn còn bao lâu: đang trống chừng nào thì app chọn sẵn một việc vừa khoảng đó.

use super::super::state::State;
use super::now::begin;
use super::{Brief, Pinned};
use crate::prelude::*;
use blitz_core::focus;
use blitz_core::wire::WidgetKind;

const KIND: WidgetKind = WidgetKind::Free;
/// Khoảng trống để chọn. Cả ngày thì đã có danh sách Hôm nay.
const SLOTS: [Effort; 3] = [Effort::Quarter, Effort::Hour, Effort::HalfDay];

/// Việc đang được gợi ý.
#[derive(Clone, PartialEq)]
struct Offer {
    id: Id,
    title: String,
    why: String,
    /// Còn việc khác để đổi.
    more: bool,
}

#[component]
pub fn FreePin() -> impl IntoView {
    let s = State::here();
    let free = RwSignal::new(Effort::Quarter);
    // "Việc khác" đã bấm mấy lần. Hết danh sách thì quay lại việc đầu.
    let turn = RwSignal::new(0_usize);
    let offer = s.app.memo(move |d, clock| {
        let (free, turn) = (free.get(), turn.get());
        let list = focus::fits(d, clock, free);
        let t = list.get(turn % list.len().max(1))?;
        Some(Offer { id: t.id.clone(), title: t.title.clone(), why: focus::why(d, clock, t, free), more: list.len() > 1 })
    });
    let has = calc(move || offer.with(Option::is_some));
    let none = calc(move || !has.get());
    let more = calc(move || offer.with(|o| o.as_ref().is_some_and(|o| o.more)));
    let title = calc(move || offer.with(|o| o.as_ref().map(|o| o.title.clone()).unwrap_or_default()));
    let why = calc(move || offer.with(|o| o.as_ref().map(|o| o.why.clone()).unwrap_or_default()));
    let start = move |_: ev::MouseEvent| {
        if let Some(o) = offer.get_untracked() {
            turn.set(0);
            begin(s, o.id);
        }
    };
    let slot = move |size: Effort| {
        let label = match size {
            Effort::HalfDay => t!("Nửa ngày"),
            _ => size.label(),
        };
        let press = move |_: ev::MouseEvent| {
            free.set(size);
            turn.set(0);
        };
        view! {
            <div style="flex: 1">
                <SegItem label=label icon="" hue="sky" pad=4.0 fill=true on=calc(move || free.get() == size) on_press=press />
            </div>
        }
    };
    let brief = calc(|| Brief { text: t!("Có 15 phút trống?").into(), ..Brief::of(KIND) });
    let head = s.head(KIND);
    view! {
        <Pinned kind=KIND brief=brief>
            <WidgetBox title=KIND.label() icon="hourglass" hue="sky" float=head.float pinned=head.pinned on_fold=head.fold on_pin=head.off on_grab=head.grab>
                <Segmented label=t!("Bạn còn bao lâu") fill=true>
                    {SLOTS.into_iter().map(slot).collect_view()}
                </Segmented>
                <div data-hue="sky" aria-live="polite" style="margin-top: 11px; min-height: 92px; box-sizing: border-box; padding: 13px 15px; border-radius: 17px; background: var(--tint)">
                    <Show when=yes!(has)>
                        <div style="font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; font-size: 20px; line-height: 1.15; color: var(--ink); text-wrap: balance; overflow-wrap: anywhere">
                            <span>{txt!(title)}</span>
                        </div>
                        <div style="margin-top: 5px; font: 800 14px/20px Nunito, sans-serif; color: var(--tink)">
                            <span>{txt!(why)}</span>
                        </div>
                    </Show>
                    <Show when=yes!(none)>
                        <div style="font: 800 15px/20px Nunito, sans-serif; color: var(--tink)">
                            <span>{t!("Chưa có việc nào vừa khoảng này. Nghỉ một lát cũng được.")}</span>
                        </div>
                    </Show>
                </div>
                <Show when=yes!(has)>
                    <div style="margin-top: 11px; display: flex; flex-wrap: wrap; gap: 8px">
                        <Button label=t!("Làm luôn") kind="primary" icon="play" on_press=start />
                        <Show when=yes!(more)>
                            <Button label=t!("Việc khác" @ "nút") kind="soft" icon="dices" on_press=move |_: ev::MouseEvent| turn.update(|n| *n += 1) />
                        </Show>
                    </div>
                </Show>
            </WidgetBox>
        </Pinned>
    }
}
