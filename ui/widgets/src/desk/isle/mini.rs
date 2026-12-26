//! Nhà lúc thu nhỏ, từ HouseMini.dc.html của bản vẽ. Nhìn dáng con thú là biết nó thèm gì: không số, không chấm đỏ.

use super::*;
use blitz_core::isle::{CLEAN, FULL, FUN};

/// Cánh cửa đóng có tờ giấy, lúc nó đi thám hiểm.
const DOOR: &str = r##"<path d="M0 58V22Q0 0 22 0T44 22V58Z" fill="#8a5a2b"/><path d="M5 58V23Q5 5 22 5T39 23V58Z" fill="#eda066"/><path d="M12 20l19-2l1 20l-19 2Z" fill="#fffbe8"/><path d="M16 26l11-1M16.500 32l9-1" stroke="#8a5a2b" stroke-width="2.400" stroke-linecap="round"/>"##;

#[component]
pub fn HouseMini(#[prop(into)] on_press: On, #[prop(into)] on_grab: On<ev::PointerEvent>) -> impl IntoView {
    let scene = App::here().memo(isle::scene);
    let who = Memo::new(move |_| scene.with(|s| s.as_ref().and_then(|s| s.resident().cloned())).unwrap_or_default());
    let house = Memo::new(move |_| scene.with(|s| s.as_ref().and_then(|s| s.house.clone())).unwrap_or_default());
    let live = calc(move || who.with(|m| !m.pet.name.is_empty()));
    let empty = calc(move || !live.get());
    let here = calc(move || live.get() && !house.with(|h| h.away));
    let gone = calc(move || live.get() && house.with(|h| h.away));
    let night = calc(move || house.with(|h| h.asleep));
    let mood = calc(move || house.with(|h| match () {
        () if h.asleep => "ngu",
        () if h.working => "lam-viec",
        () => house::mood_of(h),
    }));
    let mess = calc(move || house.with(house::mess_of));
    let size = calc(move || if who.with(Member::adult) { 76.0 } else { 92.0 });
    let name = calc(move || who.with(called));
    let say = calc(move || {
        let how = house.with(|h| match h.want() {
            _ if h.away => t!("đang đi xa"),
            _ if h.asleep => t!("đang ngủ"),
            _ if h.working => t!("đang ngồi làm cùng bạn"),
            Some(FULL) => t!("thèm ăn"),
            Some(FUN) => t!("muốn chơi"),
            Some(CLEAN) => t!("đang lấm lem"),
            Some(_) => t!("buồn ngủ"),
            None => t!("đang ổn"),
        });
        t!("{} {}, bấm để mở ra", name.get(), how)
    });
    let look = calc(move || {
        let (bg, rim) = if night.get() { ("#e2d2ff", "#b792ea") } else { ("#ffffff", "#c9cfe6") };
        format!("background: {bg}; border: 2px solid {rim}; border-bottom-width: 5px")
    });
    view! {
        <div>
            <Show when=yes!(empty)>
                <WidgetMini icon="tree-palm" hue="mint" text=t!("Đảo nhỏ") on_press=on_press on_grab=on_grab />
            </Show>
            <Show when=yes!(live)>
                <button type="button" data-grab aria-label=at!(say) title=t!("Bấm để mở ra, kéo để dời chỗ") on:click=fire!(on_press) on:pointerdown=fire!(on_grab)
                    style=css!("position: relative; width: 100%; height: 46px; box-sizing: border-box; padding: 0 14px 0 92px; {}; border-radius: 16px; display: flex; align-items: center; color-scheme: light; color: #23284a; font: 800 17px/1.15 'Baloo 2', Nunito, sans-serif; text-align: left; cursor: pointer; touch-action: none", look)>
                    <Show when=yes!(here)>
                        <span style="position: absolute; left: 2px; bottom: -3px; display: block; pointer-events: none">
                            <Pet sp=sig!(who.pet.sp) stage=calc(move || who.with(Member::stage)) form=sig!(who.pet.form) wear=sig!(who.pet.wear) mood=mood mess=mess size=size />
                        </span>
                    </Show>
                    <Show when=yes!(gone)>
                        <svg aria-hidden="true" width="44" height="58" viewBox="0 0 44 58" style="position: absolute; left: 24px; bottom: -3px; display: block" inner_html=DOOR />
                    </Show>
                    <span style="min-width: 0; white-space: nowrap; overflow: hidden; text-overflow: ellipsis">{txt!(name)}</span>
                </button>
            </Show>
        </div>
    }
}
