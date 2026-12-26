//! Từ ZetChat.dc.html của bản vẽ.
use super::dom::{focus, near, on_resize, typing};
use crate::prelude::*;
use wasm_bindgen::JsCast;

/// Một tin trong khung chat, kèm việc, bản nháp và gợi ý nằm dưới nó.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ChatLine {
    pub id: Id,
    pub me: bool,
    pub text: String,
    pub tasks: Vec<TaskLine>,
    /// "Xem thêm 5 việc", trống khi đã hiện hết.
    pub more: String,
    pub plan: Option<ChatPlan>,
    pub hints: Vec<String>,
}

/// Điều Zét đề nghị làm. Bấm "Làm đi" thì mới làm.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ChatPlan {
    pub rows: Vec<ChatRow>,
    pub open: bool,
    pub ok: bool,
    /// Kết quả, khi không còn chờ trả lời.
    pub said: String,
    pub undo: bool,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ChatRow {
    pub title: String,
    pub was: String,
    pub now: String,
    pub bits: Vec<ChatBit>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ChatBit {
    pub icon: String,
    /// Màu của icon. Trống là xám.
    #[serde(deserialize_with = "hue_word")]
    pub hue: Word,
    pub label: String,
}

/// Màu đọc lại từ lịch sử, chỉ nhận đúng những màu app có.
fn hue_word<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Word, D::Error> {
    let read = <String as serde::Deserialize>::deserialize(d)?;
    Ok(blitz_core::Hue::parse(&read).map_or("", blitz_core::Hue::as_str))
}

impl ChatBit {
    fn ink(&self) -> (&'static str, &'static str) {
        if self.hue.is_empty() { ("none", "var(--ink-3)") } else { ("var(--fill)", "var(--tink)") }
    }
}

#[derive(Clone, PartialEq)]
struct HintLine {
    at: usize,
    label: String,
}

#[derive(Clone, PartialEq)]
struct Row {
    line: ChatLine,
    /// Tin vừa tới thì trượt lên.
    fresh: bool,
}

#[component]
pub fn ZetChat(
    #[prop(into)] log: Signal<Vec<ChatLine>>,
    #[prop(into, optional)] busy: Signal<bool>,
    /// Một câu nhắc trên ô gõ, như khi mất mạng.
    #[prop(into, optional)]
    note: Signal<String>,
    #[prop(into, optional)] value: Signal<String>,
    /// Mở ra là gõ được ngay.
    #[prop(into, optional)]
    focused: Signal<bool>,
    #[prop(into, optional)] phone: Signal<bool>,
    #[prop(into, default = 22.into())] tail: Signal<i32>,
    #[prop(into, optional)] on_text: On<String>,
    #[prop(into, optional)] on_send: On<()>,
    #[prop(into, optional)] on_close: On<()>,
    #[prop(into, optional)] on_more: On<Id>,
    #[prop(into, optional)] on_yes: On<Id>,
    #[prop(into, optional)] on_no: On<Id>,
    #[prop(into, optional)] on_undo: On<Id>,
    /// Bấm gợi ý thứ mấy của tin nào.
    #[prop(into, optional)]
    on_hint: On<(Id, usize)>,
    #[prop(into, optional)] on_toggle: On<Id>,
    #[prop(into, optional)] on_open: On<Id>,
    #[prop(into, optional)] on_grab: On<(Id, ev::PointerEvent)>,
    /// Bảng đang che cuộc trò chuyện: "past", "trace", trống là không có.
    #[prop(into, optional)]
    panel: Signal<&'static str>,
    /// Bấm nút của một bảng trên đầu khung.
    #[prop(into, optional)]
    on_panel: On<&'static str>,
    /// Nội dung của bảng.
    #[prop(into, optional)]
    side: ViewFn,
    /// Có nút Tracing cho người lập trình.
    #[prop(into, optional)]
    tracing: Signal<bool>,
    /// Có nút nói.
    #[prop(into, optional)]
    voice: Signal<bool>,
    /// "open" đang mở micro, "listen" đang nghe, "think" đang đổi thành chữ, trống là không nói.
    #[prop(into, optional)]
    mic: Signal<&'static str>,
    #[prop(into, optional)]
    on_mic: On<()>,
) -> impl IntoView {
    let hearing = calc(move || mic.get() == "listen");
    let mic_icon = calc(move || if hearing.get() { "square" } else { "mic" }.to_owned());
    let mic_label = calc(move || match mic.get() {
        "" => t!("Nói thay vì gõ"),
        "listen" => t!("Nói xong"),
        _ => t!("Thôi nghe"),
    });
    let mic_face = calc(move || if hearing.get() { "var(--face)" } else { "var(--paper)" });
    let mic_edge = calc(move || if hearing.get() { "var(--edge)" } else { "var(--line-2)" });
    let mic_ink = calc(move || if hearing.get() { "var(--hink)" } else { "var(--ink-2)" });
    let mic_move = calc(move || if matches!(mic.get(), "open" | "think") { "bz-think .9s ease-in-out infinite" } else { "none" });
    let ask = calc(move || match mic.get() {
        "listen" => t!("Đang nghe…"),
        "think" => t!("Đang đổi giọng nói thành chữ…"),
        _ => t!("Nhắn cho Zét"),
    });
    let panel_body = StoredValue::new(side);
    let paneled = calc(move || !panel.get().is_empty());
    // Ẩn chứ không gỡ, để khung chat giữ nguyên chỗ đang cuộn.
    let talking = calc(move || if paneled.get() { "none" } else { "contents" });
    let title = calc(move || match panel.get() {
        "past" => t!("Lịch sử"),
        "trace" => "Tracing",
        _ => t!("Zét"),
    });
    let desk = calc(move || !phone.get());
    let shell = calc(move || if phone.get() { "min-height: 0" } else { "min-height: 300px; border: 3px solid #ffd21f; border-radius: 24px" });
    let head_look = calc(move || if phone.get() { "padding: 0 8px 0 16px; border-bottom: 2px solid var(--line)" } else { "padding: 0 8px 0 14px; border-radius: 20px 20px 0 0; background: var(--sun)" });
    let tap = calc(move || if phone.get() { 44.0 } else { 38.0 });
    let sign = calc(move || if phone.get() { 22.0 } else { 20.0 });
    let more_h = calc(move || if phone.get() { 40 } else { 34 });
    // Điện thoại: nằm trong Sheet, chừa vạch cuối màn khi không có bàn phím.
    let low = calc(move || if phone.get() { "calc(30px - min(20px, var(--kb, 0px)))" } else { "12px" });
    let rows = Memo::new(move |_| {
        log.with(|l| {
            let end = l.len().saturating_sub(1);
            l.iter().enumerate().map(|(i, line)| Row { line: line.clone(), fresh: i > 0 && i == end }).collect::<Vec<_>>()
        })
    });
    let side = |m: Row| if m.line.me { "flex-end" } else { "flex-start" };
    let rise = |m: Row| if m.fresh { "animation: bz-rise .22s ease" } else { "" };
    let round = |m: Row| if m.line.me { "16px 16px 5px 16px" } else { "16px 16px 16px 5px" };
    let paper = |m: Row| if m.line.me { "var(--mine)" } else { "var(--soft)" };
    let idle = calc(move || busy.get() || !mic.get().is_empty() || value.with(|v| v.trim().is_empty()));
    let mood = calc(move || if busy.get() { "think" } else { "idle" });
    let send_face = calc(move || if idle.get() { "var(--idle)" } else { "#2560f0" });
    let send_edge = calc(move || if idle.get() { "var(--ink-4)" } else { "#1a3fa8" });

    let (box_ref, log_ref, inner_ref) = (NodeRef::<html::Textarea>::new(), NodeRef::<html::Div>::new(), NodeRef::<html::Div>::new());
    // Người dùng chưa tự cuộn đi đâu thì khung chat tự bám theo tin mới.
    let (stick, want) = (StoredValue::new(true), StoredValue::new(0));
    // Chạy ở khung hình sau, lúc đó khung chat có thể đã đóng.
    // Tin mới: kéo xuống cuối, nhưng tin dài thì dừng ở đầu tin để đọc từ trên.
    let settle = move || {
        let last = |v: &web_sys::HtmlDivElement| {
            let all = v.query_selector_all("[data-msg]").ok()?;
            all.get(all.length().checked_sub(1)?)?.dyn_into::<web_sys::HtmlElement>().ok()
        };
        let Some((v, last)) = log_ref.try_get_untracked().flatten().and_then(|v| last(&v).map(|l| (v, l))) else { return };
        let low = v.scroll_height() - v.client_height();
        stick.set_value(true);
        v.set_scroll_top(if busy.try_get_untracked() == Some(true) { low } else { low.min(last.offset_top() - 14) });
        want.set_value(v.scroll_top());
    };
    let follow = move |_: &web_sys::HtmlElement| {
        if stick.try_get_value() == Some(true) {
            settle();
        }
    };
    on_resize(inner_ref, follow);
    on_resize(log_ref, follow);
    let seen = Memo::new(move |_| (log.with(|l| (l.len(), l.last().map(|m| m.id.clone()))), busy.get()));
    Effect::new(move |_| {
        seen.track();
        request_animation_frame(settle);
    });
    let back = move || {
        request_animation_frame(move || {
            if let Some(b) = box_ref.try_get_untracked().flatten() {
                focus(&b);
            }
        });
    };
    box_ref.on_load(move |_| {
        if focused.get_untracked() {
            back();
        }
    });
    let send = move || {
        if !idle.get_untracked() {
            on_send.call(());
        }
        back();
    };
    let on_key = move |e: ev::KeyboardEvent| {
        if e.key() == "Escape" && !typing(&e) && on_close.is_set() {
            e.stop_propagation();
            // Đang xem một bảng thì Escape đưa về cuộc trò chuyện trước.
            match panel.get_untracked() {
                "" => on_close.call(()),
                open => on_panel.call(open),
            }
        }
    };
    let on_type = move |e: ev::KeyboardEvent| {
        if e.key() == "Enter" && !e.shift_key() && !typing(&e) {
            e.prevent_default();
            send();
        }
    };
    let on_scroll = move |_| {
        if let Some((v, want)) = log_ref.try_get_untracked().flatten().zip(want.try_get_value()) {
            stick.set_value((v.scroll_top() - want).abs() < 3);
        }
    };
    // Bấm xong thì nút biến mất, nên trả con trỏ về ô gõ.
    let on_log_click = move |e: ev::MouseEvent| {
        if !phone.get_untracked() && near(&e, "button").is_some() && near(&e, "[data-say]").is_some() {
            back();
        }
    };
    let hints = |m: Signal<Row>| calc(move || m.with(|m| m.line.hints.iter().cloned().enumerate().map(|(at, label)| HintLine { at, label }).collect::<Vec<_>>()));
    let id = |m: Signal<Row>| m.with_untracked(|m| m.line.id.clone());
    view! {
        <div>
            <div role="dialog" aria-label=t!("Hỏi Zét") on:keydown=on_key style=css!("position: relative; width: 100%; height: 100%; box-sizing: border-box; background: var(--paper); {}; display: flex; flex-direction: column; color: var(--ink); font-family: Nunito, 'Segoe UI', sans-serif; font-weight: 700; font-size: 15px; line-height: 1.4", shell)>
                <div style=css!("flex: none; height: 54px; box-sizing: border-box; {}; display: flex; align-items: center; gap: 10px", head_look)>
                    <Zet size=36.0 hands=false mood=mood />
                    <div style="flex: 1; min-width: 0; font-size: 21px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.15">
                        <span>{txt!(title)}</span>
                    </div>
                    <div style="flex: none; display: flex; align-items: center">
                        <Show when=yes!(tracing)>
                            <IconButton icon="activity" label="Tracing" kind="plain" size=tap glyph=sign w=2.6 on_press=move |_| on_panel.call("trace") />
                        </Show>
                        <IconButton icon="history" label=t!("Lịch sử trò chuyện") kind="plain" size=tap glyph=sign w=2.6 on_press=move |_| on_panel.call("past") />
                        <IconButton icon="x" label=t!("Đóng chat") kind="plain" size=tap glyph=sign w=3.0 on_press=move |_| on_close.call(()) />
                    </div>
                </div>
                <div style=css!("display: {}", talking)>
                <div role="log" aria-live="polite" aria-label=t!("Tin nhắn") node_ref=log_ref on:scroll=on_scroll on:click=on_log_click style="flex: 1; min-height: 0; position: relative; overflow-y: auto; overscroll-behavior: contain; scrollbar-width: thin; scrollbar-color: var(--dash) transparent; user-select: text; -webkit-user-select: text">
                    <div node_ref=inner_ref style="padding: 14px 14px 8px; display: flex; flex-direction: column; gap: 14px">
                        <Each list=rows key=|_, m| m.line.id.clone() let:m>
                            <div data-msg=at!(m.line.id) style=move || format!("display: flex; flex-direction: column; align-items: {}; gap: 8px; {}", side(m.get()), rise(m.get()))>
                                <div style=move || format!("max-width: 88%; box-sizing: border-box; padding: 9px 13px; border-radius: {}; background: {}; white-space: pre-wrap; overflow-wrap: anywhere; text-wrap: pretty", round(m.get()), paper(m.get()))>
                                    <span>{txt!(m.line.text)}</span>
                                </div>
                                <Each list=sig!(m.line.tasks) key=|_, t| t.id.clone() let:t>
                                    <div style="width: 100%">
                                        <Show when=move || t.with(|t| t.paper())>
                                            <NoteChip title=sig!(t.title) hue=sig!(t.hue) icon=calc(move || t.with(|t| t.icon().to_owned())) date=sig!(t.date) selected=sig!(t.selected) on_open=row_on(on_open, t, |t| &t.id) on_grab=row_with(on_grab, t, |t| &t.id) />
                                        </Show>
                                        <Show when=move || t.with(|t| !t.paper())>
                                            <TaskChip title=sig!(t.title) priority=sig!(t.pr) date=sig!(t.date) done=sig!(t.done) selected=sig!(t.selected) on_toggle=row_on(on_toggle, t, |t| &t.id) on_open=row_on(on_open, t, |t| &t.id) on_grab=row_with(on_grab, t, |t| &t.id) />
                                        </Show>
                                    </div>
                                </Each>
                                <Show when=yes!(m.line.more)>
                                    <button type="button" data-say on:click=move |_| on_more.call(id(m)) style=css!("height: {}px; padding: 0 8px; border: 0; border-radius: 10px; background: transparent; color: var(--blue); font: 800 14px/1 Nunito, sans-serif; cursor: pointer", more_h)>
                                        <span>{txt!(m.line.more)}</span>
                                    </button>
                                </Show>
                                <Show when=yes!(m.line.plan)>
                                    {let p = calc(move || m.with(|m| m.line.plan.clone().unwrap_or_default()));
                                    view! {
                                    <div role="group" aria-label=t!("Bản nháp") style="width: 100%; box-sizing: border-box; padding: 4px 14px 8px; border: 2px solid var(--line-2); border-bottom-width: 5px; border-radius: 16px; background: var(--paper)">
                                        <Each list=sig!(p.rows) key=|i, _| i let:r>
                                            <div style="padding: 9px 0; border-bottom: 2px solid var(--dock)">
                                                <div style="overflow-wrap: anywhere; text-wrap: pretty; line-height: 1.35">
                                                    <span>{txt!(r.title)}</span>
                                                </div>
                                                <Show when=yes!(r.now)>
                                                    <div style="margin-top: 3px; display: flex; flex-wrap: wrap; align-items: center; gap: 2px 6px; font-size: 13px; font-weight: 800; color: var(--ink-3)">
                                                        <span>
                                                            <span>{txt!(r.was)}</span>
                                                        </span>
                                                        <Icon icon="arrow-right" size=15.0 fill="none" stroke="var(--ink-3)" w=2.8 />
                                                        <span style="color: var(--blue-2)">
                                                            <span>{txt!(r.now)}</span>
                                                        </span>
                                                    </div>
                                                </Show>
                                                <Show when=yes!(r.bits)>
                                                    <div style="margin-top: 3px; display: flex; flex-wrap: wrap; align-items: center; gap: 2px 12px; font-size: 13px; font-weight: 800; color: var(--ink-3)">
                                                        <Each list=sig!(r.bits) key=|i, _| i let:b>
                                                            <span data-hue=move || b.with(|b| Some(b.hue).filter(|h| !h.is_empty())) style="display: flex; align-items: center; gap: 5px">
                                                                <Icon icon=sig!(b.icon) size=15.0 fill=calc(move || b.with(|b| b.ink().0)) stroke=calc(move || b.with(|b| b.ink().1)) w=2.4 />
                                                                <span>{txt!(b.label)}</span>
                                                            </span>
                                                        </Each>
                                                    </div>
                                                </Show>
                                            </div>
                                        </Each>
                                        <Show when=yes!(p.open)>
                                            <div data-say style="padding-top: 9px; display: flex; justify-content: flex-end; gap: 6px">
                                                <Button label=t!("Thôi" @ "nút") kind="plain" on_press=move |_| on_no.call(id(m)) />
                                                <Button label=t!("Làm đi") kind="color" hue="yellow" on_press=move |_| on_yes.call(id(m)) />
                                            </div>
                                        </Show>
                                        <Show when=move || !p.with(|p| p.open)>
                                            <div style="min-height: 38px; padding-top: 5px; display: flex; align-items: center; gap: 8px; font-size: 14px; font-weight: 800; color: var(--ink-2)">
                                                <Show when=yes!(p.ok)>
                                                    <span data-hue="mint" aria-hidden="true" style="flex: none; width: 24px; height: 24px; box-sizing: border-box; border-radius: 8px; background: var(--face); border-bottom: 3px solid var(--edge); display: flex; align-items: center; justify-content: center; animation: bz-tick .3s ease">
                                                        <Icon icon="check" size=15.0 fill="none" stroke="var(--hink)" w=3.8 />
                                                    </span>
                                                </Show>
                                                <span style="flex: 1; min-width: 0">
                                                    <span>{txt!(p.said)}</span>
                                                </span>
                                                <Show when=yes!(p.undo)>
                                                    <button type="button" data-say on:click=move |_| on_undo.call(id(m)) style="flex: none; height: 38px; padding: 0 6px; border: 0; border-radius: 10px; background: transparent; color: var(--blue); font: 800 14px/1 Nunito, sans-serif; white-space: nowrap; cursor: pointer">
                                                        {t!("Hoàn tác")}
                                                    </button>
                                                </Show>
                                            </div>
                                        </Show>
                                    </div>
                                    }}
                                </Show>
                                <Each list=hints(m) key=|i, _| i let:h>
                                    <div data-say style="max-width: 100%">
                                        <Chip label=sig!(h.label) icon="" on_press=move |_| on_hint.call((id(m), h.with_untracked(|h| h.at))) />
                                    </div>
                                </Each>
                            </div>
                        </Each>
                        <Show when=yes!(busy)>
                            <div role="img" aria-label=t!("Zét đang nghĩ") style="align-self: flex-start; padding-top: 10px; display: flex; align-items: flex-end; gap: 8px">
                                <Zet size=48.0 mood="dance" />
                                <div style="height: 39px; box-sizing: border-box; padding: 0 15px; border-radius: 16px 16px 16px 5px; background: var(--soft); display: flex; align-items: center; gap: 6px">
                                    <span style="width: 8px; height: 8px; border-radius: 50%; background: var(--ink-3); animation: bz-think .9s ease-in-out infinite" />
                                    <span style="width: 8px; height: 8px; border-radius: 50%; background: var(--ink-3); animation: bz-think .9s ease-in-out .15s infinite" />
                                    <span style="width: 8px; height: 8px; border-radius: 50%; background: var(--ink-3); animation: bz-think .9s ease-in-out .3s infinite" />
                                </div>
                            </div>
                        </Show>
                    </div>
                </div>
                <Show when=yes!(note)>
                    <div role="status" style="flex: none; margin: 6px 12px 2px; padding: 7px 11px; border-radius: 12px; background: var(--soft); display: flex; align-items: center; gap: 8px; font-size: 13px; line-height: 1.35; color: var(--ink-2)">
                        <Icon icon="wifi-off" size=17.0 fill="none" stroke="var(--ink-2)" w=2.4 />
                        <span style="min-width: 0">
                            <span>{txt!(note)}</span>
                        </span>
                    </div>
                </Show>
                <div style=css!("flex: none; padding: 6px 12px {}", low)>
                    <div data-bar style="box-sizing: border-box; border: 2px solid var(--line-2); border-bottom-width: 5px; border-radius: 18px; padding: 4px 5px 4px 12px; display: flex; align-items: flex-end; gap: 8px; background: var(--paper)">
                        <textarea rows="1" node_ref=box_ref aria-label=t!("Nhắn cho Zét") placeholder=at!(ask) prop:value=txt!(value) on:input=move |e| on_text.call(event_target_value(&e)) on:keydown=on_type style="flex: 1; min-width: 0; min-height: 40px; max-height: 104px; box-sizing: border-box; padding: 9px 0; border: 0; outline: 0; resize: none; field-sizing: content; background: transparent; color: var(--ink); font: 700 15px/22px Nunito, sans-serif; scrollbar-width: thin" />
                        <Show when=yes!(voice)>
                            <button type="button" aria-label=at!(mic_label) title=at!(mic_label) aria-pressed=move || hearing.get().then_some("true") data-hue=move || hearing.get().then_some("coral") on:click=move |_| on_mic.call(()) style=css!("flex: none; width: 40px; height: 40px; box-sizing: border-box; padding: 0; border: 2px solid {}; border-bottom-width: 5px; border-radius: 50%; background: {}; display: flex; align-items: center; justify-content: center; cursor: pointer", mic_edge, mic_face)>
                                <span style=css!("display: flex; animation: {}", mic_move)>
                                    <Icon icon=mic_icon size=20.0 fill="none" stroke=mic_ink w=2.6 />
                                </span>
                            </button>
                        </Show>
                        <button type="button" aria-label=t!("Gửi") title=t!("Gửi") aria-disabled=at!(idle) on:click=move |_| send() style=css!("flex: none; width: 40px; height: 40px; box-sizing: border-box; padding: 0; border: 2px solid {}; border-bottom-width: 5px; border-radius: 50%; background: {}; display: flex; align-items: center; justify-content: center; cursor: pointer", send_edge, send_face)>
                            <Icon icon="arrow-up" size=20.0 fill="none" stroke="#ffffff" w=3.2 />
                        </button>
                    </div>
                </div>
                </div>
                <Show when=yes!(paneled)>
                    <div style=css!("flex: 1; min-height: 0; overflow-y: auto; overscroll-behavior: contain; scrollbar-width: thin; scrollbar-color: var(--dash) transparent; background: var(--paper); animation: bz-fade .16s ease; padding-bottom: {}", low)>
                        {move || panel_body.with_value(ViewFn::run)}
                    </div>
                </Show>
                <Show when=yes!(desk)>
                    <span aria-hidden="true" style=css!("position: absolute; right: {}px; bottom: -13px; width: 20px; height: 20px; box-sizing: border-box; background: var(--paper); border-right: 3px solid #ffd21f; border-bottom: 3px solid #ffd21f; rotate: 45deg", tail) />
                </Show>
            </div>
        </div>
    }
}
