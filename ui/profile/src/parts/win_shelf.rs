//! Từ WinShelf.dc.html của bản vẽ. Kệ những thành tích đang khoe trên Main.
use crate::prelude::*;
use blitz_core::rules::WINS_BY_WIDTH;

#[component]
pub fn WinShelf(
    #[prop(into)] list: Signal<Vec<MedalLook>>,
    /// Kệ có mấy chỗ, theo độ rộng của khối trên Main.
    #[prop(into)]
    room: Signal<usize>,
    /// Đang chọn cái nhường chỗ.
    #[prop(into, optional)]
    swap: Signal<bool>,
    #[prop(optional)] phone: bool,
    #[prop(into, optional)] on_press: On<Id>,
    #[prop(into, optional)] on_stop: On,
) -> impl IntoView {
    let (high, pad, head, side, size, small) = if phone { (232, "8px 14px 14px", 21, 0, 88, 14) } else { (296, "14px 26px 20px", 25, 10, 104, 16) };
    let title = calc(move || if swap.get() { t!("Bấm vào cái muốn thay") } else { t!("Đang khoe trên Main") });
    let wiggle = calc(move || if swap.get() { "animation: bz-sway .7s ease infinite; outline: 4px solid #2560f0; outline-offset: 2px" } else { "" });
    // Nhiều hơn chừng này thì chia ra nhiều tầng.
    let across = calc(move || {
        let n = room.get();
        let most = if phone { 3 } else if n > 5 { n.div_ceil(2) } else { n };
        n.clamp(1, most.max(1))
    });
    let floors = calc(move || {
        let all = list.get();
        let seats: Vec<Option<MedalLook>> = (0..room.get()).map(|i| all.get(i).cloned()).collect();
        seats.chunks(across.get()).map(<[_]>::to_vec).collect::<Vec<_>>()
    });
    let hint = calc(move || !phone && !swap.get() && room.get() < WINS_BY_WIDTH[2]);
    let seat = move |x: Signal<Option<MedalLook>>| {
        let Some(first) = x.get() else {
            return view! {
                <span style=format!("width: {size}px; height: {size}px; box-sizing: border-box; border: 4px dashed #b98500; border-radius: 50%; margin-bottom: 9px; display: flex; align-items: center; justify-content: center; font: 800 14px/1.2 Nunito, sans-serif; text-align: center")>
                    {t!("Còn chỗ")}
                </span>
            }
            .into_any();
        };
        let (id, title) = (first.id.clone(), first.title);
        let say = calc(move || if swap.get() { t!("Thay {title}", title) } else { t!("Xem {title}", title) });
        view! {
            <button type="button" aria-label=at!(say) on:click=move |_| on_press.call(id.clone()) style=css!("width: {size}px; padding: 0; border: 0; border-radius: 50%; background: transparent; {}; cursor: pointer", wiggle)>
                <MedalArt x=first size=size />
            </button>
        }
        .into_any()
    };
    view! {
        <div>
            <section aria-label=t!("Đang khoe trên Main") style=format!("position: relative; width: 100%; height: 100%; min-height: {high}px; box-sizing: border-box; padding: {pad}; border: 2px solid #e0a800; border-bottom-width: 7px; border-radius: 24px; color-scheme: light; background: #ffd21f; overflow: hidden; display: flex; flex-direction: column; color: #4a3500")>
                <span aria-hidden="true" style="position: absolute; left: 50%; bottom: -300px; width: 620px; height: 620px; margin-left: -310px; border-radius: 50%; background: #ffe270" />
                <div style="position: relative; min-height: 44px; display: flex; align-items: center; justify-content: space-between; gap: 10px">
                    <div>
                        <h2 role="status" style=format!("margin: 0; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; font-size: {head}px; line-height: 1.2")>
                            {txt!(title)}
                        </h2>
                        <Show when=yes!(hint)>
                            <p style="margin: 0; font: 700 15px/1.4 Nunito, sans-serif">{t!("Nới rộng khối Thành tích trên Main thì khoe được nhiều hơn.")}</p>
                        </Show>
                    </div>
                    <Show when=yes!(swap)>
                        <button type="button" on:click=fire!(on_stop) style="height: 44px; padding: 0 10px; border: 0; border-radius: 12px; background: transparent; color: #4a3500; font: 800 15px/1 Nunito, sans-serif; text-decoration: underline; text-underline-offset: 3px; cursor: pointer">
                            {t!("Thôi")}
                        </button>
                    </Show>
                </div>
                <div style="position: relative; flex: 1; display: flex; flex-direction: column; justify-content: flex-end; gap: 16px">
                    <Each list=floors key=|i, _| i let:slots>
                        <div>
                            <div style=css!("position: relative; z-index: 1; display: grid; grid-template-columns: repeat({}, minmax(0, 1fr)); padding: 0 {side}px", across)>
                                <Each list=slots key=|i, _| i let:x>
                                    <div style="min-width: 0; display: flex; justify-content: center; margin-bottom: -7px">{move || seat(x)}</div>
                                </Each>
                            </div>
                            <div aria-hidden="true" style="position: relative; height: 24px; border-radius: 9px; background: #e3ab72; border-top: 4px solid #f3c998; border-bottom: 7px solid #b9783f; box-sizing: border-box" />
                            <div style=css!("display: grid; grid-template-columns: repeat({}, minmax(0, 1fr)); padding: 9px {side}px 0", across)>
                                <Each list=slots key=|i, _| i let:x>
                                    <span style=format!("min-width: 0; padding: 0 4px; font: 800 {small}px/1.25 Nunito, sans-serif; text-align: center; text-wrap: balance; overflow-wrap: anywhere")>
                                        {move || x.with(|x| x.as_ref().map_or("", |x| x.title))}
                                    </span>
                                </Each>
                            </div>
                        </div>
                    </Each>
                </div>
            </section>
        </div>
    }
}
