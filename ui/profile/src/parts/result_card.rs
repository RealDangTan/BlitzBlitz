//! Từ ResultCard.dc.html của bản vẽ. Một kết quả trong danh sách. Bấm vào thì mở cả câu chuyện.
use crate::prelude::*;

#[component]
pub fn ResultCard(
    #[prop(into)] text: Signal<String>,
    /// Project và lúc làm xong: "App đặt bàn cà phê, 12/2026".
    #[prop(into)]
    from: Signal<String>,
    #[prop(into, default = true.into())] big: Signal<bool>,
    /// Đã đưa vào CV.
    #[prop(into, optional)]
    cv: Signal<bool>,
    /// Đang hiện trên Main.
    #[prop(into, optional)]
    pin: Signal<bool>,
    /// Đang mở ở bên cạnh.
    #[prop(into, optional)]
    on: Signal<bool>,
    #[prop(into, optional)] look: Signal<Look>,
    /// Chỗ đứng hẹp, nên ảnh của thẻ to nằm trên chữ.
    #[prop(into, optional)]
    phone: Signal<bool>,
    #[prop(into, optional)] on_press: On,
) -> impl IntoView {
    let said = calc(move || if text.with(|t| t.trim().is_empty()) { t!("Chưa viết câu nào").to_owned() } else { text.get() });
    let say = calc(move || t!("Xem kết quả: {}", said.get()));
    let bg = calc(move || if on.get() { "var(--pick)" } else { "transparent" });
    let v = calc(move || match (big.get(), phone.get()) {
        (true, true) => ("column", "stretch", 16, "height: 180px", "22px/1.22 'Baloo 2', Nunito, sans-serif"),
        (true, false) => ("row", "center", 16, "width: 38%; height: 172px", "24px/1.22 'Baloo 2', Nunito, sans-serif"),
        (false, _) => ("row", "center", 13, "width: 66px; height: 66px", "16px/1.32 Nunito, sans-serif"),
    });
    let shape = move || {
        let (way, align, gap, ..) = v.get();
        format!("width: 100%; box-sizing: border-box; padding: 8px; border: 0; border-radius: 18px; background: {}; display: flex; flex-direction: {way}; align-items: {align}; gap: {gap}px; color: var(--ink); text-align: left; cursor: pointer", bg.get())
    };
    view! {
        <div>
            <button type="button" aria-label=at!(say) aria-pressed=move || on.get().then_some("true") on:click=fire!(on_press) style=shape>
                <span style=move || format!("flex: none; display: block; {}; border-radius: 14px; overflow: hidden", v.get().3)>
                    <FileThumb f={look} {..} style="display: block; height: 100%" />
                </span>
                <span style="flex: 1; min-width: 0; display: flex; flex-direction: column; gap: 5px">
                    <span style=move || format!("font: 800 {}; text-wrap: pretty; overflow-wrap: anywhere", v.get().4)>
                        {txt!(said)}
                    </span>
                    <span style="display: flex; flex-wrap: wrap; align-items: center; gap: 5px 9px; font: 700 14px/1.35 Nunito, sans-serif; color: var(--ink-2)">
                        <span>{txt!(from)}</span>
                        <Show when=yes!(pin)>
                            <span data-hue="yellow" style="padding: 2px 8px 3px; border-radius: 8px; background: var(--halo); color: var(--tink); font-weight: 800">
                                {t!("Trên Main")}
                            </span>
                        </Show>
                        <Show when=yes!(cv)>
                            <span data-hue="mint" style="padding: 2px 8px 3px; border-radius: 8px; background: var(--halo); color: var(--tink); font-weight: 800">
                                {t!("Trong CV")}
                            </span>
                        </Show>
                    </span>
                </span>
            </button>
        </div>
    }
}
