//! Từ NotePin.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn NotePin(
    #[prop(into, default = "n1".into())] id: Signal<Id>,
    #[prop(into, default = "Hỏi quán: có ổ điện ở bàn cửa sổ không?".into())] text: Signal<String>,
    #[prop(into, default = "yellow".into())] hue: Signal<&'static str>, // ["yellow","sky","coral","grape","mint","pink"]
    #[prop(into, default = 206.0.into())] width: Signal<f64>,
    #[prop(into, default = 156.0.into())] height: Signal<f64>,
    /// Đã được kéo đổi cỡ: tờ giấy đúng `width` x `height`, xem `Sticky`.
    #[prop(into, optional)] fixed: Signal<bool>,
    #[prop(into, optional)] tilt: Signal<f64>,
    #[prop(into, optional)] place: Signal<String>,
    #[prop(into, optional)] done: Signal<bool>,
    #[prop(into, default = 18.0.into())] font: Signal<f64>,
    #[prop(into, optional)] picked: Signal<bool>,
    /// Thanh công cụ nằm dưới ghi chú, khi phía trên không còn chỗ.
    #[prop(into, optional)] under: Signal<bool>,
    /// Thanh công cụ thẳng mép phải ghi chú, khi bên phải không còn chỗ.
    #[prop(into, optional)] back: Signal<bool>,
    /// Thanh công cụ nằm dưới thì đỉnh của nó không thấp hơn mức này, tính từ đỉnh ghi chú.
    #[prop(into, default = 9999.0.into())] low: Signal<f64>,
    /// Có núm ở góc dưới phải để kéo đổi cỡ. Rê chuột vào tờ giấy thì núm mới hiện, luật ở `bz.css`.
    #[prop(into, optional)] can_size: Signal<bool>,
    #[prop(into, optional)] on_pick: On<ev::PointerEvent>,
    #[prop(into, optional)] on_hue: On<&'static str>,
    #[prop(into, optional)] on_make: On,
    #[prop(into, optional)] on_stow: On,
    #[prop(into, optional)] on_tick: On,
    #[prop(into, optional)] on_text: On<String>,
    #[prop(into, optional)] on_grab: On<ev::PointerEvent>,
    #[prop(into, optional)] on_size: On<ev::PointerEvent>,
    #[prop(into, optional)] on_remove: On,
    #[prop(into, optional)] input_ref: NodeRef<html::Textarea>,
) -> impl IntoView {
    let can_task = calc(move || place.with(String::is_empty));
    let bar = calc(move || {
        let side = if back.get() { "right" } else { "left" };
        if under.get() { format!("{side}: 0; top: min(100% + 16px, {}px)", low.get()) } else { format!("{side}: 0; bottom: calc(100% + 12px)") }
    });
    let point = calc(move || if under.get() { "up" } else { "down" });
    let tip = calc(move || if back.get() { "right: 60px" } else { "left: 60px" }.to_owned());
    view! {
        <div>
            <div data-note=at!(id) style=css!("position: relative; width: {}px", width)>
                <Show when=yes!(picked)>
                    <div class="hit" style=css!("position: absolute; {}; z-index: 2; animation: bz-rise .16s ease", bar)>
                        <FloatBar label=t!("Ghi chú đang chọn") point=point tip=tip>
                            <ColorPick hue=hue on_pick=on_hue />
                            <BarLine />
                            <Show when=yes!(can_task)>
                                <Button label=t!("Thành task") icon="square-check" on_press=on_make />
                            </Show>
                            <IconButton icon="panel-left" label=t!("Cất vào thanh widget") kind="plain" size=42.0 glyph=20.0 on_press=on_stow />
                        </FloatBar>
                    </div>
                </Show>
                <div on:pointerdown=fire!(on_pick)>
                    <Sticky text=text hue=hue width=width height=height fixed=fixed tilt=tilt font=font place=place done=done on_tick=on_tick input_ref=input_ref on_text=on_text on_grab=on_grab on_remove=on_remove />
                </div>
                <Show when=yes!(can_size)>
                    <div style=css!("position: absolute; inset: 0; transform: rotate({}deg); pointer-events: none", tilt)>
                        <div data-size title=t!("Kéo để đổi cỡ") on:pointerdown=fire!(on_size) style="position: absolute; right: 0; bottom: 0; width: 28px; height: 28px; display: flex; align-items: center; justify-content: center; cursor: nwse-resize; pointer-events: auto; touch-action: none">
                            <span style="width: 16px; height: 16px; box-sizing: border-box; background: var(--paper); border: 3px solid var(--blue); border-radius: 5px" />
                        </div>
                    </div>
                </Show>
            </div>
        </div>
    }
}
