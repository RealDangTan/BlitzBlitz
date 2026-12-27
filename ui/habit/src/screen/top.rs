//! Những gì đứng yên quanh canvas: thanh trên với nút xem và khoảng thời gian, khay công cụ, menu và câu báo.

use super::drag::What;
use crate::prelude::*;
use blitz_core::Amount;
use blitz_core::habits::Span;

const SHOWN_MS: u64 = 7000;
const UNDO: &str = vi!("Hoàn tác");

// ---- Khoảng thời gian

#[derive(Clone, PartialEq)]
struct SpanRow {
    label: &'static str,
    on: bool,
    press: On,
}

fn spans(s: State) -> Signal<Vec<SpanRow>> {
    let pick = move |span: Span| On::from(move |_| s.span.set(span));
    calc(move || Span::ALL.into_iter().map(|span| SpanRow { label: span.label(), on: s.span.get() == span, press: pick(span) }).collect())
}

// ---- Habit đã cất

fn stowed_text(s: State) -> Signal<String> {
    calc(move || t!("Đã cất {}", s.scene.with(|x| x.stowed.len())))
}

fn open_stowed(s: State, e: &ev::MouseEvent) {
    let item = |(id, name, icon): (Id, String, String)| MenuItem::new(t!("Lấy ra {name}", name), icon, On::from(move |_| s.bring(id.clone())));
    let items = s.scene.with_untracked(|x| x.stowed.clone()).into_iter().map(item).collect();
    open_menu(s, e, t!("Habit đã cất").into(), items, 270.0);
}

// ---- Đầu màn

#[component]
pub fn PhoneTop() -> impl IntoView {
    let s = State::here();
    let has_stowed = calc(move || s.scene.with(|x| !x.stowed.is_empty()));
    let stowed = stowed_text(s);
    let spans = spans(s);
    view! {
        <div data-keep style="flex: none; position: relative; z-index: 3; background: var(--paper)">
            <TopBar title="Habit" phone=true flush=true>
                <Show when=yes!(has_stowed)>
                    <IconButton icon="archive" label=stowed size=46.0 glyph=21.0 on_press=On::from(move |e| open_stowed(s, &e)) />
                </Show>
            </TopBar>
            <div style="padding: 5px 12px 10px; border-bottom: 2px solid var(--line)">
                <Segmented label=t!("Khoảng thời gian") fill=true>
                    <Each list=spans key=|i, _| i let:v>
                        <div style="flex: 1; min-width: 0">
                            <SegItem icon="" label=sig!(v.label) hue="coral" fill=true on=sig!(v.on) on_press=sig!(v.press) />
                        </div>
                    </Each>
                </Segmented>
            </div>
        </div>
    }
}

/// Thanh trên của máy tính rộng ít nhất `need` không. Đang có habit đã cất thì nút của nó cần thêm `more`.
fn fits(s: State, need: f64, more: f64) -> Signal<bool> {
    calc(move || s.phone || s.w.get() >= need + if s.scene.with(|x| x.stowed.is_empty()) { 0.0 } else { more })
}

/// Thanh phẳng như màn Tasks. Bảng chi tiết mở ra ở cửa sổ nhỏ thì thanh hẹp lại: bỏ tên màn trước, rồi thu gọn các nút.
#[component]
pub fn DeskTop() -> impl IntoView {
    let s = State::here();
    let (named, roomy) = (fits(s, 750.0, 134.0), fits(s, 650.0, 134.0));
    let title = calc(move || if named.get() { "Habit" } else { "" }.to_owned());
    let pad = calc(move || if roomy.get() { 18.0 } else { 7.0 });
    let has_stowed = calc(move || s.scene.with(|x| !x.stowed.is_empty()));
    let stowed = stowed_text(s);
    let spans = spans(s);
    view! {
        <div data-keep style="flex: none; position: relative; z-index: 3; background: var(--paper)">
            <TopBar title=title>
                <Show when=move || has_stowed.get() && roomy.get()>
                    <Button label=stowed kind="soft" icon="archive" on_press=On::from(move |e| open_stowed(s, &e)) />
                </Show>
                <Show when=move || has_stowed.get() && !roomy.get()>
                    <IconButton icon="archive" label=stowed kind="box" size=44.0 glyph=20.0 on_press=On::from(move |e| open_stowed(s, &e)) />
                </Show>
                <ViewTools />
                <Show when=yes!(roomy)>
                    <BarLine />
                </Show>
                <Segmented label=t!("Khoảng thời gian")>
                    <Each list=spans key=|i, _| i let:v>
                        <SegItem icon="" label=sig!(v.label) hue="coral" pad=pad on=sig!(v.on) on_press=sig!(v.press) />
                    </Each>
                </Segmented>
            </TopBar>
        </div>
    }
}

