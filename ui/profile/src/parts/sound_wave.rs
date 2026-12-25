//! Từ SoundWave.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn SoundWave(
    #[prop(into, default = 40.0.into())] part: Signal<f64>,
    #[prop(into, default = 50.0.into())] height: Signal<f64>,
    #[prop(into, default = "xMidYMid meet".into())] fit: Signal<String>,
) -> impl IntoView {
    let bars = calc(move || {
        BARS.iter()
            .enumerate()
            .map(|(i, h)| Bar { x: i as f64 * 8.0, y: 30.0 - h / 2.0, h: *h, c: if (i as f64) * 5.0 < part.get() { "#2fb873" } else { "var(--leaf-2)" } })
            .collect::<Vec<_>>()
    });
    view! {
        <div>
            <svg aria-hidden="true" viewBox="0 0 160 60" preserveAspectRatio=at!(fit) style=css!("display: block; width: 100%; height: {}px", height)>
                <Each list=bars key=|i, _| i let:b>
                    <rect x=at!(b.x) y=at!(b.y) width="5" height=at!(b.h) rx="2.5" fill=at!(b.c) />
                </Each>
            </svg>
        </div>
    }
}

/// Chiều cao từng vạch. Sóng này để nhìn cho vui, không đo từ file.
const BARS: [f64; 20] = [14., 26., 40., 22., 50., 34., 58., 44., 28., 52., 38., 20., 46., 30., 56., 24., 36., 16., 28., 12.];

#[derive(Clone)]
struct Bar {
    x: f64,
    y: f64,
    h: f64,
    c: &'static str,
}
