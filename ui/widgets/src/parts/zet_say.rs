//! Từ ZetSay.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn ZetSay(
    #[prop(into, default = "Xong rồi, giỏi ghê!".into())] text: Signal<String>,
    #[prop(into, default = 34.0.into())] tail: Signal<f64>,
    /// Mũi nhọn tính từ mép trái, cho lúc Zét đứng sát bên trái màn.
    #[prop(into, optional)]
    flip: Signal<bool>,
    /// Câu nằm dưới Zét, nên mũi nhọn ở mép trên.
    #[prop(into, optional)]
    under: Signal<bool>,
) -> impl IntoView {
    let point = calc(move || {
        let side = if flip.get() { "left" } else { "right" };
        let edge = if under.get() {
            "top: -12px; border-left: 3px solid #ffd21f; border-top: 3px solid #ffd21f"
        } else {
            "bottom: -12px; border-right: 3px solid #ffd21f; border-bottom: 3px solid #ffd21f"
        };
        format!("{side}: {}px; {edge}", tail.get())
    });
    view! {
        <div>
            <div role="status" style="position: relative; width: max-content; max-width: 300px; box-sizing: border-box; padding: 11px 16px 12px; background: var(--paper); border: 3px solid #ffd21f; border-radius: 18px; font: 800 16px/1.3 Nunito, sans-serif; color: var(--ink)">
                <span>{txt!(text)}</span>
                <span aria-hidden="true" style=css!("position: absolute; {}; width: 17px; height: 17px; box-sizing: border-box; background: var(--paper); rotate: 45deg", point) />
            </div>
        </div>
    }
}
