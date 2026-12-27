//! Xếp lại chỗ các widget trong thanh: kéo lên xuống, hoặc bấm chuột phải rồi chọn. Phép tính chỗ đứng là
//! [`place::slot`], thứ tự được cất trong `Bar::order`.

use super::place::{self, Card};
use super::state::{Pop, Slot, State, Thing};
use crate::prelude::*;
use blitz_core::wire::WidgetKind;
use kit::sort::{every_frame, roll};
use wasm_bindgen::JsCast;
use web_sys::Element;

type Point = (f64, f64);

/// Thẻ con chạy theo chuột: rộng bao nhiêu, và chuột cầm vào đâu của nó.
const CHIP: f64 = 206.0;
const GRIP: Point = (24.0, 22.0);
/// Bề ngang của menu, và chiều cao tính dư một chút để nó luôn nằm trọn trong màn.
const MENU: Point = (222.0, 134.0);

/// Thẻ đang được kéo thì mờ đi tại chỗ. Khung bọc là `display: contents` nên phải tô vào khối bên trong.
const LIFTED: &str = "[data-lifted]>*{opacity:.35}";

impl State {
    fn bar_list(self) -> Option<Element> {
        self.bar.get_untracked()?.query_selector("[data-scroll]").ok().flatten()
    }

    /// Các thẻ đang hiện trong thanh, từ trên xuống. Widget lúc này không có gì để nói thì không có ở đây.
    fn cards(self) -> Vec<Card> {
        let Some(found) = self.bar.get_untracked().and_then(|b| b.query_selector_all("[data-card]").ok()) else { return Vec::new() };
        let card = |i| {
            let frame: Element = found.get(i)?.dyn_into().ok()?;
            let kind = WidgetKind::parse(&frame.get_attribute("data-card")?)?;
            let inside = frame.query_selector_all(":scope > *").ok()?;
            let mut boxes = (0..inside.length()).filter_map(|i| Some(inside.get(i)?.dyn_into::<Element>().ok()?.get_bounding_client_rect()));
            boxes.find(|r| r.height() > 0.0).map(|r| Card { kind, top: r.top(), bottom: r.bottom() })
        };
        (0..found.length()).filter_map(card).collect()
    }

    /// Thả `kind` ở `cursor` thì nó đứng vào đâu.
    pub(super) fn slot(self, kind: WidgetKind, cursor: Point) -> Slot {
        let (next, line) = place::slot(&self.cards(), kind, cursor.1);
        Slot { cursor, next, line }
    }

    pub(super) fn arrange(self, kind: WidgetKind, next: Option<WidgetKind>) {
        self.app.set_local(|l| l.bar.arrange(kind, next));
    }

    /// Đang kéo mà tới sát đầu hay cuối thanh thì danh sách cuộn dần, cả khi tay đứng yên. `from` là độ cao lúc nhấn.
    pub(super) fn roll_bar(self, from: f64) {
        every_frame(move |time| {
            if self.gone() || !self.held.get_untracked() {
                return false;
            }
            let held = self.carry.with_untracked(|c| match c.as_ref().map(|c| (&c.thing, c.slot)) {
                Some((Thing::Widget(kind), Some(slot))) => Some((*kind, slot.cursor)),
                _ => None,
            });
            if let (Some((kind, cursor)), Some(list)) = (held, self.bar_list())
                && roll(&list, cursor.1, cursor.1 - from, time)
            {
                let slot = self.slot(kind, cursor);
                self.carry.update(|c| c.iter_mut().for_each(|c| c.slot = Some(slot)));
            }
            true
        });
    }

    /// Bấm chuột phải vào một widget trong thanh.
    fn open_order(self, kind: WidgetKind, e: ev::MouseEvent) {
        let target = e.target().and_then(|t| t.dyn_into::<Element>().ok());
        // Trong ô gõ thì để nguyên menu cắt dán của máy.
        if target.is_some_and(|t| t.closest("input, textarea").ok().flatten().is_some()) {
            return;
        }
        e.prevent_default();
        self.close_pop();
        if self.cards().len() > 1 {
            self.pop.set(Some(Pop::Order(kind, (e.client_x() as f64, e.client_y() as f64))));
            self.wake();
            self.take_focus();
        }
    }

    /// Dời bằng menu, rồi cuộn thanh cho thấy chỗ mới.
    fn move_card(self, kind: WidgetKind, next: Option<WidgetKind>) {
        self.close_pop();
        self.arrange(kind, next);
        self.later("peek", 40, move || {
            let (Some(list), Some(card)) = (self.bar_list(), self.cards().into_iter().find(|c| c.kind == kind)) else { return };
            let r = list.get_bounding_client_rect();
            if card.top < r.top() || card.bottom > r.bottom() {
                list.set_scroll_top(list.scroll_top() + (card.top - r.top() - 2.0).round() as i32);
            }
        });
    }
}

