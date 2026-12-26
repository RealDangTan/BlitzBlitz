//! Từ SectionPill.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn SectionPill(
    #[prop(into, default = "Sáng tạo".into())] title: Signal<String>,
    #[prop(into, default = "grape".into())] hue: Signal<&'static str>, // ["yellow","sky","coral","grape","mint","pink"]
    #[prop(into, optional)] editing: Signal<bool>,
    /// Bảng màu lệch sang bên này để không ra ngoài khung.
    #[prop(into, optional)] nudge: Signal<f64>,
    /// Có nút bỏ section.
    #[prop(into, optional)] can_drop: Signal<bool>,
    #[prop(into, optional)] on_press: On,
    #[prop(into, optional)] on_text: On<String>,
    #[prop(into, optional)] on_key: On<ev::KeyboardEvent>,
    #[prop(into, optional)] on_hue: On<&'static str>,
    #[prop(into, optional)] on_done: On,
    #[prop(into, optional)] on_drop: On,
    #[prop(optional)] input_ref: NodeRef<html::Input>,
    #[prop(into, optional)] phone: Signal<bool>,
) -> impl IntoView {
    let hit = calc(move || if phone.get() { 40.0 } else { 34.0 });
    let press = calc(move || on_press.is_set() && !editing.get());
    let still = calc(move || !on_press.is_set() && !editing.get());
    let wide = calc(move || pill_input(&title.get()));
    view! {
        <div>
            <div data-hue=at!(hue) style="width: max-content; position: relative">
                <Show when=yes!(still)>
                    <div style="width: max-content; height: 40px; padding: 0 27px; box-sizing: border-box; background: var(--paper); border: 2px solid var(--edge); border-bottom: 5px solid var(--edge); border-radius: 14px; display: flex; align-items: center; justify-content: center; color: var(--tink); font-size: 17px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.15">
                        <span>{txt!(title)}</span>
                    </div>
                </Show>
                <Show when=yes!(press)>
                    <button type="button" on:click=fire!(on_press) title=t!("Đổi tên, đổi màu section") style="width: max-content; height: 40px; padding: 0 27px; box-sizing: border-box; background: var(--paper); border: 2px solid var(--edge); border-bottom: 5px solid var(--edge); border-radius: 14px; display: flex; align-items: center; justify-content: center; color: var(--tink); font-size: 17px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.15; cursor: pointer">
                        <span>{txt!(title)}</span>
                    </button>
                </Show>
                <Show when=yes!(editing)>
                    <input data-section-name aria-label=t!("Tên section") placeholder=t!("Tên section") node_ref=input_ref prop:value=txt!(title) on:input=fire!(on_text) on:keydown=fire!(on_key) style=css!("display: block; width: {}px; height: 40px; padding: 0 14px; box-sizing: border-box; background: var(--paper); border: 2px solid var(--blue); border-bottom: 5px solid var(--blue); border-radius: 14px; outline: 0; text-align: center; color: var(--tink); font-size: 17px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.15", wide) />
                    <div style=css!("position: absolute; z-index: 1; left: 50%; top: 48px; width: max-content; margin-left: {}px; transform: translateX(-50%); box-sizing: border-box; background: var(--paper); border: 2px solid var(--line-2); border-bottom: 5px solid var(--line-2); border-radius: 16px; padding: 10px 10px 8px; display: flex; align-items: center; gap: 6px; animation: bz-fade .16s ease", nudge)>
                        <ColorPick hue=hue on_pick=on_hue phone=phone />
                        <Show when=yes!(can_drop)>
                            <IconButton icon="trash-2" label=t!("Bỏ section trống này") kind="plain" size=hit glyph=19.0 on_press=on_drop />
                        </Show>
                        <IconButton icon="check" label=t!("Xong") kind="plain" size=hit glyph=20.0 w=3.6 on_press=on_done />
                    </div>
                </Show>
            </div>
        </div>
    }
}

/// Bề ngang ô nhập tên, theo độ dài của tên.
pub(crate) fn pill_input(title: &str) -> f64 {
    (title.encode_utf16().count() as f64 * 10.0 + 50.0).clamp(140.0, 260.0)
}
