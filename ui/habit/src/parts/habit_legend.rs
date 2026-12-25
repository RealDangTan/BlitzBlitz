//! Từ HabitLegend.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn HabitLegend(
    #[prop(into, optional)] select: Signal<bool>,
) -> impl IntoView {
    let tap = calc(move || if select.get() { t!("Hôm nay chưa làm") } else { t!("Làm xong thì bấm") });
    view! {
        <div>
            <div style="width: max-content; display: flex; flex-direction: column; gap: 6px; font-size: 14px; font-weight: 700; color: var(--ink-2)">
                <div style="min-height: 28px; display: flex; align-items: center; gap: 12px">
                    <span aria-hidden="true" data-hue="coral" style="flex: none; position: relative; width: 26px; height: 26px; border-radius: 50%; background: var(--edge)">
                        <span style="position: absolute; inset: 2.5px; border-radius: 50%; background: var(--paper)" />
                        <span style="position: absolute; inset: 6px; border-radius: 50%; background: var(--face)" />
                    </span>
                    <span>
                        <span>{txt!(tap)}</span>
                    </span>
                </div>
                <div style="min-height: 28px; display: flex; align-items: center; gap: 12px">
                    <span aria-hidden="true" data-hue="coral" style="flex: none; position: relative; width: 26px; height: 26px; border-radius: 50%; background: var(--edge)">
                        <span style="position: absolute; inset: 2.5px; border-radius: 50%; background: var(--edge)" />
                        <span style="position: absolute; inset: 6px; border-radius: 50%; background: var(--face)" />
                        <span style="position: absolute; right: -5px; bottom: -4px; width: 15px; height: 15px; box-sizing: border-box; border: 2px solid var(--edge); border-radius: 50%; background: var(--paper); display: flex; align-items: center; justify-content: center">
                            <Icon icon="check" size=9.0 fill="none" stroke="var(--tink)" w=5.0 />
                        </span>
                    </span>
                    <span>
                        {t!("Hôm nay đã làm")}
                    </span>
                </div>
            </div>
        </div>
    }
}