/// Khung của một widget trong thanh. Khung không có hình, nên widget đang không hiện gì thì không để lại khoảng trống.
#[component]
pub fn BarCard(kind: WidgetKind, children: Children) -> impl IntoView {
    let s = State::here();
    let lifted = calc(move || s.carry.with(|c| c.as_ref().is_some_and(|c| c.inside() && c.thing == Thing::Widget(kind))));
    view! {
        <div data-card=kind.as_str() data-lifted=move || lifted.get().then_some("") on:contextmenu=move |e| s.open_order(kind, e) style="display: contents">
            {children()}
        </div>
    }
}

/// Lúc đang kéo trên thanh: vạch báo chỗ sắp đứng vào, và thẻ con chạy theo chuột.
#[component]
pub fn OrderHint() -> impl IntoView {
    let s = State::here();
    let held = Memo::new(move |_| {
        s.carry.with(|c| match c.as_ref().map(|c| (&c.thing, c.slot)) {
            Some((Thing::Widget(kind), Some(slot))) => Some((*kind, slot)),
            _ => None,
        })
    });
    let kind = Memo::new(move |_| held.get().map(|(kind, _)| kind));
    let line = Memo::new(move |_| held.get().and_then(|(_, slot)| slot.line));
    let (on, lined) = (calc(move || kind.get().is_some()), calc(move || line.get().is_some()));
    let line_look = calc(move || {
        // Thẻ sắp đứng cạnh có thể đang cuộn khuất, vạch thì luôn ở trong khung nhìn.
        let [left, top, wide, tall] = s.bar_zone();
        let y = line.get().unwrap_or_default().min(top + tall - 6.0).max(top + 60.0);
        format!("position: absolute; left: {}px; top: {}px; width: {}px; height: 6px; border-radius: 3px; background: var(--blue); z-index: 41; pointer-events: none", left + 14.0, y - 3.0, wide - 28.0)
    });
    let chip_look = calc(move || {
        let (x, y) = held.get().map(|(_, slot)| slot.cursor).unwrap_or_default();
        let left = s.stage.with(|stage| stage.fit_x(x - GRIP.0, CHIP));
        format!("position: absolute; left: {left}px; top: {}px; width: {CHIP}px; z-index: 70; pointer-events: none; filter: drop-shadow(0 8px 14px rgba(35, 40, 74, .24))", y - GRIP.1)
    });
    let of = move |f: fn(WidgetKind) -> &'static str| calc(move || kind.get().map(f).unwrap_or_default());
    let (icon, hue, name) = (of(|k| k.look().0), of(|k| k.look().1.as_str()), of(WidgetKind::label));
    view! {
        <style>{LIFTED}</style>
        <Show when=yes!(lined)>
            <div aria-hidden="true" style=line_look />
        </Show>
        <Show when=yes!(on)>
            <div aria-hidden="true" style=chip_look>
                <WidgetMini icon=calc(move || icon.get().to_owned()) hue=hue text=calc(move || name.get().to_owned()) hint="" />
            </div>
        </Show>
    }
}

/// Menu chuột phải của một widget trong thanh.
#[component]
pub fn OrderMenu() -> impl IntoView {
    let s = State::here();
    let open = Memo::new(move |_| match s.pop.get() {
        Some(Pop::Order(kind, at)) => Some((kind, at)),
        _ => None,
    });
    let on = calc(move || open.get().is_some());
    let label = calc(move || open.get().map(|(kind, _)| kind.label().to_owned()).unwrap_or_default());
    let items = calc(move || {
        let Some((kind, _)) = open.get() else { return Vec::new() };
        let cards: Vec<_> = s.cards().into_iter().map(|c| c.kind).collect();
        let Some(at) = cards.iter().position(|k| *k == kind) else { return Vec::new() };
        let item = |label: &str, icon: &str, next: Option<WidgetKind>| MenuItem::new(label, icon, move |_| s.move_card(kind, next));
        let mut items = Vec::new();
        if at > 1 {
            items.push(item(t!("Đưa lên đầu thanh"), "arrow-up", Some(cards[0])));
        }
        if at > 0 {
            items.push(item(t!("Đưa lên một chỗ"), "chevron-up", Some(cards[at - 1])));
        }
        if at + 1 < cards.len() {
            items.push(item(t!("Đưa xuống một chỗ"), "chevron-down", cards.get(at + 2).copied()));
        }
        items
    });
    let look = calc(move || {
        let at = open.get().map(|(_, at)| at).unwrap_or_default();
        let (x, y) = s.stage.get().menu(at, MENU);
        format!("position: absolute; left: {x}px; top: {y}px; width: {}px; z-index: 46; animation: bz-drop .14s ease", MENU.0)
    });
    view! {
        <Show when=yes!(on)>
            <div class="hit" data-pop style=look>
                <Menu label=label items=items dense=true />
            </div>
        </Show>
    }
}
