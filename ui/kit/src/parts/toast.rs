//! Từ Toast.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn Toast(
    #[prop(into, default = "Xong rồi, đã cất vào Archive".into())] text: Signal<String>,
    #[prop(into, default = "auto".into())] kind: Signal<&'static str>, // ["auto","plain","done"]
    #[prop(into, default = true.into())] undo: Signal<bool>,
    #[prop(into, optional)] on_undo: On,
    #[prop(into, optional)] on_close: On,
    /// Chữ của một nút nữa sau "Hoàn tác". Trống là không có nút đó.
    #[prop(into, optional)]
    more: Signal<String>,
    #[prop(into, optional)] on_more: On,
    #[prop(into, optional)] phone: Signal<bool>,
) -> impl IntoView {
    let done = calc(move || match kind.get() {
        "auto" => text.get().starts_with(t!("Xong")),
        k => k == "done",
    });
    let pad = calc(move || if done.get() { 10 } else { 18 });
    let tap = calc(move || if phone.get() { 42 } else { 38 });
    let out = calc(move || if phone.get() { 40 } else { 34 });
    view! {
        <div>
            <div role="status" style=css!("width: max-content; max-width: 100%; box-sizing: border-box; min-height: 54px; padding: 6px 8px 6px {}px; border-radius: 16px; background: var(--slab); border-bottom: 5px solid #0f1330; display: flex; align-items: center; gap: 12px; color: #ffffff; font-size: 15px; font-weight: 700", pad)>
                <Show when=yes!(done)>
                    <span data-hue="mint" aria-hidden="true" style="flex: none; width: 32px; height: 32px; box-sizing: border-box; border-radius: 10px; background: var(--face); border-bottom: 4px solid var(--edge); display: flex; align-items: center; justify-content: center; animation: bz-tick .3s ease">
                        <Icon icon="check" size=19.0 fill="none" stroke="var(--hink)" w=3.8 />
                    </span>
                </Show>
                <span style="min-width: 0">
                    <span>{txt!(text)}</span>
                </span>
                <Show when=yes!(undo)>
                    <button type="button" on:click=fire!(on_undo) style=css!("flex: none; height: {}px; padding: 0 12px; border: 0; border-radius: 10px; background: transparent; color: #ffd21f; font: 800 15px Nunito, sans-serif; white-space: nowrap; cursor: pointer", tap)>
                        {t!("Hoàn tác")}
                    </button>
                </Show>
                <Show when=yes!(more)>
                    <button type="button" on:click=fire!(on_more) style=css!("flex: none; height: {}px; padding: 0 12px; border: 0; border-radius: 10px; background: transparent; color: #ffd21f; font: 800 15px Nunito, sans-serif; white-space: nowrap; cursor: pointer", tap)>
                        <span>{txt!(more)}</span>
                    </button>
                </Show>
                <button type="button" on:click=fire!(on_close) aria-label=t!("Đóng thông báo") style=css!("flex: none; width: {}px; height: {}px; margin-left: -8px; padding: 0; border: 0; background: transparent; display: flex; align-items: center; justify-content: center; cursor: pointer", out, tap)>
                    <Icon icon="x" size=16.0 fill="none" stroke="var(--line-2)" w=3.0 />
                </button>
            </div>
        </div>
    }
}
