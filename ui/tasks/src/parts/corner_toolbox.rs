//! Từ CornerToolbox.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn CornerToolbox(
    #[prop(into, optional)] compact: Signal<bool>,
    #[prop(into, optional)] open: Signal<bool>,
    #[prop(into, default = "idle".into())] mood: Signal<&'static str>, // ["idle","jump-a","jump-b","wave","think","dance"]
    #[prop(into, optional)] on_zet: On,
    #[prop(into, optional)] on_media: On<ev::PointerEvent>,
    #[prop(into, optional)] on_task: On<ev::PointerEvent>,
    #[prop(into, optional)] on_note: On<ev::PointerEvent>,
    #[prop(into, optional)] on_media_tap: On,
    #[prop(into, optional)] on_task_tap: On,
    #[prop(into, optional)] on_note_tap: On,
    #[prop(into, optional)] phone: Signal<bool>,
) -> impl IntoView {
    let compact = calc(move || !phone.get() && compact.get());
    let full = calc(move || !compact.get() && !phone.get());
    let zet_label = calc(move || if open.get() { t!("Đóng Zét") } else { t!("Mở Zét") });
    view! {
        <div>
            <div>
                <Show when=yes!(full)>
                    <div style="position: relative; width: 250px; height: 250px; overflow: hidden; pointer-events: none">
                        <div style="position: absolute; right: -180px; bottom: -180px; width: 360px; height: 360px; box-sizing: border-box; border-radius: 50%; background: var(--sun); border: 3px solid #ffd21f" />
                        <div style="pointer-events: auto">
                            <div style="position: absolute; right: 142px; bottom: 14px; rotate: -16deg">
                                <DragTile label="Media" icon="image" hue="coral" on_grab=on_media on_press=on_media_tap />
                            </div>
                            <div style="position: absolute; right: 100px; bottom: 98px; rotate: -9deg">
                                <DragTile label="Task" icon="square-check" hue="mint" on_grab=on_task on_press=on_task_tap />
                            </div>
                            <div style="position: absolute; right: 14px; bottom: 142px; rotate: -3deg">
                                <DragTile label=t!("Ghi chú") icon="sticky-note" hue="grape" on_grab=on_note on_press=on_note_tap />
                            </div>
                            <button type="button" on:click=fire!(on_zet) aria-label=at!(zet_label) aria-expanded=at!(open) style="position: absolute; right: 6px; bottom: 6px; width: 104px; height: 104px; padding: 0; background: transparent; border: 0; cursor: pointer">
                                <Zet size=102.0 mood=mood />
                            </button>
                        </div>
                    </div>
                </Show>
                <Show when=yes!(compact)>
                    <div style="position: relative; width: 124px; height: 124px; overflow: hidden; pointer-events: none">
                        <div style="position: absolute; right: -90px; bottom: -90px; width: 200px; height: 200px; box-sizing: border-box; border-radius: 50%; background: var(--sun); border: 3px solid #ffd21f" />
                        <button type="button" on:click=fire!(on_zet) aria-label=at!(zet_label) aria-expanded=at!(open) style="position: absolute; right: 6px; bottom: 6px; width: 72px; height: 72px; padding: 0; background: transparent; border: 0; cursor: pointer; pointer-events: auto">
                            <Zet size=70.0 mood=mood />
                        </button>
                    </div>
                </Show>
                <Show when=yes!(phone)>
                    <div style="position: relative; width: 92px; height: 92px; overflow: hidden; pointer-events: none">
                        <div style="position: absolute; right: -76px; bottom: -76px; width: 164px; height: 164px; box-sizing: border-box; border-radius: 50%; background: var(--sun); border: 3px solid #ffd21f" />
                        <button type="button" on:click=fire!(on_zet) aria-label=at!(zet_label) aria-expanded=at!(open) style="position: absolute; right: 5px; bottom: 5px; width: 64px; height: 64px; padding: 0; background: transparent; border: 0; cursor: pointer; pointer-events: auto">
                            <Zet size=60.0 mood=mood />
                        </button>
                    </div>
                </Show>
            </div>
        </div>
    }
}
