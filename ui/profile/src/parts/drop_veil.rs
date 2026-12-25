//! Từ DropVeil.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn DropVeil(
    #[prop(into, default = "Your PC".into())] folder: Signal<String>,
    #[prop(into, default = "D:\\Ảnh và ghi chú".into())] path: Signal<String>,
) -> impl IntoView {
    view! {
        <div>
            <div style="width: 100%; height: 100%; box-sizing: border-box; border: 4px dashed var(--blue); border-radius: 28px; background: var(--drop); display: flex; align-items: center; justify-content: center; flex-direction: column; gap: 14px; padding: 24px; text-align: center">
                <span data-hue="sky" style="width: 92px; height: 92px; box-sizing: border-box; background: var(--face); border: 2px solid var(--edge); border-bottom: 8px solid var(--edge); border-radius: 28px; display: flex; align-items: center; justify-content: center; rotate: -5deg">
                    <Icon icon="upload" size=46.0 fill="#ffffff" stroke="var(--hink)" w=2.4 />
                </span>
                <div style="font-size: 30px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.15">
                    {t!("Thả để chép vào ")}
                    <span>{txt!(folder)}</span>
                </div>
                <div style="font-size: 16px; line-height: 1.5; color: var(--ink-2)">
                    <div>
                        {t!("Bản gốc vẫn ở chỗ cũ, bản chép nằm trong")}
                    </div>
                    <div style="font-weight: 800; color: var(--ink)">
                        <span>{txt!(path)}</span>
                    </div>
                </div>
            </div>
        </div>
    }
}
