//! Từ ColorPick.dc.html của bản vẽ.
use crate::prelude::*;
use blitz_core::paint::Paint;

#[component]
pub fn ColorPick(
    #[prop(into, default = "mint".into())] hue: Signal<&'static str>, // ["yellow","sky","coral","grape","mint","pink"]
    #[prop(into, optional)] on_pick: On<&'static str>,
    #[prop(into, optional)] phone: Signal<bool>,
    /// Có `on_own` thì cuối hàng có thêm nút màu tự chọn. `own` là màu tự chọn đang dùng.
    #[prop(into, optional)] own: Signal<String>,
    #[prop(into, optional)] on_own: On<String>,
) -> impl IntoView {
    let items = ["yellow", "sky", "coral", "grape", "mint", "pink"];
    // Bảy ô trên điện thoại thì tự sít lại khi máy hẹp.
    let gap = calc(move || match (phone.get(), on_own.is_set()) {
        (true, true) => "justify-content: space-between; gap: 3px; width: 100%; max-width: 258px",
        (true, false) => "gap: 8px",
        _ => "gap: 5px",
    });
    let from = calc(move || Paint::of(Hue::parse(hue.get()).unwrap_or_default()).code());
    view! {
        <div>
            <div role="group" aria-label=t!("Màu") style=css!("display: flex; {}", gap)>
                {items
                    .map(|h| view! { <Swatch hue=h on=calc(move || hue.get() == h) on_press=move |_| on_pick.call(h) phone=phone /> })
                    .into_view()}
                {on_own.is_set().then(|| view! { <FreeColor own=own from=from on_pick=on_own phone=phone /> })}
            </div>
        </div>
    }
}
