//! Từ ResultCard.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn ResultCard(
    #[prop(into, default = "Khách giữ chỗ trong 30 giây, không phải gọi điện nữa".into())] text: Signal<String>,
    #[prop(into, default = "App đặt bàn cà phê, tháng 12/2026".into())] from: Signal<String>,
    #[prop(into, default = true.into())] big: Signal<bool>,
    #[prop(into, default = true.into())] cv: Signal<bool>,
    #[prop(into, optional)] editing: Signal<bool>,
    #[prop(into, optional)] look: Signal<Look>,
    #[prop(into, optional)] input_ref: NodeRef<html::Textarea>,
    #[prop(into, optional)] on_cv: On,
    #[prop(into, optional)] on_edit: On,
    #[prop(into, optional)] on_text: On<String>,
    #[prop(into, optional)] on_key: On<ev::KeyboardEvent>,
    #[prop(into, optional)] on_done: On<ev::FocusEvent>,
    #[prop(into, optional)] phone: Signal<bool>,
) -> impl IntoView {
    let way = calc(move || if phone.get() { "column" } else { "row" });
    let pic = calc(move || if phone.get() { "height: 218px; border-bottom: 2px solid var(--line)" } else { "width: 38%; border-right: 2px solid var(--line)" });
    let room = calc(move || if phone.get() { "13px 16px 10px" } else { "20px 22px 16px" });
    let big1 = calc(move || if phone.get() { 22 } else { 26 });
    let small = calc(move || !big.get());
    let still = calc(move || !editing.get());
    view! {
        <div>
            <div style="height: 100%">
                <Show when=yes!(big)>
                    <article style=css!("width: 100%; min-height: 216px; box-sizing: border-box; background: var(--paper); border: 2px solid var(--line); border-bottom: 7px solid var(--line); border-radius: 24px; overflow: hidden; display: flex; flex-direction: {}", way)>
                        <div style=css!("flex: none; {}", pic)>
                            <FileThumb f={look} {..} style="height: 100%" />
                        </div>
                        <div style=css!("flex: 1; min-width: 0; padding: {}; display: flex; flex-direction: column; gap: 8px", room)>
                            <Show when=yes!(still)>
                                <button type="button" on:click=fire!(on_edit) title=t!("Bấm để sửa") style=css!("width: 100%; padding: 0; border: 0; background: transparent; color: var(--ink); font-size: {}px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.22; text-align: left; text-wrap: pretty; cursor: text", big1)>
                                    <span>{txt!(text)}</span>
                                </button>
                            </Show>
                            <Show when=yes!(editing)>
                                <textarea aria-label=t!("Sửa kết quả") rows="1" node_ref=input_ref prop:value=txt!(text) on:input=fire!(on_text) on:keydown=fire!(on_key) on:focusout=fire!(on_done) style=css!("display: block; field-sizing: content; width: calc(100% + 20px); box-sizing: border-box; padding: 6px 10px; margin: -6px -10px; border: 0; border-radius: 10px; outline: 2px solid #4cc3ff; resize: none; background: var(--wash); color: var(--ink); font-size: {}px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.22", big1) />
                            </Show>
                            <span style="font-size: 14px; line-height: 1.35; font-weight: 700; color: var(--ink-3)">
                                <span>{txt!(from)}</span>
                            </span>
                            <div style="margin-top: auto; padding-top: 6px">
                                <CvSwitch on=cv what=text on_press=on_cv />
                            </div>
                        </div>
                    </article>
                </Show>
                <Show when=yes!(small)>
                    <article style="width: 100%; height: 100%; box-sizing: border-box; background: var(--paper); border: 2px solid var(--line); border-bottom: 6px solid var(--line); border-radius: 20px; padding: 14px 16px 10px; display: flex; flex-direction: column; gap: 10px">
                        <div style="display: flex; align-items: flex-start; gap: 13px">
                            <span style="flex: none; display: block; width: 66px; height: 66px; border-radius: 14px; overflow: hidden">
                                <FileThumb f={look} {..} style="height: 100%" />
                            </span>
                            <div style="flex: 1; min-width: 0; display: flex; flex-direction: column; gap: 4px">
                                <Show when=yes!(still)>
                                    <button type="button" on:click=fire!(on_edit) title=t!("Bấm để sửa") style="width: 100%; padding: 0; border: 0; background: transparent; color: var(--ink); font: 800 16px/1.32 Nunito, sans-serif; text-align: left; text-wrap: pretty; cursor: text">
                                        <span>{txt!(text)}</span>
                                    </button>
                                </Show>
                                <Show when=yes!(editing)>
                                    <textarea aria-label=t!("Sửa kết quả") rows="1" node_ref=input_ref prop:value=txt!(text) on:input=fire!(on_text) on:keydown=fire!(on_key) on:focusout=fire!(on_done) style="display: block; field-sizing: content; width: calc(100% + 20px); box-sizing: border-box; padding: 6px 10px; margin: -6px -10px; border: 0; border-radius: 10px; outline: 2px solid #4cc3ff; resize: none; background: var(--wash); color: var(--ink); font: 800 16px/1.32 Nunito, sans-serif" />
                                </Show>
                                <span style="font-size: 14px; line-height: 1.35; font-weight: 700; color: var(--ink-3)">
                                    <span>{txt!(from)}</span>
                                </span>
                            </div>
                        </div>
                        <div style="margin-top: auto">
                            <CvSwitch on=cv what=text on_press=on_cv />
                        </div>
                    </article>
                </Show>
            </div>
        </div>
    }
}
