//! Từ ShopGot.dc.html của bản vẽ. Hiện ra ngay sau khi mua: món vừa mua to giữa màn, giấy màu rơi quanh nó.
use crate::prelude::*;
use ::parts::ShopArt;

/// Giấy màu. Mảnh ở giữa thì né sát mép trên hoặc mép dưới để không che món đồ và chữ.
fn bits(n: usize) -> impl IntoView {
    const COLORS: [&str; 7] = ["#2560f0", "#ff8a65", "#5fdd9d", "#ff8fc0", "#ffffff", "#c794ff", "#84d6ff"];
    let bit = |i: usize| {
        let x = (i * 37) % 100;
        let y = match (x > 30 && x < 70, i % 2 == 1) {
            (false, _) => (i * 53) % 95,
            (true, true) => 3 + (i * 7) % 9,
            (true, false) => 88 + (i * 5) % 9,
        };
        let w = [11.0, 8.0, 14.0, 10.0][i % 4];
        let round = i.is_multiple_of(3);
        let (h, corner) = if round { (w, 99) } else { (w * 1.7, 3) };
        let (time, wait) = (0.7 + (i % 5) as f64 * 0.16, (i % 7) as f64 * 0.05);
        view! {
            <span aria-hidden="true" style=format!("position: absolute; left: {x}%; top: {y}%; width: {w}px; height: {h}px; rotate: {}deg", (i * 47) % 180)>
                <span style=format!("display: block; width: 100%; height: 100%; border-radius: {corner}px; background: {}; animation: got-drop {time}s cubic-bezier(.2, .7, .3, 1) {wait}s backwards", COLORS[i % 7]) />
            </span>
        }
    };
    (0..n).map(bit).collect_view()
}

#[component]
pub fn ShopGot(
    /// Mã món vừa mua.
    #[prop(into)]
    art: String,
    #[prop(into)] title: String,
    #[prop(into)] text: String,
    /// Chữ của nút dùng món đó ngay. Trống là không có nút này.
    #[prop(into, optional)]
    use_text: String,
    #[prop(optional)] phone: bool,
    #[prop(into, optional)] on_use: On,
    #[prop(into, optional)] on_done: On,
) -> impl IntoView {
    let (size, gap, name, small, n) = if phone { (178.0, 34, 42, 20, 26) } else { (236.0, 42, 60, 23, 44) };
    let say = t!("Đã mua {title}", title);
    let first = NodeRef::<html::Section>::new();
    Effect::new(move |_| {
        if let Some(el) = first.get() {
            request_animation_frame(move || crate::dom::focus(&el));
        }
    });
    let with_use = !use_text.is_empty();
    view! {
        <div>
            <section node_ref=first tabindex="-1" role="dialog" aria-modal="true" aria-label=say style="position: relative; width: 100%; height: 100%; outline: 0; overflow: hidden; color-scheme: light; background: radial-gradient(circle at 50% 40%, #fff1bd 0, #ffd21f 46%, #ffb400 100%); display: flex; flex-direction: column; align-items: center; justify-content: center; color: #23284a; font-family: Nunito, sans-serif; text-align: center">
                <span aria-hidden="true" style="position: absolute; left: 50%; top: 40%; width: 1900px; height: 1900px; margin: -950px 0 0 -950px; background: repeating-conic-gradient(rgba(255, 255, 255, .5) 0 9deg, transparent 9deg 22.5deg); -webkit-mask-image: radial-gradient(closest-side, #000 14%, transparent 80%); mask-image: radial-gradient(closest-side, #000 14%, transparent 80%); animation: got-rays 40s linear infinite" />
                {bits(n)}
                <div style=format!("position: relative; width: {size}px; height: {size}px")>
                    <span aria-hidden="true" style="position: absolute; inset: 0; border: 12px solid #ffffff; border-radius: 50%; opacity: 0; animation: got-ring .8s ease-out .18s" />
                    <span aria-hidden="true" style="position: absolute; inset: -22%; border-radius: 50%; background: radial-gradient(closest-side, #ffffff 0, rgba(255, 255, 255, .8) 48%, transparent 100%)" />
                    <div style="position: relative; animation: got-in .7s cubic-bezier(.2, .8, .3, 1)">
                        <ShopArt art=art size=size />
                    </div>
                </div>
                <div style=format!("position: relative; margin-top: {gap}px; animation: got-up .4s ease .3s backwards")>
                    <div style=format!("font: 800 {small}px/1.2 Nunito, sans-serif; color: #7a4300")>{t!("Của bạn đây!")}</div>
                    <h2 style=format!("margin: 2px 0 0; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; font-size: {name}px; line-height: 1.05")>
                        {title}
                    </h2>
                    <p style="margin: 10px auto 0; max-width: 420px; padding: 0 20px; font-size: 18px; line-height: 1.4; font-weight: 700; color: #4a3500; text-wrap: pretty">
                        {text}
                    </p>
                    <div style="margin-top: 22px; display: flex; flex-wrap: wrap; justify-content: center; gap: 12px">
                        {with_use.then(|| view! {
                            <button type="button" on:click=fire!(on_use) style="height: 58px; padding: 0 26px 2px; box-sizing: border-box; border: 3px solid #1a3fa8; border-bottom: 9px solid #1a3fa8; border-radius: 20px; background: #2560f0; color: #ffffff; font: 800 20px/1 'Baloo 2', Nunito, sans-serif; cursor: pointer">
                                {use_text}
                            </button>
                        })}
                        <button type="button" on:click=fire!(on_done) style="height: 58px; padding: 0 20px; box-sizing: border-box; border: 3px solid #e0a800; border-bottom-width: 9px; border-radius: 20px; background: #ffffff; color: #4a3500; font: 800 18px/1 Nunito, sans-serif; cursor: pointer">
                            {t!("Xem tiếp")}
                        </button>
                    </div>
                </div>
            </section>
        </div>
    }
}
