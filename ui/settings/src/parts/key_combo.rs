//! Từ KeyCombo.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn KeyCombo(
    #[prop(into)] keys: Signal<String>,
    #[prop(into)] what: Signal<String>,
    #[prop(into, optional)] fixed: Signal<bool>,
    #[prop(into, optional)] listening: Signal<bool>,
    #[prop(into, optional)] on_press: On,
    #[prop(into, optional)] on_key: On<ev::KeyboardEvent>,
    /// Đưa con trỏ bàn phím vào đây ngay khi bắt đầu đợi.
    #[prop(optional)] grab: bool,
) -> impl IntoView {
    let caps = calc(move || keys.with(|k| k.split_whitespace().map(str::to_owned).collect::<Vec<_>>()));
    let still = fixed;
    let hear = calc(move || !fixed.get() && listening.get());
    let can = calc(move || !fixed.get() && !listening.get());
    let aria = calc(move || t!("Đổi phím {}, đang là {}", what.get(), keys.get()));
    // Đợi phím mới thì con trỏ phải đứng ở đây, không thì phím bấm xuống không tới được.
    let ear = NodeRef::<html::Button>::new();
    Effect::new(move |_| {
        if let Some(ear) = ear.get().filter(|_| grab) {
            let calm = web_sys::FocusOptions::new();
            calm.set_prevent_scroll(true);
            let _ = ear.focus_with_options(&calm);
        }
    });
    view! {
        <div>
            <div>
                <Show when=yes!(still)>
                    <span style="display: flex; align-items: center; gap: 5px; padding: 0 6px">
                        <Each list=caps key=|i, _| i let:k>
                            <KeyCap label=k />
                        </Each>
                    </span>
                </Show>
                <Show when=yes!(can)>
                    <button type="button" on:click=fire!(on_press) aria-label=at!(aria) title=t!("Bấm để đổi phím") style="min-height: 48px; padding: 0 6px; border: 2px dashed transparent; border-radius: 14px; background: var(--soft); display: flex; align-items: center; gap: 5px; cursor: pointer">
                        <Each list=caps key=|i, _| i let:k>
                            <KeyCap label=k />
                        </Each>
                    </button>
                </Show>
                <Show when=yes!(hear)>
                    <button type="button" node_ref=ear on:click=fire!(on_press) on:keydown=fire!(on_key) style="min-height: 48px; padding: 0 16px; border: 2px dashed var(--blue); border-radius: 14px; background: var(--soft); color: var(--blue-2); font: 800 15px/1.2 Nunito, sans-serif; white-space: nowrap; cursor: pointer">
                        {t!("Bấm phím mới")}
                    </button>
                </Show>
            </div>
        </div>
    }
}
