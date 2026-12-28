//! Từ FreeColor.dc.html của bản vẽ.
use crate::prelude::*;
use blitz_core::paint::Paint;

/// Nút màu tự chọn, đứng cuối một hàng màu có sẵn. Bấm vào thì mở bảng chọn màu của hệ thống.
#[component]
pub fn FreeColor(
    /// Màu tự chọn đang dùng, `#rrggbb`. Trống là đang dùng một màu có sẵn.
    #[prop(into, optional)] own: Signal<String>,
    /// Chưa có màu tự chọn thì bảng mở ra ở màu này.
    #[prop(into, default = "#4cc3ff".into())] from: Signal<String>,
    #[prop(into, optional)] on_pick: On<String>,
    /// Chấm tròn như hàng màu mực, thay vì ô vuông như hàng màu giấy.
    #[prop(into, optional)] dot: Signal<bool>,
    #[prop(into, optional)] phone: Signal<bool>,
) -> impl IntoView {
    let paint = calc(move || own.with(|c| Paint::read(c)));
    let on = calc(move || paint.get().is_some());
    let now = calc(move || if on.get() { own.get() } else { from.get() });
    let hold = calc(move || match (dot.get(), phone.get()) {
        (true, true) => "width: 40px; height: 44px",
        (true, false) => "width: 34px; height: 38px",
        _ => "width: 30px; height: 32px",
    });
    let face = calc(move || {
        let fill = paint.get().map_or("conic-gradient(#ff8a65, #ffd21f, #5fdd9d, #4cc3ff, #c794ff, #ff8fc0, #ff8a65)".to_owned(), Paint::code);
        if dot.get() {
            let ring = if on.get() { "; box-shadow: 0 0 0 3px var(--paper), 0 0 0 6px var(--blue)" } else { "" };
            return format!("width: 24px; height: 24px; border: 2px solid var(--line-2); border-radius: 50%; background: {fill} border-box{ring}");
        }
        let tone = |name: &str| paint.get().map_or("var(--line-2)".to_owned(), |p| format!("#{:06x}", p.tone(name).0));
        format!("width: 30px; height: 32px; border: 2px solid {}; border-bottom-width: 4px; border-radius: 10px; background: {fill} border-box; color: {}", tone("--edge"), tone("--hink"))
    });
    let check = calc(move || on.get() && !dot.get());
    // Ngón tay cần chỗ chạm rộng hơn ô màu.
    let reach = calc(move || if phone.get() && !dot.get() { "inset: -7px; width: calc(100% + 14px); height: calc(100% + 14px)" } else { "inset: 0; width: 100%; height: 100%" });
    view! {
        <div>
            <label title=t!("Màu tự chọn") style=css!("position: relative; flex: none; {}; display: flex; align-items: center; justify-content: center; cursor: pointer", hold)>
                <span aria-hidden="true" style=css!("box-sizing: border-box; display: flex; align-items: center; justify-content: center; {}", face)>
                    <Show when=yes!(check)>
                        <Icon icon="check" size=17.0 fill="none" stroke="currentColor" w=3.8 />
                    </Show>
                </span>
                <input type="color" aria-label=t!("Màu tự chọn") prop:value=move || now.get() on:input=move |e| on_pick.call(event_target_value(&e)) style=css!("position: absolute; {}; box-sizing: border-box; margin: 0; padding: 0; border: 0; opacity: 0; cursor: pointer", reach) />
            </label>
        </div>
    }
}