// ---- Nút xem

/// Nút bàn tay, nút xem toàn bộ nội dung và cụm thu phóng, như trên Board. Thanh hẹp thì bỏ nút bàn tay trước: kéo bằng
/// chuột phải vẫn dời được canvas. Hẹp nữa thì xem toàn bộ nội dung nằm trong menu của nút thu phóng.
#[component]
fn ViewTools() -> impl IntoView {
    let s = State::here();
    let (has_hand, has_whole) = (fits(s, 565.0, 56.0), fits(s, 509.0, 56.0));
    let zoom = calc(move || s.camera.get().zoom.round());
    let step = move |up: bool| {
        let z = s.camera.get_untracked().zoom / 10.0;
        s.zoom_to(if up { z.floor() + 1.0 } else { z.ceil() - 1.0 } * 10.0);
    };
    let hand = move |_| {
        s.end_edits();
        s.palm.update(|p| *p = !*p);
    };
    let menu = move |e: ev::MouseEvent| {
        let (own, zoom) = (s.own.get_value(), s.camera.get_untracked().zoom);
        let mut items = vec![MenuItem::new(t!("Xem toàn bộ nội dung"), "maximize-2", On::from(move |_| s.fit_all())).on(!own)];
        items.extend([50.0, 100.0, 150.0, 200.0].map(|n| MenuItem::new(format!("{n}%"), "", On::from(move |_| s.zoom_to(n))).on(own && zoom == n)));
        open_menu(s, &e, t!("Thu phóng").into(), items, 240.0);
    };
    view! {
        <Show when=yes!(has_hand)>
            <IconButton icon="hand" label=t!("Kéo canvas") kind="box" on=s.palm size=44.0 glyph=20.0 on_press=On::from(hand) />
        </Show>
        <Show when=yes!(has_whole)>
            <IconButton icon="maximize-2" label=t!("Xem toàn bộ nội dung") kind="box" size=44.0 glyph=20.0 on_press=On::from(move |_| s.fit_all()) />
        </Show>
        <ZoomControl zoom=zoom on_in=On::from(move |_| step(true)) on_out=On::from(move |_| step(false)) on_zoom=On::from(menu) />
    }
}

/// Điện thoại: cụm nút xem nổi ngay trên khay công cụ.
#[component]
pub fn PhoneTools() -> impl IntoView {
    let s = State::here();
    let shown = calc(move || !s.writing());
    view! {
        <Show when=yes!(shown)>
            <div data-keep style="position: absolute; z-index: 3; right: 10px; bottom: 94px; display: flex; align-items: center; gap: 8px">
                <ViewTools />
            </div>
        </Show>
    }
}

// ---- Khay công cụ

/// Bề ngang khay khi màn rộng `w`. Điện thoại thì khay rộng bằng cả màn.
pub fn tray_wide(w: f64) -> f64 {
    w.min(456.0)
}

