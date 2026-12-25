//! Từ PhotoDrop.dc.html của bản vẽ.
use crate::dom::{dropped_files, files_in};
use crate::prelude::*;

#[component]
pub fn PhotoDrop(
    #[prop(into, optional)] on_files: On<Vec<web_sys::File>>,
    #[prop(into, optional)] phone: Signal<bool>,
) -> impl IntoView {
    let hot = RwSignal::new(false);
    let edge = calc(move || if hot.get() { "var(--blue)" } else { "var(--ring)" });
    let bg = calc(move || if hot.get() { "var(--pick-2)" } else { "var(--soft)" });
    let hint = calc(move || match (hot.get(), phone.get()) {
        (true, _) => t!("Thả ra để đặt lên board"),
        (_, true) => t!("Một hay nhiều ảnh cùng lúc"),
        _ => t!("Hoặc thả một hay nhiều ảnh vào đây"),
    });
    let give = move |files: Vec<web_sys::File>| {
        if !files.is_empty() {
            on_files.call(files);
        }
    };
    let over = move |e: ev::DragEvent| {
        e.prevent_default();
        if !hot.get_untracked() {
            hot.set(true);
        }
    };
    let drop = move |e: ev::DragEvent| {
        e.prevent_default();
        e.stop_propagation();
        hot.set(false);
        give(dropped_files(&e));
    };
    let pick = move |e: ev::Event| {
        let input = event_target::<web_sys::HtmlInputElement>(&e);
        let files = files_in(input.files());
        // Để chọn lại đúng file đó lần nữa vẫn được.
        input.set_value("");
        give(files);
    };
    view! {
        <div>
            <label on:dragover=over on:dragleave=move |_| hot.set(false) on:drop=drop style=css!("position: relative; width: 100%; min-height: 84px; box-sizing: border-box; padding: 12px 16px; border: 3px dashed {}; border-radius: 18px; background: {}; display: flex; align-items: center; gap: 14px; cursor: pointer", edge, bg)>
                <span data-hue="sky" style="flex: none; width: 50px; height: 50px; box-sizing: border-box; background: var(--face); border: 2px solid var(--edge); border-bottom: 6px solid var(--edge); border-radius: 16px; display: flex; align-items: center; justify-content: center">
                    <Icon icon="upload" size=26.0 fill="none" stroke="var(--hink)" w=2.6 />
                </span>
                <span style="min-width: 0">
                    <span style="display: block; font-size: 17px; line-height: 1.3; font-weight: 800; color: var(--blue-2)">
                        {t!("Chọn từ máy")}
                    </span>
                    <span style="display: block; margin-top: 2px; font-size: 14px; line-height: 1.35; color: var(--ink-2)">
                        <span>{txt!(hint)}</span>
                    </span>
                </span>
                <input type="file" accept="image/*" multiple aria-label=t!("Chọn ảnh từ máy") on:input=pick style="position: absolute; inset: 0; width: 100%; height: 100%; opacity: 0; cursor: pointer" />
            </label>
        </div>
    }
}
