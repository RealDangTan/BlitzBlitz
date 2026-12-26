//! Từ ShopStall.dc.html của bản vẽ. Sân khấu của tiệm: món đang chọn đứng trên bục sáng, cạnh nó là việc làm được với món đó.
use crate::prelude::*;
use ::parts::{Coin, CoinTag};
use blitz_core::rewards::Gift;
use blitz_core::rules::{GIFT_COINS, SALE_OFF};
use blitz_core::shop::Ware;

struct Fit {
    high: u32,
    /// Bục đứng ở đâu trên sân khấu.
    px: &'static str,
    py: &'static str,
    bar: u32,
    awning: u32,
    gap: u32,
    side: u32,
    edge: u32,
    purse: u32,
    /// Nút vào đảo, chỉ có trên điện thoại và tablet.
    door: &'static str,
    stand: u32,
    stand_top: i32,
    item: i32,
    item_top: i32,
    sale: u32,
    sale_at: &'static str,
    zet: f64,
    zet_at: &'static str,
    name: u32,
    words: u32,
    act: u32,
    just: &'static str,
    text: &'static str,
    stripes: usize,
    bulbs: usize,
    /// Trái, trên (phần trăm) và cỡ của từng ngôi sao.
    stars: &'static [(u32, u32, u32)],
}

const DESK: Fit = Fit {
    high: 388,
    px: "61%",
    py: "55%",
    bar: 9,
    awning: 38,
    gap: 9,
    side: 14,
    edge: 24,
    purse: 72,
    // Ngay dưới ví: bên trái là tên món.
    door: "right: 24px; top: 126px",
    stand: 300,
    stand_top: 62,
    item: 196,
    item_top: -92,
    sale: 84,
    sale_at: "-112px 0 0 62px",
    zet: 136.0,
    zet_at: "right: 46px; bottom: 20px",
    name: 50,
    words: 19,
    act: 20,
    just: "flex-start",
    text: "left: 36px; top: 96px; width: 40%",
    stripes: 21,
    bulbs: 20,
    stars: &[(47, 26, 24), (55, 70, 16), (76, 24, 18), (81, 62, 26), (43, 58, 13), (60, 18, 12), (88, 34, 15), (51, 84, 12)],
};
const PHONE: Fit = Fit {
    high: 470,
    px: "50%",
    py: "38%",
    bar: 6,
    awning: 24,
    gap: 7,
    side: 8,
    edge: 12,
    purse: 50,
    // Ngang hàng với ví, ở góc bên kia.
    door: "left: 12px; top: 50px",
    stand: 210,
    stand_top: 34,
    item: 128,
    item_top: -78,
    sale: 62,
    sale_at: "-92px 0 0 34px",
    zet: 78.0,
    zet_at: "right: 14px; bottom: 208px",
    name: 30,
    words: 16,
    act: 13,
    just: "center",
    text: "left: 16px; right: 16px; bottom: 16px; text-align: center",
    stripes: 11,
    bulbs: 9,
    stars: &[(14, 20, 20), (82, 26, 15), (90, 44, 22), (8, 44, 13), (30, 14, 11), (70, 52, 12)],
};

/// Mái hiên sọc và hàng đèn bên dưới nó.
fn awning(f: &Fit) -> impl IntoView + use<> {
    let stripe = |i: usize| {
        let color = if i % 2 == 1 { "#ffffff" } else { "#ff8a65" };
        view! { <span style=format!("flex: 1; height: {}px; border-radius: 0 0 999px 999px; background: {color}", f.awning) /> }
    };
    let bulb = |i: usize| {
        let (color, glow) = [("#ffe270", "rgba(255, 210, 31, .7)"), ("#ffffff", "rgba(255, 255, 255, .55)"), ("#ffab8f", "rgba(255, 138, 101, .7)")][i % 3];
        let wait = (i % 2) as f64 * -0.9;
        view! { <span style=format!("width: 9px; height: 9px; border-radius: 50%; background: {color}; box-shadow: 0 0 10px 3px {glow}; animation: shop-bulb 1.8s ease-in-out {wait}s infinite") /> }
    };
    view! {
        <div aria-hidden="true" style="position: absolute; left: 0; right: 0; top: 0; z-index: 2">
            <div style=format!("height: {}px; background: #c24a27", f.bar) />
            <div style="display: flex; filter: drop-shadow(0 5px 0 rgba(10, 16, 60, .35))">
                {(0..f.stripes).map(stripe).collect_view()}
            </div>
            <div style=format!("margin-top: {}px; display: flex; justify-content: space-around; padding: 0 {}px", f.gap, f.side)>
                {(0..f.bulbs).map(bulb).collect_view()}
            </div>
        </div>
    }
}