/// Bốn món kéo ra canvas được. Bấm cũng được: món mới đứng ở chỗ trống gần giữa phần đang thấy.
#[component]
pub fn Tray() -> impl IntoView {
    let s = State::here();
    let shown = calc(move || !s.phone || !s.writing());
    let width = calc(move || if s.phone { s.w.get() } else { tray_wide(s.w.get()) });
    let making = calc(move || s.form.with(Option::is_some));
    let never = calc(|| false);
    let tool = move |label: &'static str, art: &'static str, on: Signal<bool>, what: What, press: fn(State)| {
        let press = move || {
            s.palm.set(false);
            press(s);
        };
        view! {
            <div on:pointerdown=move |e| s.grab(&e, Some(what.clone())) on:click=move |_| s.tap(press) style="touch-action: none">
                <Tool label=label art=art width=if s.phone { 88.0 } else { 96.0 } phone=s.phone scale=0.8 on=on pull=true />
            </div>
        }
    };
    let habit = |s: State| {
        if s.form.with_untracked(Option::is_some) { s.form.set(None) } else { s.new_habit(None, None) }
    };
    view! {
        <Show when=yes!(shown)>
            <div style="position: absolute; left: 50%; bottom: 0; z-index: 3">
                <div style="position: relative; left: -50%">
                    <ToolTray label=t!("Công cụ habit") width=width phone=s.phone>
                        {tool("Habit", "habit", making, What::Habit, habit)}
                        {tool("Section", "section", never, What::Section, |s| s.new_section(None))}
                        {tool(t!("Ghi chú"), "note", never, What::Note, |s| s.new_note(None))}
                        {tool(t!("Ảnh"), "image", never, What::Photo, |s| s.new_photos(None))}
                    </ToolTray>
                </div>
            </div>
        </Show>
    }
}

// ---- Menu

/// Mở menu ở chỗ bấm chuột phải, hoặc ngay dưới nút vừa bấm. Menu luôn nằm trọn trong khung.
pub fn open_menu(s: State, e: &ev::MouseEvent, label: String, items: Vec<MenuItem>, w: f64) {
    use wasm_bindgen::JsCast;
    e.prevent_default();
    let from = e.current_target().and_then(|t| t.dyn_into::<web_sys::HtmlElement>().ok());
    let (x, y) = match &from {
        Some(b) if e.type_() != "contextmenu" || e.client_x() == 0 => {
            let r = b.get_bounding_client_rect();
            s.spot((r.left(), r.bottom() + 6.0))
        }
        _ => s.spot((e.client_x().into(), e.client_y().into())),
    };
    let tall = items.iter().map(|m| if m.colors { 100.0 } else { 43.0 }).sum::<f64>() + 24.0;
    let x = x.min(s.w.get_untracked() - w - 10.0).max(10.0);
    let y = y.min(s.h.get_untracked() - tall - 10.0).max(10.0);
    let close_first = |mut item: MenuItem| {
        let (press, pick) = (item.press, item.pick);
        item.press = On::from(move |e| {
            s.menu.set(None);
            press.call(e);
        });
        item.pick = On::from(move |hue| {
            s.menu.set(None);
            pick.call(hue);
        });
        item
    };
    s.opener.set_value(from);
    s.menu.set(Some(Pop { label, x, y, w, items: items.into_iter().map(close_first).collect() }));
    s.later("menu", 40, move || {
        let first = s.main.get_untracked().and_then(|m| m.query_selector("[role=\"menu\"] button").ok().flatten());
        if let Some(b) = first.and_then(|b| b.dyn_into::<web_sys::HtmlElement>().ok()) {
            focus_still(&b);
        }
    });
}

#[component]
pub fn PopMenu() -> impl IntoView {
    let s = State::here();
    let on = calc(move || s.menu.with(Option::is_some));
    let look = move || s.menu.with(|m| m.as_ref().map(|m| format!("position: absolute; z-index: 7; left: {}px; top: {}px; width: {}px; animation: bz-drop .16s ease", m.x, m.y, m.w)));
    let label = calc(move || s.menu.with(|m| m.as_ref().map(|m| m.label.clone()).unwrap_or_default()));
    let items = calc(move || s.menu.with(|m| m.as_ref().map(|m| m.items.clone()).unwrap_or_default()));
    view! {
        <Show when=yes!(on)>
            <div on:pointerdown=move |_| s.menu.set(None) style="position: absolute; inset: 0; z-index: 6" />
            <div data-keep class="habit-menu" style=look>
                <Menu label=label items=items />
            </div>
        </Show>
    }
}

// ---- Câu báo

