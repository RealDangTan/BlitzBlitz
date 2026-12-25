//! Từ CountCard.dc.html của bản vẽ: một đếm ngày trên bảng, bấm chỗ nào cũng mở. Không phải việc nên không có ô tick.
use crate::prelude::*;

#[component]
pub fn CountCard(
    #[prop(into)] title: Signal<String>,
    #[prop(into)] face: Signal<CountFace>,
    #[prop(into, default = "sky".into())] hue: Signal<&'static str>, // ["yellow","sky","coral","grape","mint","pink"]
    #[prop(into, optional)] alarm: Signal<bool>,
    #[prop(into, optional)] where_: Signal<String>,
    /// Một dòng dài của kiểu xem danh sách.
    #[prop(into, optional)]
    wide: Signal<bool>,
    #[prop(into, optional)] phone: Signal<bool>,
    #[prop(into, optional)] selected: Signal<bool>,
    #[prop(into, optional)] lifted: Signal<bool>,
    #[prop(into, optional)] on_open: On,
    #[prop(into, optional)] on_grab: On<ev::PointerEvent>,
) -> impl IntoView {
    // Trong danh sách các dòng sát nhau, nên thẻ có màu cần một khe nhỏ ở hai phía.
    let look = calc(move || {
        let (radius, gap) = if wide.get() { (12, "margin: 3px 0; ") } else { (16, "") };
        let ring = if selected.get() { "; outline: 3px solid var(--blue); outline-offset: 1px" } else { "" };
        format!("{gap}border-radius: {radius}px; cursor: pointer{ring}")
    });
    // Nút tên không tự gọi `on_open`: bấm nó thì sự kiện đi tiếp tới đây, nên mỗi lần bấm chỉ mở một lần.
    view! {
        <div>
            <div role="listitem" data-grab data-lift=at!(lifted) on:pointerdown=fire!(on_grab) on:click=fire!(on_open) style=at!(look)>
                <CountPaper title=title face=face hue=hue alarm=alarm where_=where_ wide=wide phone=phone keyed=true />
            </div>
        </div>
    }
}
