//! Từ Sticky.dc.html của bản vẽ.
use super::markdown_text::open_under;
use crate::prelude::*;

#[component]
pub fn Sticky(
    #[prop(into, default = "Khách ngại gọi điện để giữ chỗ".into())] text: Signal<String>,
    #[prop(into, default = "yellow".into())] hue: Signal<&'static str>, // ["yellow","sky","coral","grape","mint","pink"]
    #[prop(into, default = 146.0.into())] width: Signal<f64>,
    #[prop(into, default = 140.0.into())] height: Signal<f64>,
    /// Người dùng đã tự kéo cỡ: tờ giấy đúng `width` x `height`, chữ thừa thì cắt gọn. Bình thường `height` chỉ là
    /// chiều cao tối thiểu, tờ giấy tự dài ra theo chữ.
    #[prop(into, optional)]
    fixed: Signal<bool>,
    #[prop(into, optional)] tilt: Signal<f64>,
    #[prop(into, default = 17.0.into())] font: Signal<f64>,
    #[prop(into, optional)] place: Signal<String>,
    #[prop(into, optional)] done: Signal<bool>,
    #[prop(into, optional)] on_tick: On,
    #[prop(into, optional)] input_ref: NodeRef<html::Textarea>,
    #[prop(into, optional)] on_text: On<String>,
    #[prop(into, optional)] on_blur: On<ev::FocusEvent>,
    #[prop(into, optional)] on_grab: On<ev::PointerEvent>,
    #[prop(into, optional)] on_remove: On,
) -> impl IntoView {
    let edit = on_text.is_set();
    let can_drop = on_remove.is_set();
    // Có nơi đợi ngừng tay rồi mới lưu, nên chữ đang gõ được giữ riêng ở đây để tờ giấy theo kịp từng phím.
    let now = RwSignal::new(text.get_untracked());
    Effect::new(move |was: Option<String>| {
        let t = text.get();
        if was.as_ref() != Some(&t) && now.with_untracked(|n| *n != t) {
            now.set(t.clone());
        }
        t
    });
    let empty = calc(move || now.with(String::is_empty));
    let typing = RwSignal::new(false);
    // Ô nhập luôn nằm đó, trong suốt cho tới khi được gõ: bấm vào chữ là con trỏ vào đúng chỗ, và nơi nào tìm ô để
    // đưa con trỏ vào cũng thấy.
    let writing = calc(move || edit && (typing.get() || empty.get()));
    let has_task = calc(move || !place.with(String::is_empty));
    let gap = if can_drop { 10.0 } else { 0.0 };
    let foot = calc(move || if has_task.get() { 34.0 } else { 0.0 });
    let inner = calc(move || (height.get() - 32.0 - gap - foot.get()).max(0.0));
    let room = calc(move || fixed.get().then(|| inner.get()));
    let least = calc(move || if fixed.get() { "height" } else { "min-height" });
    let trim = calc(move || if fixed.get() { "; overflow: hidden" } else { "" });
    let shown = calc(move || if empty.get() { t!("Viết ghi chú").to_owned() } else { now.get() });
    let look = calc(move || match (writing.get(), empty.get(), done.get()) {
        (true, ..) => "opacity: 0",
        (_, true, _) => "opacity: .72",
        (.., true) => "text-decoration: line-through; opacity: .78",
        _ => "",
    });
    // Cỡ cố định thì ô nhập cuộn bên trong, còn không thì nó tự cao theo chữ.
    let fill = calc(move || if fixed.get() { "height: 100%; overflow: hidden auto" } else { "field-sizing: content; align-self: stretch; overflow: hidden" });
    let seen = calc(move || if writing.get() { 1.0 } else { 0.0 });
    let write = move |e: ev::Event| {
        let t = event_target_value(&e);
        now.set(t.clone());
        on_text.call(t);
    };
    let leave = move |e: ev::FocusEvent| {
        // Trình duyệt còn báo cả khi tờ giấy vừa bị gỡ.
        typing.try_set(false);
        // Lần bấm sau phải trúng chữ đang thấy, tức là phần đầu.
        event_target::<web_sys::HtmlTextAreaElement>(&e).set_scroll_top(0);
        on_blur.call(e);
    };
    let press = move |e: ev::MouseEvent| {
        if (e.ctrl_key() || e.meta_key()) && !writing.get_untracked() && open_under(&e) {
            e.prevent_default();
        }
    };
    view! {
        <div>
            <div data-hue=at!(hue) style=css!("width: {}px; {}: {}px; box-sizing: border-box; background: var(--face); position: relative; box-shadow: 0 5px 0 var(--edge); border-radius: 6px; padding: 16px 14px; transform: rotate({}deg); color: var(--hink); font-size: {}px; line-height: 1.3; font-weight: 800; --md-link: var(--hink); --md-code: rgba(255, 255, 255, .45); --md-quote: rgba(255, 255, 255, .35); --md-bold: .04em", width, least, height, tilt, font)>
                <div style=move || format!("display: grid; grid-template: minmax(0, 1fr) / minmax(0, 1fr); {}: {}px; margin: {gap}px 0 {}px{}", least.get(), inner.get(), foot.get(), trim.get())>
                    <div aria-hidden=edit.then_some("true") style=css!("grid-area: 1 / 1; {}", look)>
                        <MarkdownText text=shown room=room quiet=true />
                    </div>
                    <Show when=move || edit>
                        <textarea aria-label=t!("Ghi chú") placeholder=t!("Viết ghi chú") node_ref=input_ref prop:value=txt!(now) on:mousedown=press on:input=write on:focusin=move |_| typing.set(true) on:focusout=leave style=css!("grid-area: 1 / 1; position: relative; display: block; width: 100%; box-sizing: border-box; margin: 0; padding: 0; border: 0; outline: 0; resize: none; background: transparent; color: inherit; font: inherit; {}; opacity: {}", fill, seen) />
                    </Show>
                </div>
                <Show when=move || can_drop>
                    <div on:pointerdown=fire!(on_grab) style="position: absolute; inset: 0 0 auto; height: 26px; display: flex; justify-content: flex-end; cursor: grab; touch-action: none">
                        <button type="button" aria-label=t!("Xóa ghi chú") title=t!("Xóa ghi chú") on:click=fire!(on_remove) style="width: 28px; height: 28px; padding: 0; border: 0; background: transparent; display: flex; align-items: center; justify-content: center; cursor: pointer">
                            <Icon icon="x" size=15.0 fill="none" stroke="var(--hink)" w=2.8 />
                        </button>
                    </div>
                </Show>
                <Show when=yes!(has_task)>
                    <div style="position: absolute; left: 12px; right: 8px; bottom: 10px; display: flex; align-items: center; gap: 8px; font-size: 13px; line-height: 1.2">
                        <TaskCheck priority="none" done=done size=28.0 on_press=on_tick />
                        <span style="flex: 1; min-width: 0; display: flex; align-items: center; gap: 5px">
                            <Icon icon="link" size=15.0 fill="none" stroke="var(--hink)" w=2.6 />
                            <span style="min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap">
                                <span>{txt!(place)}</span>
                            </span>
                        </span>
                    </div>
                </Show>
            </div>
        </div>
    }
}
