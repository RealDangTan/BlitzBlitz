//! Từ SelectFrame.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn SelectFrame(
    #[prop(into, default = true.into())] grips: Signal<bool>,
    /// Những cạnh kéo được: `n`, `e`, `s`, `w`. Chỉ có cạnh trái và phải thì hiện tay kéo, vì đó là cách duy nhất để đổi bề ngang.
    #[prop(into, default = "nesw".into())] sides: Signal<&'static str>,
    /// Kéo cạnh là cắt ảnh: cạnh nào cũng hiện tay kéo.
    #[prop(into, optional)] cuts: Signal<bool>,
    #[prop(into, default = "rb".into())] ports: Signal<String>,
    #[prop(into, default = "180px".into())] w: Signal<String>,
    #[prop(into, default = "110px".into())] h: Signal<String>,
    #[prop(into, optional)] many: Signal<bool>,
    #[prop(into, default = 14.0.into())] radius: Signal<f64>,
    #[prop(into, optional)] on_grip: On<ev::PointerEvent>,
    #[prop(into, optional)] phone: Signal<bool>,
    #[prop(into, optional)] few: Signal<bool>,
    /// Có chấm để xoay, ở phía trên khung.
    #[prop(into, optional)] turns: Signal<bool>,
) -> impl IntoView {
    let all = calc(move || !few.get());
    let size = move |yes: f64, no: f64| calc(move || if phone.get() { yes } else { no });
    let (hit, out, port, half, far) = (size(44.0, 30.0), size(-24.0, -17.0), size(44.0, 34.0), size(22.0, 17.0), size(-47.0, -42.0));
    let kind = calc(move || if many.get() { "dashed" } else { "solid" });
    let has = move |side: char| calc(move || ports.with(|p| p.contains(side)));
    let (left, right, below) = (has('l'), has('r'), has('b'));
    let thick = size(28.0, 16.0);
    let pill = calc(move || cuts.get() || !sides.get().contains('n'));
    let side = move |(key, place, way): (&'static str, &'static str, &'static str)| {
        let on = calc(move || sides.get().contains(key));
        let (long, size) = if way == "ew" { ("width", "width: 10px; height: 20px") } else { ("height", "width: 20px; height: 10px") };
        view! {
            <Show when=yes!(on)>
                <span data-grip=key aria-hidden="true" style=move || format!("position: absolute; {place}: -{}px; {long}: {}px; display: flex; align-items: center; justify-content: center; cursor: {way}-resize; pointer-events: auto; touch-action: none", thick.get() / 2.0 + 1.5, thick.get())>
                    <Show when=yes!(pill)>
                        <span style=format!("{size}; box-sizing: border-box; background: var(--paper); border: 3px solid var(--blue); border-radius: 6px") />
                    </Show>
                </span>
            </Show>
        }
    };
    view! {
        <div>
            <div data-selbox on:pointerdown=fire!(on_grip) style=css!("position: relative; width: {}; height: {}; box-sizing: border-box; border: 3px {} var(--blue); border-radius: {}px; pointer-events: none", w, h, kind, radius)>
                {[("n", "left: 8px; right: 8px; top", "ns"), ("s", "left: 8px; right: 8px; bottom", "ns"), ("w", "top: 0; bottom: 0; left", "ew"), ("e", "top: 0; bottom: 0; right", "ew")].map(side).collect_view()}
                <Show when=yes!(grips)>
                    <Show when=yes!(all)>
                        <span data-grip="nw" aria-hidden="true" style=css!("position: absolute; left: {}px; top: {}px; width: {}px; height: {}px; display: flex; align-items: center; justify-content: center; cursor: nwse-resize; pointer-events: auto; touch-action: none", out, out, hit, hit)>
                            <span style="width: 14px; height: 14px; box-sizing: border-box; background: var(--paper); border: 3px solid var(--blue); border-radius: 5px" />
                        </span>
                        <span data-grip="ne" aria-hidden="true" style=css!("position: absolute; right: {}px; top: {}px; width: {}px; height: {}px; display: flex; align-items: center; justify-content: center; cursor: nesw-resize; pointer-events: auto; touch-action: none", out, out, hit, hit)>
                            <span style="width: 14px; height: 14px; box-sizing: border-box; background: var(--paper); border: 3px solid var(--blue); border-radius: 5px" />
                        </span>
                        <span data-grip="sw" aria-hidden="true" style=css!("position: absolute; left: {}px; bottom: {}px; width: {}px; height: {}px; display: flex; align-items: center; justify-content: center; cursor: nesw-resize; pointer-events: auto; touch-action: none", out, out, hit, hit)>
                            <span style="width: 14px; height: 14px; box-sizing: border-box; background: var(--paper); border: 3px solid var(--blue); border-radius: 5px" />
                        </span>
                    </Show>
                    <span data-grip="se" aria-hidden="true" style=css!("position: absolute; right: {}px; bottom: {}px; width: {}px; height: {}px; display: flex; align-items: center; justify-content: center; cursor: nwse-resize; pointer-events: auto; touch-action: none", out, out, hit, hit)>
                        <span style="width: 14px; height: 14px; box-sizing: border-box; background: var(--paper); border: 3px solid var(--blue); border-radius: 5px" />
                    </span>
                </Show>
                <Show when=yes!(turns)>
                    <span data-grip="turn" aria-hidden="true" title=t!("Kéo để xoay. Giữ Shift thì xoay từng nấc") style=css!("position: absolute; left: calc(50% - {}px); top: {}px; width: {}px; height: {}px; display: flex; align-items: center; justify-content: center; cursor: grab; pointer-events: auto; touch-action: none", half, far, port, port)>
                        <span style="width: 24px; height: 24px; box-sizing: border-box; background: var(--paper); border: 3px solid var(--blue); border-radius: 50%; display: flex; align-items: center; justify-content: center">
                            <Icon icon="refresh-cw" size=12.0 fill="none" stroke="var(--blue)" w=3.4 />
                        </span>
                    </span>
                </Show>
                <Show when=yes!(left)>
                    <button type="button" data-port="l" aria-label=t!("Nối sang trái") title=t!("Nối sang trái: bấm để thêm, kéo để nối") style=css!("position: absolute; left: {}px; top: calc(50% - {}px); width: {}px; height: {}px; padding: 0; border: 0; background: transparent; display: flex; align-items: center; justify-content: center; cursor: crosshair; pointer-events: auto; touch-action: none", far, half, port, port)>
                        <span style="width: 24px; height: 24px; box-sizing: border-box; background: #2560f0; border: 2px solid #ffffff; border-radius: 50%; display: flex; align-items: center; justify-content: center">
                            <Icon icon="plus" size=14.0 fill="none" stroke="#ffffff" w=3.6 />
                        </span>
                    </button>
                </Show>
                <Show when=yes!(right)>
                    <button type="button" data-port="r" aria-label=t!("Nối sang phải") title=t!("Nối sang phải: bấm để thêm, kéo để nối") style=css!("position: absolute; right: {}px; top: calc(50% - {}px); width: {}px; height: {}px; padding: 0; border: 0; background: transparent; display: flex; align-items: center; justify-content: center; cursor: crosshair; pointer-events: auto; touch-action: none", far, half, port, port)>
                        <span style="width: 24px; height: 24px; box-sizing: border-box; background: #2560f0; border: 2px solid #ffffff; border-radius: 50%; display: flex; align-items: center; justify-content: center">
                            <Icon icon="plus" size=14.0 fill="none" stroke="#ffffff" w=3.6 />
                        </span>
                    </button>
                </Show>
                <Show when=yes!(below)>
                    <button type="button" data-port="b" aria-label=t!("Nối xuống dưới") title=t!("Nối xuống dưới: bấm để thêm, kéo để nối") style=css!("position: absolute; left: calc(50% - {}px); bottom: {}px; width: {}px; height: {}px; padding: 0; border: 0; background: transparent; display: flex; align-items: center; justify-content: center; cursor: crosshair; pointer-events: auto; touch-action: none", half, far, port, port)>
                        <span style="width: 24px; height: 24px; box-sizing: border-box; background: #2560f0; border: 2px solid #ffffff; border-radius: 50%; display: flex; align-items: center; justify-content: center">
                            <Icon icon="plus" size=14.0 fill="none" stroke="#ffffff" w=3.6 />
                        </span>
                    </button>
                </Show>
            </div>
        </div>
    }
}
