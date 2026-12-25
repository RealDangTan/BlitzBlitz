//! Từ IconPick.dc.html của bản vẽ.
use crate::dom::{self, nfc};
use crate::icon_book::{BOOKS, Glyph, Group, knows, search};
use crate::prelude::*;
use wasm_bindgen::JsCast;

/// Một kệ: tên nhóm và các icon đang được vẽ. Kệ chưa thấy tới thì trống nhưng vẫn giữ chiều cao `room`.
#[derive(Clone, PartialEq)]
struct Shelf {
    title: String,
    room: usize,
    items: Vec<Cell>,
}

#[derive(Clone, PartialEq)]
struct Cell {
    icon: String,
    label: String,
    on: bool,
    hue: &'static str,
    fill: &'static str,
    stop: i32,
    look: &'static str,
}

/// Icon, tên và màu riêng của nó.
type Named = (String, String, &'static str);

#[derive(Clone, PartialEq)]
struct Tab {
    label: &'static str,
    icon: &'static str,
    hue: &'static str,
    on: bool,
    stop: i32,
    at: usize,
    look: &'static str,
}

#[component]
pub fn IconPick(
    #[prop(into, default = "glass-water".into())] icon: Signal<String>,
    #[prop(into, default = "coral".into())] hue: Signal<&'static str>, // ["yellow","sky","coral","grape","mint","pink"]
    /// Cao cố định, không co theo cửa sổ: chỗ nào hẹp thì để khung ngoài cuộn, đừng ép lưới này thấp xuống.
    #[prop(into, default = "320px".into())] tall: Signal<String>,
    #[prop(into, optional)] on_pick: On<String>,
    #[prop(into, optional)] phone: Signal<bool>,
) -> impl IntoView {
    let top = calc(move || if phone.get() { 50 } else { 46 });
    let side = calc(move || if phone.get() { 40 } else { 36 });
    let q = RwSignal::new(String::new());
    let tab = RwSignal::new(0_usize);
    let cols = RwSignal::new(8_usize);
    // Chỉ vẽ các kệ đang thấy và sát bên; kệ khác giữ đúng chiều cao và để trống.
    let near = move || {
        let at = icon.with_untracked(|icon| BOOKS.iter().position(|g| g.items.iter().any(|c| c.icon == icon)));
        let at = at.unwrap_or(0) as i32;
        (at - 1, at + 1)
    };
    let drawn = RwSignal::new(near());

    let finding = Memo::new(move |_| q.with(|q| !q.trim().is_empty()));
    let browsing = calc(move || !finding.get());
    let found = Memo::new(move |_| if finding.get() { search(&nfc(&q.get())) } else { vec![] });
    let none = calc(move || finding.get() && found.with(Vec::is_empty));
    // Icon lạ (từ bản app khác) thì đứng riêng một kệ ở đầu.
    let odd = Memo::new(move |_| icon.with(|i| !i.is_empty() && !knows(i)));
    let groups = Memo::new(move |_| {
        let (icon, hue, cols, (lo, hi)) = (icon.get(), hue.get(), cols.get(), drawn.get());
        let own = |c: &'static Glyph| (c.icon.to_owned(), c.label.to_owned(), c.hue);
        let mut from: Vec<(String, Vec<Named>)> = vec![];
        if finding.get() {
            found.with(|f| {
                if !f.is_empty() {
                    from.push((t!("{} icon", f.len()), f.iter().copied().map(own).collect()));
                }
            });
        } else {
            if odd.get() {
                from.push((t!("Đang dùng").into(), vec![(icon.clone(), icon.clone(), hue)]));
            }
            from.extend(BOOKS.iter().map(|g| (g.title.to_owned(), g.items.iter().map(own).collect())));
        }
        let drawn = |i: usize| finding.get() || (lo..=hi).contains(&(i as i32));
        let lit = from.iter().enumerate().any(|(i, g)| drawn(i) && g.1.iter().any(|c| c.0 == icon));
        let first = if finding.get() { 0 } else { tab.get() };
        from.into_iter()
            .enumerate()
            .map(|(gi, (title, items))| Shelf {
                title,
                room: items.len().div_ceil(cols) * 44 - 4,
                items: if drawn(gi) { items } else { vec![] }
                    .into_iter()
                    .enumerate()
                    .map(|(i, (name, label, own))| {
                        let on = name == icon;
                        Cell {
                            icon: name,
                            label,
                            on,
                            hue: if on { hue } else { own },
                            fill: if on { "var(--paper)" } else { "var(--fill)" },
                            stop: if on || (!lit && gi == first && i == 0) { 0 } else { -1 },
                            look: if on {
                                "box-sizing: border-box; border-radius: 12px; background: var(--face); border: 2px solid var(--edge); border-bottom-width: 4px; padding: 0"
                            } else {
                                "box-sizing: border-box; border-radius: 12px; background: var(--tint); border: 0; padding: 0"
                            },
                        }
                    })
                    .collect(),
            })
            .collect::<Vec<_>>()
    });
    let tabs = Memo::new(move |_| {
        let (tab, shift) = (tab.get(), odd.get() as usize);
        let one = |(i, g): (usize, &Group)| {
            let on = tab == i + shift || (tab < shift && i == 0);
            Tab {
                label: g.title,
                icon: g.icon,
                hue: g.hue,
                on,
                stop: if on { 0 } else { -1 },
                at: i + shift,
                look: if on { "background: var(--tint); border: 2px solid var(--face)" } else { "background: transparent; border: 2px solid transparent" },
            }
        };
        BOOKS.iter().enumerate().map(one).collect::<Vec<_>>()
    });
    let find_look = calc(move || if finding.get() { "flex: 1; margin-right: 6px" } else { "flex: none; width: 104px" });

    let find_ref = NodeRef::<html::Input>::new();
    let tabs_ref = NodeRef::<html::Div>::new();
    let grid_ref = NodeRef::<html::Div>::new();
    let fit = |g: &web_sys::Element| (((g.client_width() - 12) / 40).max(3)) as usize;
    let follow = move || {
        let Some(g) = grid_ref.try_get_untracked().flatten() else { return };
        if finding.get_untracked() {
            return;
        }
        let shelves = dom::all(&g, "[data-group]");
        let (top, tall) = (g.scroll_top(), g.client_height());
        let (mut at, mut lo, mut hi) = (0, shelves.len(), 0);
        for (i, x) in shelves.iter().enumerate() {
            if x.offset_top() <= top + 24 {
                at = i;
            }
            if x.offset_top() + x.offset_height() > top - 120 {
                lo = lo.min(i);
            }
            if x.offset_top() < top + tall + 120 {
                hi = i;
            }
        }
        if top > 0 && top + tall >= g.scroll_height() - 2 {
            at = shelves.len() - 1;
        }
        if shelves.len() > 1 {
            tab.maybe_update(|t| std::mem::replace(t, at) != at);
            let now = (lo as i32, hi as i32);
            drawn.maybe_update(|d| std::mem::replace(d, now) != now);
            let now = fit(&g);
            cols.maybe_update(|c| std::mem::replace(c, now) != now);
        }
    };
    // Mở ra là thấy ngay icon đang chọn.
    let reveal = move || {
        let Some(g) = grid_ref.try_get_untracked().flatten() else { return };
        if !finding.get_untracked()
            && let Some(b) = dom::all(&g, r#"[data-pick][aria-pressed="true"]"#).first()
            && b.offset_top() + 48 > g.client_height()
        {
            let shelf = b.closest("[data-group]").ok().flatten().and_then(|s| s.dyn_into::<web_sys::HtmlElement>().ok());
            g.set_scroll_top(shelf.map_or(0, |s| s.offset_top()).max(b.offset_top() - 72));
        }
        follow();
    };
    Effect::new(move |_| {
        if let Some(g) = grid_ref.get() {
            cols.set(fit(&g));
            request_animation_frame(reveal);
        }
    });
    let center = move |t: &web_sys::HtmlDivElement, smooth: bool| {
        let Some(b) = t.children().item(tab.get_untracked() as u32).and_then(|b| b.dyn_into::<web_sys::HtmlElement>().ok()) else { return };
        let to = web_sys::ScrollToOptions::new();
        to.set_left((b.offset_left() as f64) - (t.client_width() - b.offset_width()) as f64 / 2.0);
        to.set_behavior(if smooth && !dom::calm() { web_sys::ScrollBehavior::Smooth } else { web_sys::ScrollBehavior::Auto });
        t.scroll_to_with_scroll_to_options(&to);
    };
    Effect::new(move |was: Option<Option<web_sys::HtmlDivElement>>| {
        tab.track();
        let t = tabs_ref.get();
        if let Some(t) = &t {
            // Hàng nhóm vừa hiện lại thì đứng ngay đúng chỗ, còn đổi nhóm thì trượt tới.
            center(t, was.flatten().as_ref() == Some(t));
        }
        t
    });
    let roll = move |e: ev::WheelEvent| {
        if let Some(t) = tabs_ref.get_untracked().filter(|_| e.delta_y().abs() > e.delta_x().abs()) {
            e.prevent_default();
            t.set_scroll_left(t.scroll_left() + e.delta_y() as i32);
        }
    };
    let jump = move |i: usize| {
        let Some(g) = grid_ref.get_untracked() else { return };
        if let Some(x) = dom::all(&g, "[data-group]").get(i) {
            g.set_scroll_top(x.offset_top());
            follow();
            tab.set(i);
        }
    };
    let seek = move |text: String| {
        q.set(text);
        drawn.set(near());
        request_animation_frame(move || {
            if let Some(g) = grid_ref.try_get_untracked().flatten() {
                g.set_scroll_top(0);
                reveal();
            }
        });
    };
    let on_find = move |e| seek(event_target_value(&e));
    let to_find = move || {
        if let Some(f) = find_ref.get_untracked() {
            let _ = f.focus();
        }
    };
    let clear = move |_: ev::MouseEvent| {
        seek(String::new());
        to_find();
    };
    // Mũi tên đi giữa các ô; phím Tab chỉ dừng một lần ở mỗi vùng.
    let walk = move |e: &ev::KeyboardEvent, l: Vec<web_sys::HtmlElement>| {
        let now = document().active_element();
        let Some(i) = l.iter().position(|x| Some(x.as_ref()) == now.as_ref()) else { return };
        let (key, at) = (e.key(), &l[i]);
        let to = match key.as_str() {
            "ArrowRight" => l.get(i + 1),
            "ArrowLeft" => i.checked_sub(1).and_then(|i| l.get(i)),
            "Home" => l.first(),
            "End" => l.last(),
            "ArrowUp" | "ArrowDown" => {
                let row: Vec<_> = if key == "ArrowUp" { l[..i].iter().rev().collect() } else { l[i + 1..].iter().collect() };
                let row: Vec<_> = row.into_iter().filter(|x| x.offset_top() != at.offset_top()).collect();
                let y = row.first().map(|x| x.offset_top());
                row.into_iter().filter(|x| Some(x.offset_top()) == y).min_by_key(|x| (x.offset_left() - at.offset_left()).abs())
            }
            _ => return,
        };
        e.prevent_default();
        match to {
            Some(to) => {
                dom::focus(to);
                dom::show(to);
            }
            None if key == "ArrowUp" => to_find(),
            None => {}
        }
    };
    let on_find_key = move |e: ev::KeyboardEvent| {
        if e.is_composing() {
            return;
        }
        match e.key().as_str() {
            "Enter" => {
                e.prevent_default();
                if let Some(c) = found.with_untracked(|f| f.first().copied()) {
                    on_pick.call(c.icon.to_owned());
                }
            }
            "Escape" if q.with_untracked(|q| !q.is_empty()) => {
                e.stop_propagation();
                seek(String::new());
            }
            "ArrowDown" => {
                if let Some(b) = grid_ref.get_untracked().and_then(|g| dom::all(&g, "[data-pick]").into_iter().next()) {
                    e.prevent_default();
                    let _ = b.focus();
                }
            }
            _ => {}
        }
    };
    let on_tab_key = move |e: ev::KeyboardEvent| {
        if let Some(t) = tabs_ref.get_untracked().filter(|_| !matches!(e.key().as_str(), "ArrowUp" | "ArrowDown")) {
            walk(&e, dom::all(&t, ":scope > button"));
        }
    };
    let on_grid_key = move |e: ev::KeyboardEvent| {
        if let Some(g) = grid_ref.get_untracked().filter(|_| !matches!(e.key().as_str(), "Home" | "End")) {
            walk(&e, dom::all(&g, "[data-pick]"));
        }
    };
    view! {
        <div>
            <div role="group" aria-label="Icon" style=css!("width: 100%; height: {}; box-sizing: border-box; background: var(--paper); border: 2px solid var(--line); border-radius: 16px; overflow: hidden; display: flex; flex-direction: column", tall)>
                <div style=css!("flex: none; height: {}px; box-sizing: border-box; padding: 0 0 0 6px; border-bottom: 2px solid var(--line); display: flex; align-items: center; gap: 4px", top)>
                    <label style=css!("{}; box-sizing: border-box; height: 34px; padding: 0 4px 0 9px; background: var(--soft); border-radius: 11px; display: flex; align-items: center; gap: 6px; cursor: text", find_look)>
                        <Icon icon="search" size=16.0 fill="none" stroke="var(--ink-2)" w=2.8 />
                        <input node_ref=find_ref aria-label=t!("Tìm icon") placeholder=t!("Tìm icon") autocomplete="off" prop:value=txt!(q) on:input=on_find on:keydown=on_find_key style="flex: 1; min-width: 0; width: 100%; height: 32px; box-sizing: border-box; padding: 0; border: 0; outline: 0; background: transparent; color: var(--ink); font: 700 14px Nunito, sans-serif" />
                        <Show when=yes!(finding)>
                            <button type="button" aria-label=t!("Xóa chữ tìm") title=t!("Xóa chữ tìm") on:click=clear style="flex: none; width: 34px; height: 34px; padding: 0; border: 0; border-radius: 10px; background: transparent; display: flex; align-items: center; justify-content: center; cursor: pointer">
                                <Icon icon="x" size=15.0 fill="none" stroke="var(--ink-2)" w=3.2 />
                            </button>
                        </Show>
                    </label>
                    <Show when=yes!(browsing)>
                        <div node_ref=tabs_ref role="group" aria-label=t!("Nhóm icon") on:wheel=roll on:keydown=on_tab_key style="flex: 1; min-width: 0; position: relative; padding: 0 16px 0 4px; display: flex; gap: 2px; overflow-x: auto; scrollbar-width: none; -webkit-mask-image: linear-gradient(90deg, transparent, #000 6px, #000 calc(100% - 22px), transparent); mask-image: linear-gradient(90deg, transparent, #000 6px, #000 calc(100% - 22px), transparent)">
                            <Each list=tabs key=|i, _| i let:t>
                                <button type="button" data-hue=at!(t.hue) aria-label=at!(t.label) title=at!(t.label) aria-pressed=at!(t.on) tabindex=at!(t.stop) on:click=move |_| jump(t.with_untracked(|t| t.at)) style=css!("flex: none; width: {}px; height: {}px; padding: 0; box-sizing: border-box; {}; border-radius: 11px; outline-offset: -3px; display: flex; align-items: center; justify-content: center; cursor: pointer", side, side, t.look)>
                                    <Icon icon=calc(move || t.with(|t| t.icon.to_owned())) size=21.0 fill="var(--fill)" stroke="var(--tink)" w=2.1 />
                                </button>
                            </Each>
                        </div>
                    </Show>
                </div>
                <div node_ref=grid_ref tabindex="-1" on:scroll=move |_| follow() on:keydown=on_grid_key style="flex: 1; min-height: 0; position: relative; padding: 0 8px 8px; outline: 0; overflow-x: hidden; overflow-y: auto; overscroll-behavior: contain; scrollbar-width: thin; scrollbar-color: var(--line-2) transparent">
                    <Each list=groups key=|i, _| i let:g>
                        <div data-group>
                            <div style="position: sticky; top: 0; z-index: 1; padding: 7px 2px 4px; background: var(--paper); font-size: 13px; line-height: 1.2; font-weight: 800; color: var(--ink-3)">
                                <span>{txt!(g.title)}</span>
                            </div>
                            <div style=css!("min-height: {}px; display: grid; align-content: start; grid-template-columns: repeat({}, minmax(0, 1fr)); gap: 4px", g.room, cols)>
                                <Each list=sig!(g.items) key=|i, _| i let:c>
                                    <button type="button" data-pick data-hue=at!(c.hue) aria-label=at!(c.label) title=at!(c.label) aria-pressed=at!(c.on) tabindex=at!(c.stop) on:click=move |_| on_pick.call(c.with_untracked(|c| c.icon.clone())) style=css!("width: 100%; height: 40px; padding: 0; scroll-margin: 28px 0 8px; {}; display: flex; align-items: center; justify-content: center; cursor: pointer", c.look)>
                                        <Icon icon=sig!(c.icon) size=24.0 fill=sig!(c.fill) stroke="var(--tink)" w=2.0 />
                                    </button>
                                </Each>
                            </div>
                        </div>
                    </Each>
                    <Show when=yes!(none)>
                        <p role="status" style="margin: 0; padding: 26px 12px; text-align: center; font-size: 14px; line-height: 1.4; color: var(--ink-3)">
                            {t!("Chưa có icon này. Bạn thử từ khác nhé.")}
                        </p>
                    </Show>
                </div>
            </div>
        </div>
    }
}