/// Mỗi câu báo hiện 7 giây.
pub fn hide_in_time(s: State) {
    Effect::new(move |_| match s.app.said.with(|x| x.as_ref().map(|x| x.no)) {
        Some(no) => s.later("toast", SHOWN_MS, move || {
            if s.app.said.with_untracked(|x| x.as_ref().is_some_and(|x| x.no == no)) {
                s.app.said.set(None);
            }
        }),
        None => s.never("toast"),
    });
}

/// Vừa ghi một habit có bản nhẹ: đổi được sang bản nhẹ ngay ở câu báo. Không bấm gì cũng đã ghi xong.
fn just_done(s: State) -> Signal<Option<Id>> {
    calc(move || {
        let no = s.app.said.with(|x| x.as_ref().map(|x| x.no));
        s.just.get().filter(|(_, n)| Some(*n) == no).map(|(id, _)| id)
    })
}

#[component]
fn Said() -> impl IntoView {
    let s = State::here();
    let text = calc(move || s.app.said.with(|x| x.as_ref().map(|x| x.text.clone()).unwrap_or_default()));
    let button = calc(move || s.app.said.with(|x| x.as_ref().and_then(|x| x.button.clone())));
    let undo = calc(move || button.with(|b| b.as_ref().is_some_and(|b| b.0 == t!(UNDO))));
    let just = just_done(s);
    let more = calc(move || match button.get() {
        Some((label, _)) if label != t!(UNDO) => label,
        _ if just.with(Option::is_some) => t!("Bản nhẹ").into(),
        _ => String::new(),
    });
    let press = move || {
        if let Some((_, run)) = button.get_untracked() {
            run.call(());
        }
    };
    let on_more = move |_: ev::MouseEvent| match just.get_untracked() {
        Some(id) => s.set_amount(id, Amount::Least, true),
        None => press(),
    };
    view! { <Toast text=text undo=undo more=more on_undo=On::from(move |_| press()) on_more=On::from(on_more) on_close=On::from(move |_| s.app.said.set(None)) /> }
}

/// Câu báo trên canvas: góc phải khi còn chỗ cạnh khay công cụ, không thì ngay trên khay.
#[component]
pub fn SaidToast() -> impl IntoView {
    let s = State::here();
    let on = calc(move || s.app.said.with(Option::is_some) && !(s.phone && (s.sel.with(Option::is_some) || s.writing())));
    let just = just_done(s);
    let look = move || {
        let side = (s.w.get() - tray_wide(s.w.get())) / 2.0;
        // Có hai nút thì cần chỗ rộng hơn, không thì chữ bị ép thành nhiều dòng.
        let need = if just.with(Option::is_some) { 440.0 } else { 330.0 };
        let at = if s.phone {
            // Trên cụm nút xem.
            "left: 50%; bottom: 150px; transform: translateX(-50%); max-width: calc(100% - 24px)".to_owned()
        } else if side >= need {
            format!("right: 20px; bottom: 20px; max-width: {}px", side - 36.0)
        } else {
            "left: 50%; bottom: 118px; transform: translateX(-50%); max-width: 520px".into()
        };
        format!("position: absolute; z-index: 5; width: max-content; {at}")
    };
    view! {
        <Show when=yes!(on)>
            <div data-keep style=look>
                <div style="animation: bz-rise .2s ease">
                    <Said />
                </div>
            </div>
        </Show>
    }
}

/// Điện thoại: câu báo đè lên trang chi tiết đang che màn.
#[component]
pub fn ToastAbove() -> impl IntoView {
    let s = State::here();
    let on = calc(move || s.phone && s.sel.with(Option::is_some) && s.app.said.with(Option::is_some));
    view! {
        <Show when=yes!(on)>
            <div style="position: absolute; z-index: 60; left: 12px; right: 12px; bottom: calc(88px - var(--kb, 0px) * 2); display: flex; justify-content: center; pointer-events: none">
                <div style="min-width: 0; pointer-events: auto; animation: bz-rise .2s ease">
                    <Said />
                </div>
            </div>
        </Show>
    }
}
