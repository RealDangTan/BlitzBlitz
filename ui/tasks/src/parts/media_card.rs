//! Từ MediaCard.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn MediaCard(
    #[prop(into, default = "window".into())] art: Signal<String>, // ["","poster","demo","wire","tile","mountain","logo","sea","brain","plant","window","cup","pot","lamp","desk","sketch"]
    #[prop(into, default = "Góc ngồi cửa sổ".into())] label: Signal<String>,
    #[prop(into, default = "JPG".into())] kind: Signal<String>, // ["JPG","PNG","MP4","PDF","FIG","SVG","M4A","MD"]
    #[prop(into, default = "104px".into())] tall: Signal<String>,
    #[prop(into, optional)] lifted: Signal<bool>,
    #[prop(into, optional)] on_grab: On<ev::PointerEvent>,
    #[prop(into, optional)] on_remove: On,
    /// Bấm vào ảnh hoặc tên file.
    #[prop(into, optional)]
    on_open: On,
) -> impl IntoView {
    let has_pic = calc(move || !art.get().is_empty());
    let film = calc(move || Attach { kind: kind.get(), ..Attach::default() }.is_video());
    let is_video = calc(move || film.get() && art.get() != "demo");
    let can_remove = on_remove.is_set();
    let press = move |e: ev::MouseEvent| {
        if off_button(&e) {
            on_open.call(e);
        }
    };
    let aria = calc(move || t!("Bỏ {} khỏi board", label.get()));
    view! {
        <div>
            <div data-grab data-lift=at!(lifted) on:pointerdown=fire!(on_grab) on:click=press style="position: relative; width: 100%; box-sizing: border-box; background: var(--paper); border: 2px solid var(--line); border-bottom: 4px solid var(--line); border-radius: 14px; overflow: hidden; cursor: grab">
                <Show when=yes!(has_pic)>
                    <div style="position: relative; border-bottom: 2px solid var(--line)">
                        <Photo src=art height=tall video=film />
                        <Show when=yes!(is_video)>
                            <span aria-hidden="true" style="position: absolute; left: 50%; top: 50%; width: 46px; height: 46px; margin: -23px 0 0 -23px; border-radius: 50%; background: var(--paper); box-shadow: 0 4px 0 rgba(35, 40, 74, .28); display: flex; align-items: center; justify-content: center">
                                <Icon icon="play" size=22.0 fill="var(--ink)" stroke="var(--ink)" w=2.0 />
                            </span>
                        </Show>
                    </div>
                </Show>
                <div data-off style="min-height: 38px; padding: 0 2px 0 10px; display: flex; align-items: center; gap: 8px">
                    <FileTag kind=kind />
                    <span style="flex: 1; min-width: 0; font-size: 14px; font-weight: 800; overflow: hidden; text-overflow: ellipsis; white-space: nowrap">
                        <span>{txt!(label)}</span>
                    </span>
                    <Show when=move || can_remove>
                        <IconButton icon="x" label=aria kind="plain" size=34.0 glyph=15.0 w=3.0 on_press=on_remove />
                    </Show>
                </div>
            </div>
        </div>
    }
}
