//! Từ EdgeBar.dc.html của bản vẽ.
use crate::prelude::*;

/// Vạch mảnh chạy hết mép trên màn hình, ngắn dần theo thời gian.
#[component]
pub fn EdgeBar(
    #[prop(into, default = 72.0.into())] value: Signal<f64>,
    #[prop(into, default = "pink".into())] hue: Signal<&'static str>, // ["yellow","sky","coral","grape","mint","pink"]
    #[prop(into, default = "Lượt tập trung còn 18 phút".into())] say: Signal<String>,
) -> impl IntoView {
    view! {
        <div>
            <div role="img" data-hue=at!(hue) aria-label=at!(say) title=at!(say) style="position: absolute; left: 0; top: 0; width: 100%; height: 7px; background: var(--halo)">
                <span style=css!("display: block; width: {}%; height: 7px; border-radius: 0 4px 4px 0; background: var(--edge); transition: width .9s linear", value) />
            </div>
        </div>
    }
}
