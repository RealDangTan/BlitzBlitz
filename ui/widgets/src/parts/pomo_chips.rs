//! Từ PomoChips.dc.html của bản vẽ.
use crate::prelude::*;

/// Một nút chọn trong [`PomoChips`].
#[derive(Clone, Default, PartialEq, serde::Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Pill {
    pub label: String,
    pub say: String,
    pub on: bool,
    #[serde(skip)]
    pub press: On,
}

/// Dãy nút chọn một trong đồng hồ Pomodoro, có thể kèm hai nút bớt và thêm.
#[component]
pub fn PomoChips(
    /// Chữ đứng trước dãy nút. Trống thì dãy nút chiếm cả hàng.
    #[prop(into, optional)] label: Signal<String>,
    #[prop(into, default = "Lượt làm dài bao lâu".into())] say: Signal<String>,
    #[prop(into, optional)] list: Signal<Vec<Pill>>,
    /// Xếp thành bấy nhiêu cột. 0 là một hàng.
    #[prop(into, optional)] cols: Signal<f64>,
    #[prop(into, optional)] steps: Signal<bool>,
    #[prop(into, default = true.into())] can_less: Signal<bool>,
    #[prop(into, default = true.into())] can_more: Signal<bool>,
    #[prop(into, optional)] on_less: On,
    #[prop(into, optional)] on_more: On,
) -> impl IntoView {
    let flow = calc(move || match cols.get() {
        0.0 => "display: flex; gap: 5px".to_owned(),
        n => format!("display: grid; grid-template-columns: repeat({n}, minmax(0, 1fr)); gap: 5px"),
    });
    let ink = |can: Signal<bool>| calc(move || if can.get() { "1" } else { ".45" });
    let (less_ink, more_ink) = (ink(can_less), ink(can_more));
    view! {
        <div>
            <div role="group" aria-label=at!(say) data-hue="pink" style="margin-top: 8px; display: flex; align-items: center; gap: 5px">
                <Show when=yes!(label)>
                    <span style="flex: none; width: 58px; font: 800 14px/1.2 Nunito, sans-serif; color: var(--ink-2)">
                        <span>{txt!(label)}</span>
                    </span>
                </Show>
                <div style=css!("flex: 1; min-width: 0; {}", flow)>
                    <Each list=list key=|_, p| p.say.clone() let:p>
                        {
                        let look = calc(move || match p.with(|p| p.on) {
                            true => "background: var(--face); border-color: var(--edge); color: var(--hink)",
                            false => "background: var(--paper); border-color: var(--light); color: var(--ink-2)",
                        });
                        view! {
                        <button type="button" aria-pressed=at!(p.on) aria-label=at!(p.say) on:click=fire!(p.press) style=css!("flex: 1; min-width: 0; height: 36px; box-sizing: border-box; padding: 0 4px; border: 2px solid; border-bottom-width: 4px; border-radius: 12px; {}; font: 800 14px/1 Nunito, sans-serif; white-space: nowrap; cursor: pointer", look)>
                            <span>{txt!(p.label)}</span>
                        </button>
                        }
                        }
                    </Each>
                </div>
                <Show when=yes!(steps)>
                    <button type="button" aria-label=t!("Bớt 5 phút") title=t!("Bớt 5 phút") disabled=move || !can_less.get() on:click=fire!(on_less) style=css!("flex: none; width: 34px; height: 36px; box-sizing: border-box; padding: 0; background: var(--paper); border: 2px solid var(--light); border-bottom-width: 4px; border-radius: 12px; display: flex; align-items: center; justify-content: center; opacity: {}; cursor: pointer", less_ink)>
                        <Icon icon="minus" size=16.0 fill="none" stroke="var(--ink-2)" w=3.4 />
                    </button>
                    <button type="button" aria-label=t!("Thêm 5 phút") title=t!("Thêm 5 phút") disabled=move || !can_more.get() on:click=fire!(on_more) style=css!("flex: none; width: 34px; height: 36px; box-sizing: border-box; padding: 0; background: var(--paper); border: 2px solid var(--light); border-bottom-width: 4px; border-radius: 12px; display: flex; align-items: center; justify-content: center; opacity: {}; cursor: pointer", more_ink)>
                        <Icon icon="plus" size=16.0 fill="none" stroke="var(--ink-2)" w=3.4 />
                    </button>
                </Show>
            </div>
        </div>
    }
}
