//! Từ AddTaskBar.dc.html của bản vẽ.
use crate::prelude::*;

/// Thanh đang đóng rộng từ đây mới có nút ngày và nút mức quan trọng.
const PICKERS: f64 = 480.0;
/// Và từ đây mới có nút đính kèm và nút nói.
const EXTRAS: f64 = 300.0;

#[component]
pub fn AddTaskBar(
    #[prop(into, default = "Add task".into())] hint: Signal<String>,
    #[prop(into, default = t!("Mô tả, dán ảnh vào cũng được").into())] note: Signal<String>,
    #[prop(into, optional)] open: Signal<bool>,
    #[prop(into, default = "small".into())] note_size: Signal<&'static str>, // ["slim","peek","small","tall"]
    #[prop(into, default = (-1).into())] note_line: Signal<i32>,
    #[prop(into, default = "auto".into())] tall: Signal<String>,
    #[prop(into, optional)] big: Signal<bool>,
    #[prop(into, optional)] mic_on: Signal<bool>,
    #[prop(into, optional)] date_on: Signal<bool>,
    #[prop(into, optional)] matrix_on: Signal<bool>,
    #[prop(into, optional)] clip_on: Signal<bool>,
    /// Đang soạn thứ không có mức quan trọng, như đếm ngày: không có nút của nó.
    #[prop(into, optional)]
    plain: Signal<bool>,
    #[prop(into, optional)] value: Signal<String>,
    #[prop(into, optional)] note_value: Signal<String>,
    #[prop(into, optional)] input_ref: NodeRef<html::Input>,
    #[prop(into, optional)] on_text: On<String>,
    #[prop(into, optional)] on_focus: On<ev::FocusEvent>,
    #[prop(into, optional)] on_key: On<ev::KeyboardEvent>,
    #[prop(into, optional)] on_note: On<String>,
    #[prop(into, optional)] on_note_press: On,
    #[prop(into, optional)] on_note_focus: On<ev::FocusEvent>,
    #[prop(into, optional)] on_note_key: On<ev::KeyboardEvent>,
    #[prop(into, optional)] on_note_escape: On<ev::KeyboardEvent>,
    #[prop(into, optional)] on_note_ready: On<DocHandle>,
    #[prop(into, optional)] on_note_files: On<Vec<web_sys::File>>,
    #[prop(into, optional)] on_big: On,
    #[prop(into, optional)] on_keep: On,
    #[prop(into, optional)] on_mic: On,
    #[prop(into, optional)] on_date: On,
    #[prop(into, optional)] on_matrix: On,
    #[prop(into, optional)] on_clip: On,
    #[prop(into, optional)] on_send: On,
    #[prop(into, optional)] phone: Signal<bool>,
    /// Bề ngang của thanh trên máy tính. Hẹp quá thì lúc đang đóng nó bỏ bớt nút, để còn chỗ cho chữ gợi ý; mở ra là
    /// có lại đủ. Trống là rộng.
    #[prop(into, optional)]
    room: Signal<Option<f64>>,
    /// Các chip dưới mô tả.
    #[prop(optional)]
    children: Option<ChildrenFn>,
) -> impl IntoView {
    let shut = calc(move || phone.get() && !open.get());
    let tools = calc(move || !shut.get());
    let fits = move |least: f64| calc(move || open.get() || room.get().is_none_or(|w| w >= least));
    let leveled = calc(move || !plain.get());
    let (pickers, extras) = (fits(PICKERS), fits(EXTRAS));
    let line = calc(move || if extras.get() { "44px minmax(0, 1fr)" } else { "0 minmax(0, 1fr)" });
    let low = calc(move || if shut.get() { 58 } else { 66 });
    let side = calc(move || if shut.get() { 6 } else { 12 });
    let clip_say = calc(move || if shut.get() { t!("Thêm") } else { t!("Đính kèm ảnh, file, board, link") });
    let shell = calc(move || {
        if phone.get() && open.get() {
            "background: var(--paper); border: 0 solid var(--line-2); border-top-width: 2px; border-radius: 24px 24px 0 0"
        } else {
            "background: var(--paper); border: 2px solid var(--line-2); border-bottom: 6px solid var(--line-2); border-radius: 20px"
        }
    });
    let base = calc(move || if open.get() { 4 } else { 1 });
    let spot = calc(move || if open.get() { "grid-column: 1 / -1; grid-row: 1; padding: 6px 54px 0 6px" } else { "grid-column: 2; grid-row: 1" });
    let type_ = calc(move || {
        if open.get() {
            format!("font: 800 {}px/1.2 'Baloo 2', Nunito, sans-serif", if phone.get() { 21 } else { 24 })
        } else {
            "font: 800 18px Nunito, sans-serif".into()
        }
    });
    let rows = calc(move || {
        let least = match note_size.get() {
            _ if tall.get() != "auto" => 64,
            "slim" => 40,
            "peek" => 64,
            "tall" => 272,
            _ => 76,
        };
        if open.get() { format!("grid-template-rows: auto minmax({least}px, 1fr) auto auto") } else { String::new() }
    });
    let big_icon = calc(move || if big.get() { "minimize-2" } else { "maximize-2" });
    let big_say = calc(move || if big.get() { t!("Thu nhỏ") } else { t!("Phóng to") });
    let note_scroll = calc(move || if note_size.get() == "tall" { "auto" } else { "hidden" });
    let fade = calc(move || {
        let cut = note_size.get() == "peek" || (note_size.get() == "slim" && !note_value.get().is_empty());
        if cut { "-webkit-mask-image: linear-gradient(#000 40%, transparent); mask-image: linear-gradient(#000 40%, transparent)" } else { "" }
    });
    let children = StoredValue::new(children);
    let has_chips = children.with_value(Option::is_some);
    let inside = move || children.with_value(Clone::clone).map(|c| c());
    view! {
        <div>
            <div data-bar style=css!("width: 100%; height: {}; min-height: {}px; box-sizing: border-box; {}; padding: 0 {}px; display: grid; grid-template-columns: {} auto; {}; column-gap: 10px; align-items: center; align-content: end; overflow: clip; interpolate-size: allow-keywords; transition: height .26s ease", tall, low, shell, side, line, rows)>
                <Show when=yes!(extras)>
                    <span style=css!("grid-column: 1; grid-row: {}", base)>
                        <IconButton icon="plus" label=clip_say size=44.0 glyph=23.0 w=3.2 on=clip_on on_press=on_clip />
                    </span>
                </Show>
                <label data-quiet style=css!("{}; min-width: 0; display: flex; align-items: center", spot)>
                    <input aria-label=at!(hint) placeholder=at!(hint) node_ref=input_ref prop:value=txt!(value) on:input=fire!(on_text) on:focusin=fire!(on_focus) on:keydown=fire!(on_key) style=css!("flex: 1; min-width: 0; width: 100%; height: 48px; padding: 0; border: 0; outline: 0; background: transparent; color: var(--ink); text-overflow: ellipsis; {}", type_) />
                </label>
                <Show when=yes!(open)>
                    <span on:mousedown=fire!(on_keep) style="grid-column: 1 / -1; grid-row: 1; justify-self: end; align-self: start; padding-top: 8px">
                        <IconButton icon=big_icon label=big_say size=40.0 glyph=19.0 on_press=on_big />
                    </span>
                    <div data-note role="group" tabindex="0" aria-label=at!(note) on:click=fire!(on_note_press) on:focusin=fire!(on_note_focus) on:keydown=fire!(on_note_key) style=css!("grid-column: 1 / -1; grid-row: 2; align-self: stretch; contain: size; margin: 0 -12px; padding: 2px 18px 8px; box-sizing: border-box; overflow-x: hidden; overflow-y: {}; outline: 0; cursor: text; scrollbar-width: thin; scrollbar-color: var(--line-2) transparent; {}", note_scroll, fade)>
                        <MarkdownDoc phone=phone text=note_value pic_height="200" line=note_line on_text=on_note on_escape=on_note_escape on_ready=on_note_ready on_files=on_note_files />
                    </div>
                    <Show when=move || has_chips>
                        <div data-chips style="grid-column: 1 / -1; grid-row: 3; margin: 0 -12px; padding: 10px 12px 0; border-top: 2px solid var(--line); display: flex; flex-wrap: wrap; gap: 8px">
                            {inside()}
                        </div>
                    </Show>
                </Show>
                <div style=css!("grid-column: 3; grid-row: {}; height: 58px; display: flex; align-items: center; gap: 8px", base)>
                    <Show when=yes!(extras)>
                        <IconButton icon="mic" label=t!("Nói để thêm task") size=44.0 glyph=21.0 on=mic_on on_press=on_mic />
                    </Show>
                    <Show when=yes!(tools)>
                        <Show when=yes!(pickers)>
                            <IconButton icon="calendar" label=t!("Ngày") size=44.0 glyph=21.0 on=date_on on_press=on_date />
                            <Show when=yes!(leveled)>
                                <IconButton icon="grid-2x2" label=t!("Mức quan trọng và effort") size=44.0 glyph=21.0 on=matrix_on on_press=on_matrix />
                            </Show>
                        </Show>
                        <IconButton icon="arrow-right" label=t!("Thêm") kind="primary" size=48.0 glyph=24.0 on_press=on_send />
                    </Show>
                </div>
            </div>
        </div>
    }
}
