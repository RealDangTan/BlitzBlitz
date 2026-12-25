//! Từ Zet.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn Zet(
    #[prop(into, default = 102.0.into())] size: Signal<f64>,
    #[prop(into, default = true.into())] hands: Signal<bool>,
    #[prop(into, default = "idle".into())] mood: Signal<&'static str>, // ["idle","happy","jump-a","jump-b","wave","think","dance"]
) -> impl IntoView {
    let happy = calc(move || mood.get() == "happy");
    let calm = calc(move || !happy.get());
    let low = calc(move || hands.get() && calm.get());
    let high = calc(move || hands.get() && happy.get());
    view! {
        <div>
            <svg role="img" data-mood=at!(mood) aria-label=t!("Zét") width=at!(size) height=at!(size) viewBox="-4 0 112 102" style="display: block; flex: none; overflow: visible">
                <path d={"M29.5 19.1Q34 8 46 8L62 8Q74 8 69.900 19.300L69.100 21.700Q65 33 76 34.400L78 34.600Q89 36 82.100 45.800L56.900 81.200Q50 91 44 90.500L43 90.500Q37 90 40.700 79L41.300 77Q45 66 33.100 64.600L23.900 63.400Q12 62 16.500 50.900Z"} fill="#e0a800" transform="translate(0 6)" />
                <path d={"M29.5 19.1Q34 8 46 8L62 8Q74 8 69.900 19.300L69.100 21.700Q65 33 76 34.400L78 34.600Q89 36 82.100 45.800L56.900 81.200Q50 91 44 90.500L43 90.500Q37 90 40.700 79L41.300 77Q45 66 33.100 64.600L23.900 63.400Q12 62 16.500 50.900Z"} fill="#ffd21f" />
                <path d={"M38 15h22"} stroke="#fff3b8" stroke-width="5" stroke-linecap="round" fill="none" />
                <Show when=yes!(calm)>
                    <ellipse cx={"42.5"} cy="46" rx="4.6" ry="7.8" fill="#23284a" />
                    <ellipse cx={"59.5"} cy="46" rx="4.6" ry="7.8" fill="#23284a" />
                    <circle cx={"44"} cy="43" r="1.7" fill="#fff" />
                    <circle cx={"61"} cy="43" r="1.7" fill="#fff" />
                </Show>
                <Show when=yes!(happy)>
                    <path d={"M37 48.500q5.500-9 11 0M54 48.500q5.500-9 11 0"} stroke="#23284a" stroke-width="4" stroke-linecap="round" fill="none" />
                </Show>
                <Show when=yes!(low)>
                    <g fill={"#ffae00"}>
                        <ellipse cx={"7"} cy="50" rx="7.5" ry="7.5" />
                        <ellipse data-hand={"r"} cx="96" cy="25" rx="7.5" ry="7.5" />
                    </g>
                </Show>
                <Show when=yes!(high)>
                    <g fill={"#ffae00"}>
                        <ellipse cx={"6"} cy="24" rx="7.5" ry="7.5" />
                        <ellipse cx={"97"} cy="12" rx="7.5" ry="7.5" />
                    </g>
                </Show>
            </svg>
        </div>
    }
}
