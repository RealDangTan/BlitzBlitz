//! Cửa hàng của đảo: tám món đồ, giá như ở Shop trong Profile, trả lại lúc nào cũng được.

use super::*;
use blitz_core::isle::GOODS;
use blitz_core::shop;

#[component]
pub(super) fn Shop(v: Visit) -> impl IntoView {
    let wide = v.wide;
    let coins = Memo::new(move |_| v.see(|s| s.coins));
    let wares = v.app.memo(|d, clock| shop::wares(d, clock, &[]));
    // Món đang ở sạp hôm nay thì ở đây cũng bớt giá y vậy.
    let price = move |code: &str| wares.with(|all| all.iter().find(|w| w.good.code == code).map_or(0, |w| w.price));
    let now = move || isle::good(v.good.get()).copied().unwrap_or(GOODS[0]);
    // Món này đã mua mà còn đang cất.
    let kept = Memo::new(move |_| {
        let code = v.good.get();
        v.see(|s| s.decor.iter().find(|d| d.item == code && d.at.is_none()).map(|d| d.id.clone()))
    });
    let owned = calc(move || kept.with(Option::is_some));
    let lack = calc(move || price(now().code) - coins.get());
    let can = calc(move || owned.get() || lack.get() <= 0);
    let art = calc(move || v.good.get().to_owned());
    let title = calc(move || t!(now().name));
    let line = calc(move || {
        if owned.get() {
            t!("Của bạn rồi, đang đợi được đặt lên đảo.").to_owned()
        } else if lack.get() > 0 {
            t!("Còn thiếu {} xu. Giá để nguyên cho bạn.", lack.get())
        } else {
            t!(now().line).to_owned()
        }
    });
    let act = calc(move || if owned.get() { t!("Đặt lên đảo") } else { t!("Mua") }.to_owned());
    let press = move |_| match kept.get_untracked() {
        Some(id) => v.place(id),
        None => v.play(Play::Buy { item: v.good.get_untracked().to_owned() }, || {}),
    };
    let cell = move |g: &isle::Good| {
        let code = g.code;
        view! { <ShopItem title=t!(g.name) art=code price=calc(move || price(code)) on=calc(move || v.good.get() == code) on_press=move |_| v.good.set(code) /> }
    };
    let row = move |goods: &[isle::Good]| {
        view! {
            <div style="position: relative; margin-bottom: 14px">
                <span aria-hidden="true" style="position: absolute; left: 0; right: 0; top: 86px; height: 15px; box-sizing: border-box; border-radius: 8px; background: #e3ab72; border-top: 3px solid #f3c998; border-bottom: 5px solid #b9783f" />
                <div style=format!("position: relative; display: grid; grid-template-columns: repeat({}, minmax(0, 1fr))", if wide { 4 } else { 3 })>
                    {goods.iter().map(cell).collect_view()}
                </div>
            </div>
        }
    };
    let (dir, side) = if wide {
        ("row", "width: 138px; padding: 12px 8px; border-left: 2px solid var(--sun-2); display: flex; flex-direction: column; align-items: center; gap: 8px; text-align: center")
    } else {
        ("column", "padding: 8px 10px; border-top: 2px solid var(--sun-2); display: flex; align-items: center; gap: 10px")
    };
    let purse = calc(move || coins.get().to_string());
    let mine = calc(move || t!("Bạn có {} xu", coins.get()));
    view! {
        <section aria-label=t!("Cửa hàng") style=format!("flex: 1; min-height: 0; border-radius: 16px; overflow: hidden; background: var(--sun); display: flex; flex-direction: {dir}")>
            <div data-scroll style="flex: 1; min-width: 0; min-height: 0; overflow: hidden auto; scrollbar-width: none; padding: 8px 6px 4px; box-sizing: border-box">
                {GOODS.chunks(if wide { 4 } else { 3 }).map(row).collect_view()}
            </div>
            <div style=format!("flex: none; box-sizing: border-box; background: var(--paper); {side}")>
                {wide.then(|| view! {
                    <CoinTag text=purse kind="purse" />
                    <span style="margin: auto 0 0; display: block">
                        <ShopArt art=art size=84.0 />
                    </span>
                })}
                <div style="flex: 1; min-width: 0">
                    <p style="margin: 0; font: 800 17px/1.2 'Baloo 2', Nunito, sans-serif">{txt!(title)}</p>
                    <p role="status" style="margin: 1px 0 0; font: 700 14px/1.3 Nunito, sans-serif; color: var(--ink-2)">{txt!(line)}</p>
                </div>
                <div style="flex: none; display: flex; flex-direction: column; align-items: center; gap: 6px">
                    {(!wide).then(|| view! { <span style="font: 800 13px/1.3 Nunito, sans-serif; color: var(--ink-2); white-space: nowrap">{txt!(mine)}</span> })}
                    <Show when=yes!(can)>
                        <Button label=act on_press=press />
                    </Show>
                </div>
            </div>
        </section>
    }
}
