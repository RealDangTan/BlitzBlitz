//! Từ OptButton.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn OptButton(
    #[prop(into, default = "pen".into())] art: Signal<&'static str>, // ["pen","marker","eraser","thin","mid","thick","round","rect","oval","diamond","frame","curve","straight","elbow","small","medium","large","hand"]
    #[prop(into, default = "Bút".into())] label: Signal<String>,
    #[prop(into, default = true.into())] on: Signal<bool>,
    #[prop(into, optional)] on_press: On,
) -> impl IntoView {
    let skin = calc(move || {
        if on.get() {
            "box-sizing: border-box; background: var(--sky); border: 2px solid #4cc3ff; border-bottom: 4px solid #4cc3ff; border-radius: 13px"
        } else {
            "background: transparent; border: 0; border-radius: 13px"
        }
    });
    let ink = calc(move || if on.get() { "var(--blue-2)" } else { "var(--ink-2)" });
    let is = move |name: &'static str| move || art.get() == name;
    view! {
        <div>
            <button type="button" on:click=fire!(on_press) aria-label=at!(label) title=at!(label) aria-pressed=at!(on) style=css!("flex: none; width: 44px; height: 44px; padding: 0; {}; display: flex; align-items: center; justify-content: center; color: {}; cursor: pointer", skin, ink)>
                <svg aria-hidden="true" width="26" height="26" viewBox="0 0 26 26" style="display: block; overflow: visible">
                    <Show when=is("pen")>
                        <g>
                            <path d={"M4 19C8 5 13 25 22 7"} style="fill: none; stroke: currentColor; stroke-linecap: round; stroke-linejoin: round; stroke-width: 3" />
                        </g>
                    </Show>
                    <Show when=is("marker")>
                        <g>
                            <path d={"M5 18C9 8 14 20 21 9"} style="fill: none; stroke: currentColor; stroke-linecap: round; stroke-linejoin: round; stroke-width: 9; opacity: .42" />
                        </g>
                    </Show>
                    <Show when=is("eraser")>
                        <g>
                            <g transform={"rotate(-38 13 13)"}>
                                <rect x={"3"} y="8" width="20" height="11" rx="3.500" style="fill: #ff8fc0; stroke: #8a2355; stroke-width: 2" />
                                <path d={"M11 8v11"} style="stroke: #8a2355; stroke-width: 2" />
                            </g>
                        </g>
                    </Show>
                    <Show when=is("thin")>
                        <g>
                            <path d={"M4 13h18"} style="fill: none; stroke: currentColor; stroke-linecap: round; stroke-linejoin: round; stroke-width: 2.500" />
                        </g>
                    </Show>
                    <Show when=is("mid")>
                        <g>
                            <path d={"M5 13h16"} style="fill: none; stroke: currentColor; stroke-linecap: round; stroke-linejoin: round; stroke-width: 5" />
                        </g>
                    </Show>
                    <Show when=is("thick")>
                        <g>
                            <path d={"M7 13h12"} style="fill: none; stroke: currentColor; stroke-linecap: round; stroke-linejoin: round; stroke-width: 10" />
                        </g>
                    </Show>
                    <Show when=is("round")>
                        <g>
                            <rect x={"3"} y="6" width="20" height="14" rx="5" style="fill: none; stroke: currentColor; stroke-linecap: round; stroke-linejoin: round; stroke-width: 2.600" />
                        </g>
                    </Show>
                    <Show when=is("rect")>
                        <g>
                            <rect x={"3"} y="6" width="20" height="14" rx=".5" style="fill: none; stroke: currentColor; stroke-linecap: round; stroke-linejoin: round; stroke-width: 2.600" />
                        </g>
                    </Show>
                    <Show when=is("oval")>
                        <g>
                            <ellipse cx={"13"} cy="13" rx="10.500" ry="7.500" style="fill: none; stroke: currentColor; stroke-linecap: round; stroke-linejoin: round; stroke-width: 2.600" />
                        </g>
                    </Show>
                    <Show when=is("diamond")>
                        <g>
                            <path d={"M13 3.500L23 13 13 22.500 3 13z"} style="fill: none; stroke: currentColor; stroke-linecap: round; stroke-linejoin: round; stroke-width: 2.600" />
                        </g>
                    </Show>
                    <Show when=is("frame")>
                        <g>
                            <rect x={"3"} y="7" width="20" height="16" rx="4" style="fill: #dcfaea; stroke: #1f8a56; stroke-width: 2.400" />
                            <rect x={"5"} y="3" width="11" height="7" rx="2.500" style="fill: #1f8a56" />
                        </g>
                    </Show>
                    <Show when=is("curve")>
                        <g>
                            <path d={"M4 21C4 11 10 8 18 7"} style="fill: none; stroke: currentColor; stroke-linecap: round; stroke-linejoin: round; stroke-width: 2.800" />
                            <path d={"M16.900 3.300L22.800 6.400l-5 4.500z"} style="fill: currentColor; stroke: currentColor; stroke-width: 1.500; stroke-linejoin: round" />
                        </g>
                    </Show>
                    <Show when=is("straight")>
                        <g>
                            <path d={"M4 22L18.500 7.500"} style="fill: none; stroke: currentColor; stroke-linecap: round; stroke-linejoin: round; stroke-width: 2.800" />
                            <path d={"M14.900 5.700L21.500 4.500l-1.200 6.600z"} style="fill: currentColor; stroke: currentColor; stroke-width: 1.500; stroke-linejoin: round" />
                        </g>
                    </Show>
                    <Show when=is("elbow")>
                        <g>
                            <path d={"M3.500 21H13V6h5"} style="fill: none; stroke: currentColor; stroke-linecap: round; stroke-linejoin: round; stroke-width: 2.800" />
                            <path d={"M17.500 2.200L23 6l-5.500 3.800z"} style="fill: currentColor; stroke: currentColor; stroke-width: 1.500; stroke-linejoin: round" />
                        </g>
                    </Show>
                    <Show when=is("small")>
                        <g>
                            <text x={"13"} y="18" text-anchor="middle" style="fill: currentColor; font: 800 13px Nunito, sans-serif">
                                "A"
                            </text>
                        </g>
                    </Show>
                    <Show when=is("medium")>
                        <g>
                            <text x={"13"} y="20" text-anchor="middle" style="fill: currentColor; font: 800 19px Nunito, sans-serif">
                                "A"
                            </text>
                        </g>
                    </Show>
                    <Show when=is("large")>
                        <g>
                            <text x={"13"} y="22.500" text-anchor="middle" style="fill: currentColor; font: 800 27px Nunito, sans-serif">
                                "A"
                            </text>
                        </g>
                    </Show>
                    <Show when=is("hand")>
                        <g>
                            <text x={"13"} y="21" text-anchor="middle" style="fill: currentColor; font: 400 25px 'Patrick Hand', cursive">
                                "Aa"
                            </text>
                        </g>
                    </Show>
                </svg>
            </button>
        </div>
    }
}
