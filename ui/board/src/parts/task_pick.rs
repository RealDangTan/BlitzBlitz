//! Từ TaskPick.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn TaskPick(
    #[prop(into, default = "Gửi báo giá Company A".into())] title: Signal<String>,
    #[prop(into, default = "high".into())] priority: Signal<&'static str>, // ["none","low","medium","high"]
    #[prop(into, default = "Hôm nay, 14:00".into())] date: Signal<String>,
    #[prop(into, optional)] on: Signal<bool>,
    #[prop(into, optional)] selected: Signal<bool>,
    #[prop(into, optional)] on_press: On,
) -> impl IntoView {
    let off = calc(move || !on.get());
    let has_flag = calc(move || matches!(priority.get(), "high" | "medium"));
    let has_date = calc(move || !date.with(String::is_empty));
    let has_meta = calc(move || on.get() || has_flag.get() || has_date.get());
    let bg = calc(move || if selected.get() { "var(--sky)" } else { "var(--paper)" });
    let line = calc(move || if selected.get() { "#4cc3ff" } else { "var(--line)" });
    let tip = calc(move || if on.get() { t!("Chọn thẻ này trên board") } else { t!("Đặt lên board") });
    view! {
        <div>
            <button type="button" on:click=fire!(on_press) title=at!(tip) aria-pressed=at!(selected) style=css!("width: 100%; min-height: 48px; box-sizing: border-box; background: {}; border: 2px solid {}; border-bottom: 4px solid {}; border-radius: 14px; padding: 8px 12px 8px 10px; display: flex; align-items: center; gap: 11px; color: var(--ink); font: 700 15px/1.35 Nunito, sans-serif; text-align: left; cursor: pointer", bg, line, line)>
                <Show when=yes!(on)>
                    <span aria-hidden="true" data-hue="mint" style="flex: none; width: 28px; height: 28px; box-sizing: border-box; border: 2px solid var(--edge); border-radius: 50%; background: var(--face); display: flex; align-items: center; justify-content: center">
                        <Icon icon="check" size=16.0 fill="none" stroke="var(--hink)" w=3.6 />
                    </span>
                </Show>
                <Show when=yes!(off)>
                    <span aria-hidden="true" style="flex: none; width: 28px; height: 28px; border-radius: 50%; background: var(--pick-2); display: flex; align-items: center; justify-content: center">
                        <Icon icon="plus" size=17.0 fill="none" stroke="var(--blue-2)" w=3.2 />
                    </span>
                </Show>
                <span style="flex: 1; min-width: 0; display: flex; flex-direction: column; gap: 3px">
                    <span style="overflow-wrap: anywhere">
                        <span>{txt!(title)}</span>
                    </span>
                    <Show when=yes!(has_meta)>
                        <span style="display: flex; flex-wrap: wrap; align-items: center; gap: 3px 12px">
                            <Show when=yes!(on)>
                                <span style="font-size: 13px; line-height: 1.2; font-weight: 800; color: var(--green-2)">
                                    {t!("Trên board")}
                                </span>
                            </Show>
                            <Show when=yes!(has_flag)>
                                <PriorityFlag priority=priority />
                            </Show>
                            <Show when=yes!(has_date)>
                                <DateTag date=date />
                            </Show>
                        </span>
                    </Show>
                </span>
            </button>
        </div>
    }
}
