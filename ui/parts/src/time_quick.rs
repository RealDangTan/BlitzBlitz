//! Chọn giờ bằng một hai cú bấm, đứng cạnh [`TimeWheel`](crate::TimeWheel): nút "Bây giờ", rồi cộng thêm vài phút.
use crate::prelude::*;

const MORE: [Minute; 6] = [5, 10, 15, 30, 45, 60];

/// Bấm liền tay thì lần sau tính từ lần trước, không đợi giờ vừa chọn đi một vòng qua phần lưu rồi mới về.
const HASTE_MS: f64 = 1_000.0;

#[component]
pub fn TimeQuick(
    /// Giờ bánh xe đang chỉ.
    #[prop(into)]
    value: Signal<Minute>,
    #[prop(into, optional)] phone: Signal<bool>,
    #[prop(into)] on_pick: On<Minute>,
) -> impl IntoView {
    let last = StoredValue::new((0, f64::NEG_INFINITY));
    let pick = move |t: Minute| {
        last.set_value((t, js_sys::Date::now()));
        on_pick.call(t);
    };
    let now = move |_: ev::MouseEvent| {
        let clock = js_sys::Date::new_0();
        pick((clock.get_hours() * 60 + clock.get_minutes()) as Minute);
    };
    let add = move |by: Minute| {
        let (t, at) = last.get_value();
        let hasty = js_sys::Date::now() - at < HASTE_MS;
        pick(later(if hasty { t } else { value.get_untracked() }, by));
    };
    let tall = calc(move || if phone.get() { 44 } else { 38 });
    let look = move |ink: &'static str| {
        move || format!("width: 100%; min-width: 0; height: {}px; box-sizing: border-box; padding: 0; background: var(--paper); border: 2px solid var(--line); border-bottom-width: 4px; border-radius: 12px; display: flex; align-items: center; justify-content: center; gap: 7px; color: {}; font: 800 15px/1 Nunito, sans-serif; white-space: nowrap; cursor: pointer; touch-action: manipulation", tall.get(), ink)
    };
    view! {
        <div role="group" aria-label=t!("Chọn giờ nhanh") style="display: flex; flex-direction: column; gap: 6px">
            <button type="button" on:click=now style=look("var(--blue-3)")>
                <Icon icon="zap" size=17.0 fill="none" stroke="var(--blue-3)" w=2.8 />
                <span>{t!("Bây giờ")}</span>
            </button>
            <div style="margin-top: 4px; font: 800 14px/1.2 Nunito, sans-serif; color: var(--ink-3)">{t!("Cộng thêm phút")}</div>
            <div style="display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 6px">
                {MORE.map(|by| view! {
                    <button type="button" aria-label=t!("Cộng {} phút", by) on:click=move |_| add(by) style=look("var(--ink)")>
                        <span>{format!("+{by}")}</span>
                    </button>
                }).into_view()}
            </div>
        </div>
    }
}

/// Qua nửa đêm thì là đầu ngày hôm sau; việc của hôm nay tự sang ngày đó, xem `Clock::day_for`.
fn later(t: Minute, by: Minute) -> Minute {
    (t + by) % 1440
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adding_goes_around_midnight() {
        assert_eq!([later(14 * 60 + 37, 15), later(23 * 60 + 50, 15), later(23 * 60, 60)], [14 * 60 + 52, 5, 0]);
    }
}
