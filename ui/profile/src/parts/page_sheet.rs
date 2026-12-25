//! Từ PageSheet.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn PageSheet(
    #[prop(into, default = t!("Tên của bạn").into())] title: Signal<String>,
    #[prop(into, optional)] phone: Signal<bool>,
) -> impl IntoView {
    let u = calc(move || if phone.get() { "100cqw / 468" } else { "1px" });
    view! {
        <div>
            <div style="width: 100%; aspect-ratio: 210 / 297; box-sizing: border-box; padding: 9% 9% 0; background: #ffffff; display: flex; flex-direction: column; gap: 2.2%">
                <div style=css!("font-size: calc(30 * {}); font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.15", u)>
                    <span>{txt!(title)}</span>
                </div>
                <div style=css!("width: 34%; height: calc(11 * {}); border-radius: calc(6 * {}); background: #ff8a65", u, u) />
                <div style=css!("margin-top: 3.4%; width: 26%; height: calc(13 * {}); border-radius: calc(7 * {}); background: #23284a", u, u) />
                <div style=css!("width: 100%; height: calc(9 * {}); border-radius: calc(5 * {}); background: #d9dcec", u, u) />
                <div style=css!("width: 94%; height: calc(9 * {}); border-radius: calc(5 * {}); background: #d9dcec", u, u) />
                <div style=css!("width: 72%; height: calc(9 * {}); border-radius: calc(5 * {}); background: #d9dcec", u, u) />
                <div style=css!("margin-top: 3.4%; width: 20%; height: calc(13 * {}); border-radius: calc(7 * {}); background: #23284a", u, u) />
                <div style=css!("width: 98%; height: calc(9 * {}); border-radius: calc(5 * {}); background: #d9dcec", u, u) />
                <div style=css!("width: 100%; height: calc(9 * {}); border-radius: calc(5 * {}); background: #d9dcec", u, u) />
                <div style=css!("width: 88%; height: calc(9 * {}); border-radius: calc(5 * {}); background: #d9dcec", u, u) />
                <div style=css!("width: 54%; height: calc(9 * {}); border-radius: calc(5 * {}); background: #d9dcec", u, u) />
                <div style=css!("margin-top: 3.4%; width: 23%; height: calc(13 * {}); border-radius: calc(7 * {}); background: #23284a", u, u) />
                <div style=css!("width: 100%; height: calc(9 * {}); border-radius: calc(5 * {}); background: #d9dcec", u, u) />
                <div style=css!("width: 81%; height: calc(9 * {}); border-radius: calc(5 * {}); background: #d9dcec", u, u) />
            </div>
        </div>
    }
}
