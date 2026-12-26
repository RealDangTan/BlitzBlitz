//! Từ Sheet.dc.html của bản vẽ.
use crate::prelude::*;
use serde_json::json;
use wasm_bindgen::JsCast;

#[component]
pub fn Sheet(
    #[prop(into, default = t!("Ngày").into())] title: Signal<String>,
    #[prop(into, optional)] label: Signal<String>,
    #[prop(into, optional)] tall: Signal<String>,
    #[prop(into, default = "0 16px 28px".into())] pad: Signal<String>,
    #[prop(into, default = 50.0.into())] z: Signal<f64>,
    #[prop(into, optional)] on_close: On,
    children: Children,
) -> impl IntoView {
    back_presses(on_close);
    let say = calc(move || if label.with(String::is_empty) { title.get() } else { label.get() });
    let head = calc(move || !title.with(String::is_empty));
    let size = calc(move || match tall.get() {
        t if t.is_empty() => "max-height: calc(100% - var(--kb, 0px) - 64px)".to_owned(),
        t => format!("height: {t}"),
    });
    // Kéo thanh nắm xuống quá 70px rồi thả là đóng.
    let down = move |e: ev::PointerEvent| {
        let grip = e.current_target().and_then(|t| t.dyn_into::<web_sys::Element>().ok());
        let Some(sheet) = grip.and_then(|g| g.parent_element()).and_then(|p| p.dyn_into::<web_sys::HtmlElement>().ok()) else { return };
        let from = f64::from(e.client_y());
        let zoom = sheet.get_bounding_client_rect().width() / f64::from(sheet.offset_width());
        let zoom = if zoom.is_finite() && zoom > 0.0 { zoom } else { 1.0 };
        let pulled = move |e: &ev::PointerEvent| (f64::from(e.client_y()) - from) / zoom;
        let (moving, back) = (sheet.clone(), sheet.clone());
        Drag::start(
            move |e| {
                let _ = moving.style().set_property("transform", &format!("translateY({}px)", pulled(&e).max(0.0)));
            },
            move |e| {
                let by = pulled(&e).max(0.0);
                let settle = move || {
                    let _ = sheet.style().remove_property("transform");
                };
                if by > 70.0 {
                    // Đóng trước rồi mới bỏ chỗ đang kéo, để tấm đi tiếp xuống từ ngón tay chứ không giật về.
                    on_close.call(e.into());
                    request_animation_frame(settle);
                } else {
                    settle();
                    if by > 0.0 && !calm_motion() {
                        animate(&back, json!([{ "transform": format!("translateY({by}px)") }, { "transform": "none" }]), json!({ "duration": 180, "easing": "ease" }));
                    }
                }
            },
        );
    };
    // `pad` đã tính 20px cho vạch vuốt về ở đáy; máy có thanh điều hướng cao hơn thì chừa thêm.
    view! {
        <div>
            <style>".sheet{padding-bottom:max(0px,env(safe-area-inset-bottom,0px) - 20px)}"</style>
            <div style=css!("position: absolute; inset: 0; z-index: {}", z)>
                <button type="button" data-cover tabindex="-1" aria-label=t!("Đóng") on:click=fire!(on_close) style="position: absolute; inset: 0; width: 100%; padding: 0; border: 0; background: var(--shade); cursor: default; animation: bz-fade .18s ease" />
                <section class="sheet" role="dialog" aria-label=at!(say) style=css!("position: absolute; left: 0; right: 0; bottom: var(--kb, 0px); box-sizing: border-box; {}; background: var(--paper); border-top: 2px solid var(--line-2); border-radius: 26px 26px 0 0; display: flex; flex-direction: column; overflow: hidden; animation: bz-up .22s ease", size)>
                    <div on:pointerdown=down style="flex: none; height: 24px; display: flex; align-items: center; justify-content: center; cursor: grab; touch-action: none">
                        <span aria-hidden="true" style="width: 44px; height: 5px; border-radius: 3px; background: var(--line-2)" />
                    </div>
                    <Show when=yes!(head)>
                        <div style="flex: none; min-height: 48px; box-sizing: border-box; padding: 0 8px 4px 20px; display: flex; align-items: center; gap: 8px">
                            <h2 style="margin: 0; flex: 1; min-width: 0; font-size: 22px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.15">
                                <span>{txt!(title)}</span>
                            </h2>
                            <IconButton icon="x" label=t!("Đóng") kind="plain" size=44.0 glyph=22.0 w=2.8 on_press=on_close />
                        </div>
                    </Show>
                    <div data-scroll style=css!("flex: 1; min-height: 0; overflow: auto; overscroll-behavior: contain; scrollbar-width: none; box-sizing: border-box; padding: {}", pad)>
                        {children()}
                    </div>
                </section>
            </div>
        </div>
    }
}
