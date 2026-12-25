//! Từ ReminderCard.dc.html của bản vẽ. Dùng chung cho Task và Habit, trong app, trên desktop và trên điện thoại.
use crate::prelude::*;
use blitz_core::act::Later;

/// Các lựa chọn của nút "Báo lại".
const LATER: [(&str, Later); 4] = [(vi!("10 phút"), Later::Soon), (vi!("1 tiếng"), Later::Hour), (vi!("Tối nay"), Later::Evening), (vi!("Ngày mai"), Later::Tomorrow)];

#[component]
pub fn ReminderCard(
    #[prop(into)] title: Signal<String>,
    /// "15:00, đến giờ rồi · Inbox"
    #[prop(into)]
    line: Signal<String>,
    /// Icon và màu của Habit. Task thì để trống.
    #[prop(into, optional)]
    icon: Signal<String>,
    #[prop(into, default = "sky".into())] hue: Signal<&'static str>, // ["yellow","sky","coral","grape","mint","pink"]
    /// Ghi chú và đếm ngày không tick xong được: nút chính là "Đã xem".
    #[prop(into, optional)]
    seen: Signal<bool>,
    /// Còn bao nhiêu lời nhắc đợi sau thẻ này.
    #[prop(into, optional)]
    more: Signal<usize>,
    /// Mũi nhọn cách mép phải bao nhiêu px, để chỉ đúng vào Zét. 0 là không có mũi nhọn.
    #[prop(into, default = 44.0.into())]
    tail: Signal<f64>,
    /// Thẻ nằm dưới Zét, nên mũi nhọn ở mép trên.
    #[prop(into, optional)]
    under: Signal<bool>,
    /// Có bàn phím để bấm ` không.
    #[prop(into, default = true.into())]
    keys: Signal<bool>,
    #[prop(into, optional)] on_open: On,
    #[prop(into, optional)] on_done: On,
    #[prop(into, optional)] on_close: On,
    #[prop(into, optional)] on_later: On<Later>,
    #[prop(into, optional)] phone: Signal<bool>,
) -> impl IntoView {
    let picking = RwSignal::new(false);
    let done = calc(move || if seen.get() { t!("Đã xem") } else { t!("Xong") });
    let idle = calc(move || !picking.get());
    let name = calc(move || t!("Nhắc giờ: {}", title.get()));
    let tap = calc(move || if phone.get() { 44 } else { 36 });
    let shut = calc(move || if phone.get() { 44.0 } else { 30.0 });
    let pad = calc(move || if phone.get() { "8px 8px 14px 16px" } else { "8px 8px 12px 14px" });
    let shut_label = calc(move || if keys.get() { t!("Đóng, chưa đổi gì (phím `)") } else { t!("Đóng, chưa đổi gì") }.to_owned());
    let rest = calc(move || format!("+{}", more.get()));
    let rest_label = calc(move || t!("Còn {} lời nhắc nữa", more.get()));
    let point = calc(move || match (tail.get(), under.get()) {
        (0.0, _) => String::new(),
        (x, false) => format!("right: {x}px; bottom: -12px; border-right: 3px solid #ffd21f; border-bottom: 3px solid #ffd21f"),
        (x, true) => format!("right: {x}px; top: -12px; border-left: 3px solid #ffd21f; border-top: 3px solid #ffd21f"),
    });
    view! {
        <div>
            <div role="alertdialog" aria-label=at!(name) data-hue=at!(hue) style=css!("position: relative; width: 100%; box-sizing: border-box; background: var(--paper); border: 3px solid #ffd21f; border-radius: 18px; padding: {}; display: flex; flex-direction: column; gap: 8px", pad)>
                <div style="display: flex; align-items: flex-start; gap: 6px">
                    <button type="button" data-tap on:click=fire!(on_open) title=t!("Mở trong BlitzBlitz") style=css!("flex: 1; min-width: 0; min-height: {}px; margin-top: 3px; padding: 0; border: 0; background: transparent; display: flex; align-items: flex-start; gap: 9px; color: var(--ink); text-align: left; cursor: pointer", tap)>
                        <Show when=yes!(icon)>
                            <Icon icon=icon size=22.0 fill="var(--fill)" stroke="var(--tink)" w=2.0 />
                        </Show>
                        <span style="flex: 1; min-width: 0">
                            <span style="display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 2; overflow: hidden; clip-path: inset(0 0 2px); overflow-wrap: anywhere; font-size: 17px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.24">
                                <span>{txt!(title)}</span>
                            </span>
                            <span style="display: block; margin-top: 1px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font: 700 13px/1.35 Nunito, sans-serif; color: var(--ink-3)">
                                <span>{txt!(line)}</span>
                            </span>
                        </span>
                    </button>
                    <Show when=yes!(more)>
                        <span aria-label=at!(rest_label) title=at!(rest_label) style="flex: none; margin-top: 5px; padding: 1px 7px; border-radius: 9px; background: var(--sun-2); font: 800 13px/1.4 Nunito, sans-serif; color: var(--sun-ink)">
                            <span>{txt!(rest)}</span>
                        </span>
                    </Show>
                    <span style="flex: none; display: flex; align-items: center">
                        <Show when=yes!(keys)>
                            <kbd aria-hidden="true" style="min-width: 18px; height: 20px; box-sizing: border-box; border: 2px solid var(--line); border-bottom-width: 3px; border-radius: 6px; display: flex; align-items: center; justify-content: center; font: 800 13px/1 Nunito, sans-serif; color: var(--ink-3)">"`"</kbd>
                        </Show>
                        <IconButton icon="x" label=shut_label kind="plain" size=shut glyph=16.0 w=3.0 on_press=on_close />
                    </span>
                </div>
                <Show when=yes!(idle)>
                    <div style="margin-right: 4px; display: flex; gap: 8px">
                        <button type="button" data-hue="mint" on:click=fire!(on_done) style=css!("flex: 1; height: {}px; box-sizing: border-box; padding: 0 10px; background: var(--face); border: 2px solid var(--edge); border-bottom-width: 4px; border-radius: 12px; display: flex; align-items: center; justify-content: center; gap: 7px; color: var(--hink); font: 800 15px/1 Nunito, sans-serif; white-space: nowrap; cursor: pointer", tap)>
                            <Icon icon="check" size=17.0 fill="none" stroke="var(--hink)" w=3.2 />
                            <span>{txt!(done)}</span>
                        </button>
                        <button type="button" aria-expanded="false" on:click=move |_| picking.set(true) style=css!("flex: 1; height: {}px; box-sizing: border-box; padding: 0 10px; background: var(--paper); border: 2px solid var(--line); border-bottom-width: 4px; border-radius: 12px; display: flex; align-items: center; justify-content: center; gap: 7px; color: var(--ink-2); font: 800 15px/1 Nunito, sans-serif; white-space: nowrap; cursor: pointer", tap)>
                            <Icon icon="clock" size=17.0 fill="none" stroke="var(--ink-2)" w=2.6 />
                            {t!("Báo lại")}
                        </button>
                    </div>
                </Show>
                <Show when=yes!(picking)>
                    <div role="group" aria-label=t!("Báo lại lúc nào") style="margin-right: 4px; display: flex; gap: 5px; animation: bz-rise .16s ease">
                        {LATER.map(|(label, to)| view! {
                            <button type="button" on:click=move |_| on_later.call(to) style=css!("flex: 1 1 auto; height: {}px; box-sizing: border-box; padding: 0 3px; background: var(--paper); border: 2px solid var(--line); border-bottom-width: 4px; border-radius: 11px; color: var(--ink-2); font: 800 13px/1 Nunito, sans-serif; white-space: nowrap; cursor: pointer", tap)>{t!(label)}</button>
                        }).into_view()}
                    </div>
                </Show>
                <Show when=yes!(point)>
                    <span aria-hidden="true" style=css!("position: absolute; width: 18px; height: 18px; box-sizing: border-box; background: var(--paper); rotate: 45deg; {}", point) />
                </Show>
            </div>
        </div>
    }
}