fn stars(f: &Fit) -> impl IntoView + use<> {
    let star = |(i, (x, y, w)): (usize, &(u32, u32, u32))| {
        let (time, wait) = (2.2 + (i % 4) as f64 * 0.5, i as f64 * -0.45);
        view! {
            <svg aria-hidden="true" viewBox="0 0 24 24" style=format!("width: {w}px; height: {w}px; position: absolute; left: {x}%; top: {y}%; animation: shop-star {time}s ease-in-out {wait}s infinite")>
                <path d={"M12 0l3 9 9 3-9 3-3 9-3-9-9-3 9-3z"} fill={if i.is_multiple_of(3) { "#ffe270" } else { "#ffffff" }} />
            </svg>
        }
    };
    f.stars.iter().enumerate().map(star).collect_view()
}

#[component]
pub fn ShopStall(
    /// Món đang đứng trên bục.
    #[prop(into)]
    now: Signal<Ware>,
    /// Số Xu đang có. `None` là chưa mở đảo lần nào, nên chưa có ví.
    #[prop(into)]
    coins: Signal<Option<i64>>,
    #[prop(into, default = "idle".into())] mood: Signal<&'static str>,
    /// Điện thoại: không có màn hình ngoài để bật widget, nên widget thì chỉ mua và trả.
    #[prop(optional)]
    phone: bool,
    /// Điện thoại và tablet: đảo mở ngay trong app, và đây là lối vào, nên đã mở đảo rồi thì nút vẫn còn.
    #[prop(optional)]
    touch: bool,
    #[prop(into, optional)] on_zet: On,
    #[prop(into, optional)] on_buy: On,
    /// Chữ của nút đưa món đã có tới nơi dùng nó. Trống là không có nút này.
    #[prop(into, optional)]
    use_text: Signal<String>,
    #[prop(into, optional)] on_use: On,
    #[prop(into, optional)] on_keep: On,
    #[prop(into, optional)] on_back: On,
    /// Mở đảo, lần đầu hay những lần sau.
    #[prop(into, optional)]
    on_isle: On,
) -> impl IntoView {
    let f = if phone { PHONE } else { DESK };
    let (px, py) = (f.px, f.py);
    let code = Memo::new(move |_| now.with(|w| w.good.code));
    let title = calc(move || t!(now.with(|w| w.good.name)));
    let hue = calc(move || now.with(|w| w.hue.as_str()));
    let kind = calc(move || now.with(Ware::kind));
    let mine = calc(move || now.with(Ware::is_mine));
    let opened = calc(move || coins.with(Option::is_some));
    let short = calc(move || now.with(|w| w.price) - coins.get().unwrap_or_default());
    let words = calc(move || {
        let (line, have, gift, gifted) = now.with(|w| (t!(w.good.line), w.have, w.gift, w.gifted));
        match (mine.get(), have) {
            (true, _) if now.with(|w| w.nested) => t!("Quả này đã vào ổ trên đảo của bạn.").to_owned(),
            (true, _) if now.with(|w| matches!(w.thing, Some(Gift::Egg(_)))) => t!("Quả này của bạn rồi, đang đợi vào ổ ngoài đảo.").to_owned(),
            (true, _) if now.with(|w| w.widget().is_none()) => t!("Món này của bạn rồi, lấy ra dùng lúc nào cũng được.").to_owned(),
            (true, _) if gifted && phone => t!("Quà Level {} của bạn, bật trên máy tính là dùng.", gift.unwrap_or_default()),
            (true, _) if gifted => t!("Quà Level {} của bạn, bật lên là dùng.", gift.unwrap_or_default()),
            (true, _) if phone => t!("Món này của bạn rồi, bật trên máy tính là dùng.").to_owned(),
            (true, _) => t!("Món này của bạn rồi, bật lên là dùng.").to_owned(),
            (_, 0) => match gift {
                Some(level) => t!("{line} Lên Level {level} thì được tặng.", line, level),
                None => line.to_owned(),
            },
            _ => t!("{line} Bạn đang có {have} món.", line, have),
        }
    });
    let can_buy = calc(move || !mine.get() && opened.get() && short.get() <= 0);
    let buy = calc(move || if now.with(|w| w.have > 0) { t!("Mua thêm") } else { t!("Mua") });
    let price = calc(move || now.with(|w| w.price));
    let was = calc(move || now.with(|w| w.sale.then(|| w.good.price.to_string())));
    let lack = calc(move || match opened.get() {
        _ if mine.get() => String::new(),
        true if short.get() > 0 => t!("Thêm {} xu nữa là có", short.get()),
        _ => String::new(),
    });
    let can_open = calc(move || !opened.get() && !mine.get());
    let can_go = calc(move || touch && opened.get());
    let can_use = calc(move || mine.get() && !use_text.with(String::is_empty));
    let use_icon = calc(move || match now.with(|w| w.thing) {
        Some(Gift::Widget(_)) => "settings",
        Some(Gift::Wear(_) | Gift::Egg(_)) => "tree-palm",
        _ => "sparkles",
    }.to_owned());
    let can_keep = calc(move || now.with(|w| w.sale) && opened.get());
    let kept = calc(move || now.with(|w| w.kept));
    let keep = calc(move || if kept.get() { t!("Đang giữ") } else { t!("Giữ lại") });
    let keep_bg = calc(move || if kept.get() { "#2560f0" } else { "rgba(16, 26, 85, .4)" });
    // Món đã được Level tặng thì tiền mua trước đó tự về ví, nên không còn gì để trả. Trứng đã vào ổ thì cũng vậy.
    let can_back = calc(move || now.with(|w| w.have > 0 && !w.gifted && !w.nested));
    let purse = calc(move || coins.get().unwrap_or_default().to_string());
    let purse_say = calc(move || t!("Bạn có {} xu", purse.get()));
    let (stand, item, act, just) = (f.stand, f.item, f.act, f.just);
    view! {
        <div>
            <section aria-label=t!("Tiệm của Zét") style=format!("position: relative; width: 100%; height: {}px; overflow: hidden; color-scheme: light; background: radial-gradient(circle at {px} {py}, #6aa2ff 0, #2f6bf5 22%, #1d43bd 48%, #17277a 78%, #131d5c 100%); color: #ffffff; font-family: Nunito, sans-serif", f.high)>
                <span aria-hidden="true" style=format!("position: absolute; left: {px}; top: {py}; width: 1500px; height: 1500px; margin: -750px 0 0 -750px; border-radius: 50%; background: repeating-conic-gradient(rgba(160, 205, 255, .34) 0 8deg, transparent 8deg 22.5deg); -webkit-mask-image: radial-gradient(closest-side, #000 8%, transparent 62%); mask-image: radial-gradient(closest-side, #000 8%, transparent 62%); animation: shop-rays 80s linear infinite") />
                {awning(&f)}
                {stars(&f)}
                <div role="status" aria-label=at!(purse_say) style=format!("position: absolute; right: {}px; top: {}px; z-index: 4", f.edge, f.purse)>
                    <CoinTag text=purse kind="purse" />
                </div>
                <Show when=yes!(can_go)>
                    <div style=format!("position: absolute; {}; z-index: 4", f.door)>
                        <Button label=t!("Mở đảo") icon="tree-palm" kind="color" hue="mint" on_press=on_isle />
                    </div>
                </Show>
                <div aria-hidden="true" style=format!("position: absolute; left: {px}; top: {py}; width: {stand}px; margin-left: -{}px; margin-top: {}px", stand / 2, f.stand_top)>
                    <svg width="100%" viewBox="0 0 300 104" style="display: block; overflow: visible" inner_html=include_str!("art/shop-stand.svg") />
                </div>
                // Đổi món thì món mới nhảy vào bục, nên cả cụm được dựng lại.
                {move || view! {
                    <div style=format!("position: absolute; left: {px}; top: {py}; margin: {}px 0 0 -{}px; animation: shop-in .42s cubic-bezier(.2, .9, .3, 1)", f.item_top, item / 2)>
                        <div style="filter: drop-shadow(0 0 26px rgba(255, 241, 189, .75)); animation: shop-float 3.4s ease-in-out infinite">
                            <WareArt art=code.get().to_owned() size=f64::from(item) />
                        </div>
                    </div>
                }}
                <Show when=yes!(was)>
                    <div style=format!("position: absolute; left: {px}; top: {py}; margin: {}; rotate: 9deg", f.sale_at)>
                        <SaleTag text=format!("-{SALE_OFF}%") size=f.sale />
                    </div>
                </Show>
                <button type="button" aria-label=t!("Chào Zét") on:click=fire!(on_zet) style=format!("position: absolute; {}; width: {zet}px; height: {zet}px; padding: 0; border: 0; background: transparent; cursor: pointer", f.zet_at, zet = f.zet)>
                    <Zet size=f.zet mood=mood />
                </button>
                <div style=format!("position: absolute; {}; z-index: 3", f.text)>
                    <span data-hue=at!(hue) style="display: inline-flex; align-items: center; height: 28px; padding: 0 11px; border-radius: 9px; background: var(--face); color: var(--hink); font: 800 14px/1 Nunito, sans-serif">
                        {txt!(kind)}
                    </span>
                    <h2 style=format!("margin: 8px 0 0; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; font-size: {}px; line-height: 1.05; letter-spacing: -.01em; text-shadow: 0 4px 0 #101a55; text-wrap: balance", f.name)>
                        {txt!(title)}
                    </h2>
                    <p role="status" style=format!("margin: 8px 0 0; font-size: {}px; line-height: 1.4; font-weight: 700; color: #dfe8fd; text-wrap: pretty", f.words)>
                        {txt!(words)}
                    </p>
                    <div style=format!("margin-top: {act}px; display: flex; flex-wrap: wrap; align-items: center; justify-content: {just}; gap: 10px")>
                        <Show when=yes!(can_buy)>
                            <button type="button" on:click=fire!(on_buy) style="height: 60px; padding: 0 24px 2px 22px; box-sizing: border-box; border: 3px solid #ffffff; border-bottom: 9px solid #e0a800; border-radius: 20px; background: #ffd21f; display: flex; align-items: center; gap: 9px; color: #4a3500; font: 800 22px/1 'Baloo 2', Nunito, sans-serif; white-space: nowrap; box-shadow: 0 6px 22px rgba(255, 210, 31, .45); cursor: pointer">
                                {txt!(buy)}
                                <Coin size=26.0 />
                                <span style="font-variant-numeric: tabular-nums">{txt!(price)}</span>
                                <Show when=yes!(was)>
                                    <s style="font: 800 16px/1 Nunito, sans-serif; opacity: .65">{txt!(was)}</s>
                                </Show>
                            </button>
                        </Show>
                        <Show when=yes!(lack)>
                            <span style="min-height: 52px; padding: 6px 18px; box-sizing: border-box; border: 2px solid #8db4ff; border-radius: 18px; background: rgba(16, 26, 85, .5); display: flex; align-items: center; font: 800 17px/1.2 Nunito, sans-serif; color: #ffffff">
                                {txt!(lack)}
                            </span>
                        </Show>
                        <Show when=yes!(can_open)>
                            <Button label=t!("Mở đảo, có ngay {} xu", GIFT_COINS) icon="tree-palm" kind="color" hue="mint" on_press=on_isle />
                        </Show>
                        <Show when=yes!(can_use)>
                            <Button label=use_text icon=use_icon kind="color" hue="mint" on_press=on_use />
                        </Show>
                        <Show when=yes!(can_keep)>
                            <button type="button" aria-pressed=at!(kept) on:click=fire!(on_keep) style=css!("height: 48px; padding: 0 14px; border: 2px solid #8db4ff; border-radius: 16px; background: {}; display: flex; align-items: center; gap: 8px; color: #ffffff; font: 800 16px/1 Nunito, sans-serif; cursor: pointer", keep_bg)>
                                <Icon icon="pin" size=19.0 fill="none" stroke="#ffffff" w=2.4 />
                                {txt!(keep)}
                            </button>
                        </Show>
                        <Show when=yes!(can_back)>
                            <button type="button" on:click=fire!(on_back) style="height: 48px; padding: 0 10px; border: 0; border-radius: 14px; background: transparent; color: #dfe8fd; font: 800 16px/1 Nunito, sans-serif; text-decoration: underline; text-underline-offset: 4px; cursor: pointer">
                                {t!("Trả lại")}
                            </button>
                        </Show>
                    </div>
                </div>
            </section>
        </div>
    }
}
