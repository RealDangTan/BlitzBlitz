//! Từ BlockChip.dc.html của bản vẽ. Khối thu nhỏ: nằm trong khay, theo tay khi kéo, và là một dòng khi sắp khối trên điện
//! thoại.
use crate::prelude::*;

#[component]
pub fn BlockChip(
    #[prop(into)] title: Signal<String>,
    #[prop(into)] icon: Signal<String>,
    #[prop(into)] hue: Signal<&'static str>,
    #[prop(optional)] row: bool,
    #[prop(into, optional)] on_press: On,
    #[prop(into, optional)] on_grab: On<ev::PointerEvent>,
    #[prop(into, optional)] on_hide: On,
) -> impl IntoView {
    let wide = if row { "100%" } else { "max-content" };
    let say = calc(move || t!("Đặt {} lên trang", title.get()));
    let drag_say = calc(move || t!("Kéo để dời {}", title.get()));
    let stud = || view! { <span style="width: 18px; height: 10px; box-sizing: border-box; border: 2px solid var(--edge); border-bottom: 0; border-radius: 5px 5px 0 0; background: var(--light)" /> };
    let body = if row {
        view! {
            <div style="position: relative; width: 100%; height: 56px; box-sizing: border-box; border: 2px solid var(--edge); border-bottom-width: 6px; border-radius: 16px; background: var(--face); display: flex; align-items: center; color: var(--hink); font: 800 17px/1.2 Nunito, sans-serif">
                <button type="button" data-hold on:pointerdown=fire!(on_grab) aria-label=at!(drag_say) style="flex: none; width: 46px; height: 48px; padding: 0; border: 0; border-radius: 12px; background: transparent; display: flex; align-items: center; justify-content: center; color: inherit; cursor: grab; touch-action: none">
                    <Grip label=drag_say />
                </button>
                <Icon icon=icon size=24.0 fill="#ffffff" stroke="var(--hink)" w=2.0 />
                <span style="flex: 1; min-width: 0; margin-left: 10px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap">
                    {txt!(title)}
                </span>
                <button type="button" on:click=fire!(on_hide) style="flex: none; height: 44px; margin-right: 4px; padding: 0 12px; border: 0; border-radius: 12px; background: transparent; color: inherit; font: 800 15px/1 Nunito, sans-serif; cursor: pointer">
                    {t!("Cất")}
                </button>
            </div>
        }
        .into_any()
    } else {
        view! {
            <button type="button" on:click=fire!(on_press) on:pointerdown=fire!(on_grab) aria-label=at!(say) title=at!(say) style="position: relative; width: 100%; height: 50px; padding: 0 16px 0 12px; box-sizing: border-box; border: 2px solid var(--edge); border-bottom-width: 6px; border-radius: 15px; background: var(--face); display: flex; align-items: center; gap: 9px; color: var(--hink); font: 800 16px/1.2 Nunito, sans-serif; cursor: grab; touch-action: none">
                <Icon icon=icon size=22.0 fill="#ffffff" stroke="var(--hink)" w=2.0 />
                <span style="min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap">
                    {txt!(title)}
                </span>
            </button>
        }
        .into_any()
    };
    view! {
        <div>
            <div data-hue=at!(hue) style=format!("position: relative; width: {wide}; max-width: 100%; padding-top: 6px")>
                <span aria-hidden="true" style="position: absolute; left: 16px; top: 0; display: flex; gap: 7px">
                    {stud()} {stud()}
                </span>
                {body}
            </div>
        </div>
    }
}
