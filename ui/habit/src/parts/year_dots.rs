//! Từ YearDots.dc.html của bản vẽ.
use crate::prelude::*;

#[derive(Clone, PartialEq)]
struct Dot {
    n: usize,
    on: bool,
    d: f64,
    lip: f64,
    face: &'static str,
    bg: &'static str,
    ink: &'static str,
    say: String,
    press: On,
}

#[component]
pub fn YearDots(
    /// Số ngày làm đủ của mười hai tháng.
    #[prop(into)] counts: Signal<Vec<u32>>,
    /// Tháng đang xem, 1 tới 12.
    #[prop(into)] month: Signal<u32>,
    #[prop(into, default = "coral".into())] hue: Signal<&'static str>, // ["yellow","sky","coral","grape","mint","pink"]
    #[prop(into, optional)] on_month: On<u32>,
    #[prop(into, optional)] phone: Signal<bool>,
) -> impl IntoView {
    let wide = calc(move || if phone.get() { "100%" } else { "30px" });
    let rows = calc(move || {
        if phone.get() { "display: grid; grid-template-columns: repeat(6, 1fr); gap: 4px" } else { "display: flex; justify-content: space-between" }
    });
    let months = calc(move || {
        let dot = |(n, c): (usize, u32)| {
            let on = n as u32 == month.get();
            // Thêm mỗi ngày thì to thêm một nấc bằng nhau; tháng đủ mọi ngày là to nhất.
            let d = if c > 0 { (8.0 + 18.0 * f64::from(c.min(31)) / 31.0).round() } else { 6.0 };
            Dot {
                n,
                on,
                d,
                lip: if c > 0 { (d * 0.13).round().max(2.0) } else { 0.0 },
                face: match (c, on) {
                    (0, _) => "var(--line)",
                    (_, true) => "var(--face)",
                    _ => "var(--light)",
                },
                bg: if on { "var(--tint)" } else { "transparent" },
                ink: if on { "var(--tink)" } else { "var(--ink-2)" },
                say: t!("{}, {c} ngày", blitz_core::fmt::month_name(n as u32), c),
                press: On::from(move |_| on_month.call(n as u32)),
            }
        };
        (1..).zip(counts.get()).map(dot).collect::<Vec<_>>()
    });
    view! {
        <div>
            <div data-hue=at!(hue) role="group" aria-label=t!("Cả năm") style=at!(rows)>
                <Each list=months key=|i, _| i let:m>
                    <button type="button" aria-label=at!(m.say) title=at!(m.say) aria-pressed=at!(m.on) on:click=fire!(m.press) style=css!("width: {}; height: 56px; padding: 0 0 4px; border: 0; border-radius: 10px; background: {}; display: flex; flex-direction: column; align-items: center; justify-content: space-between; color: {}; font: 800 13px/1 Nunito, sans-serif; cursor: pointer", wide, m.bg, m.ink)>
                        <span style="flex: 1; display: flex; align-items: center; justify-content: center">
                            <span style=css!("width: {}px; height: {}px; border-radius: 50%; background: {}; box-shadow: inset 0 -{}px 0 var(--edge)", m.d, m.d, m.face, m.lip) />
                        </span>
                        <span>{txt!(m.n)}</span>
                    </button>
                </Each>
            </div>
        </div>
    }
}
