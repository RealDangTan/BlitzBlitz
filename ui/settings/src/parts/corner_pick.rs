//! Từ CornerPick.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn CornerPick(
    #[prop(into)] corner: Signal<Corner>,
    /// Góc của mọi màn hình đều mở được, không chỉ màn chính.
    #[prop(into)] all: Signal<bool>,
    #[prop(into)] on: Signal<bool>,
    #[prop(into, optional)] on_pick: On<Corner>,
) -> impl IntoView {
    let seen = calc(move || if on.get() { 1.0 } else { 0.5 });
    let both = calc(move || on.get() && all.get());
    view! {
        <div>
            <div role="group" aria-label=t!("Góc để mở thanh widget") style=css!("display: flex; align-items: flex-end; gap: 12px; opacity: {}; transition: opacity .16s ease", seen)>
                <Monitor wide=222 high=122 bar=56 open=on corner=corner on_pick=on_pick />
                <Monitor wide=168 high=96 bar=41 open=both corner=corner on_pick=on_pick />
            </div>
        </div>
    }
}

/// Góc, tên đọc lên, chỗ đứng và độ bo.
const CORNERS: [(Corner, &str, &str, &str); 4] = [
    (Corner::Tl, vi!("Góc trên bên trái"), "left: 0; top: 0", "6px 0 16px 0"),
    (Corner::Tr, vi!("Góc trên bên phải"), "right: 0; top: 0", "0 6px 0 16px"),
    (Corner::Bl, vi!("Góc dưới bên trái"), "left: 0; bottom: 0", "0 16px 0 6px"),
    (Corner::Br, vi!("Góc dưới bên phải"), "right: 0; bottom: 0", "16px 0 6px 0"),
];

/// Một màn hình: thanh widget trượt ra từ cạnh đang chọn, và bốn góc bấm được.
#[component]
fn Monitor(wide: u16, high: u16, bar: u16, open: Signal<bool>, corner: Signal<Corner>, on_pick: On<Corner>) -> impl IntoView {
    let side = calc(move || if corner.get().is_right() { "right" } else { "left" });
    let slide = calc(move || match (open.get(), corner.get().is_right()) {
        (true, _) => "0%",
        (false, true) => "110%",
        (false, false) => "-110%",
    });
    let spots = CORNERS.map(|(id, say, place, round)| {
        let (here, say) = (calc(move || corner.get() == id), t!(say));
        let bg = calc(move || if here.get() { "#2560f0" } else { "rgba(255, 255, 255, .85)" });
        let rim = calc(move || if here.get() { "#ffffff" } else { "#7fa9c4" });
        view! {
            <button type="button" aria-label=say title=say aria-pressed=at!(here) on:click=move |_| on_pick.call(id) style=format!("position: absolute; {place}; width: 40px; height: 40px; padding: 0; border: 0; background: transparent; cursor: pointer")>
                <span style=move || format!("position: absolute; {place}; width: 22px; height: 22px; background: {}; border: 3px solid {}; box-sizing: border-box; border-radius: {round}", bg.get(), rim.get()) />
            </button>
        }
    });
    view! {
        <div style=format!("flex: none; width: {wide}px")>
            <div style="box-sizing: border-box; background: #23284a; border: 2px solid #23284a; border-bottom: 8px solid #23284a; border-radius: 14px; padding: 6px; border-width: 2px">
                <div style=format!("position: relative; height: {high}px; border-radius: 6px; overflow: hidden; background: #bfe6ff")>
                    <div aria-hidden="true" style="position: absolute; left: 34%; top: 20%; width: 46%; height: 50%; border-radius: 6px; background: #eaf7ff; border: 2px solid #84d6ff; border-top-width: 9px; box-sizing: border-box" />
                    <div aria-hidden="true" style=move || format!("position: absolute; top: 0; bottom: 0; {}: 0; width: {bar}px; box-sizing: border-box; padding: 26px 6px 6px; background: #ffffff; display: flex; flex-direction: column; gap: 5px; transform: translateX({}); transition: transform .28s ease", side.get(), slide.get())>
                        <span data-hue="yellow" style="display: block; height: 18px; border-radius: 5px; background: var(--face); border-bottom: 3px solid var(--edge); box-sizing: border-box" />
                        <span data-hue="pink" style="display: block; height: 24px; border-radius: 5px; background: var(--face); border-bottom: 3px solid var(--edge); box-sizing: border-box" />
                        <span data-hue="sky" style="display: block; height: 14px; border-radius: 5px; background: var(--face); border-bottom: 3px solid var(--edge); box-sizing: border-box" />
                    </div>
                    {spots.into_view()}
                </div>
            </div>
            <div aria-hidden="true" style="width: 34%; height: 12px; margin: 0 auto; background: #4b5178" />
            <div aria-hidden="true" style="width: 54%; height: 7px; margin: 0 auto; border-radius: 6px 6px 0 0; background: #23284a" />
        </div>
    }
}
