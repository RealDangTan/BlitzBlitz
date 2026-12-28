//! Từ NoteBar.dc.html của bản vẽ.
use crate::prelude::*;
use crate::screen::keys::DEL;
use blitz_core::paint::Paint;

#[component]
pub fn NoteBar(
    #[prop(into, default = "yellow".into())] hue: Signal<&'static str>, // ["gray","yellow","sky","coral","grape","mint","pink"]
    #[prop(into, default = true.into())] color: Signal<bool>,
    #[prop(into, optional)] inks: Signal<bool>,
    #[prop(into, default = "#23284a".into())] ink: Signal<String>,
    #[prop(into, optional)] on_ink: On<String>,
    #[prop(into, optional)] picking: Signal<bool>,
    #[prop(into, default = "make".into())] task: Signal<&'static str>, // ["none","make","open"]
    #[prop(into, default = "Inbox".into())] place: Signal<String>,
    /// Icon và màu của nơi đó.
    #[prop(into, default = "inbox".into())]
    place_icon: Signal<String>,
    #[prop(into, default = "sky".into())] place_hue: Signal<&'static str>, // ["yellow","sky","coral","grape","mint","pink"]
    #[prop(into, default = "down".into())] point: Signal<&'static str>, // ["none","down","up"]
    #[prop(into, default = "left: 260px".into())] tip: Signal<String>,
    #[prop(into, optional)] on_color: On,
    #[prop(into, optional)] on_hue: On<&'static str>,
    /// Màu tự chọn đang dùng. Khi đó `hue` là `own`.
    #[prop(into, optional)] own: Signal<String>,
    #[prop(into, optional)] on_own: On<String>,
    #[prop(into, optional)] on_make: On,
    #[prop(into, optional)] on_open: On,
    #[prop(into, optional)] on_remove: On,
    #[prop(into, optional)] phone: Signal<bool>,
    #[prop(into, default = 372.0.into())] wide: Signal<f64>,
    #[prop(into, optional)] on_more: On,
    /// Món này có bảng "Kiểu", và bảng đó đang mở.
    #[prop(into, optional)] styles: Signal<bool>,
    #[prop(into, optional)] styling: Signal<bool>,
    #[prop(into, optional)] on_style: On,
    /// Món này là ảnh cắt được, và đang ở chế độ cắt.
    #[prop(into, optional)] crops: Signal<bool>,
    #[prop(into, optional)] cropping: Signal<bool>,
    #[prop(into, optional)] on_crop: On,
) -> impl IntoView {
    let desk = calc(move || !phone.get());
    // Điện thoại không đủ chỗ cho cả hàng màu lẫn nút Kiểu. Màu cũng nằm trong bảng Kiểu, nên chỉ còn nút đó.
    let short = calc(move || phone.get() && styles.get() && task.get() == "none");
    let hues = calc(move || color.get() && !short.get());
    let pens = calc(move || inks.get() && !short.get());
    let paint = calc(move || hues.get() || pens.get());
    let make = calc(move || task.get() == "make");
    let open = calc(move || task.get() == "open");
    let two_rows = calc(move || task.get() != "none" && paint.get());
    let solo_open = calc(move || open.get() && !paint.get());
    let span = calc(move || match (paint.get(), wide.get()) {
        (false, _) => 0.0,
        (_, w) if w > 0.0 => w.min(372.0),
        _ => 372.0,
    });
    let tones = calc(move || own.with(|c| Paint::read(c)).map(|p| format!("{}; ", p.css())).unwrap_or_default());
    let dot = calc(move || color.get() && !picking.get());
    let crop = move || {
        let label = calc(move || if cropping.get() { t!("Xong") } else { t!("Cắt ảnh") }.to_owned());
        let icon = calc(move || if cropping.get() { "check" } else { "crop" }.to_owned());
        let kind = calc(move || if cropping.get() { "primary" } else { "soft" });
        view! {
            <Show when=yes!(crops)>
                <Button label=label icon=icon kind=kind on_press=on_crop />
                <BarLine />
            </Show>
        }
    };
    view! {
        <div>
            <Show when=yes!(phone)>
                <FloatBar label=t!("Món đang chọn") phone=true wide=span>
                    <Show when=yes!(two_rows)>
                        <div style="display: flex; align-items: center; gap: 2px">
                            <Show when=yes!(make)>
                                <Button label=t!("Thành task") icon="square-check" on_press=on_make />
                                <span data-hue=at!(place_hue) style="flex: 1 1 auto; min-width: 0; display: flex; align-items: center; gap: 5px; padding: 0 2px 0 8px; color: var(--ink-2); font-size: 15px; font-weight: 800; white-space: nowrap">
                                    <Icon icon=place_icon size=18.0 fill="var(--fill)" stroke="var(--tink)" w=2.2 />
                                    <span style="min-width: 0; overflow: hidden; text-overflow: ellipsis">
                                        {t!("vào ")}
                                        <span>{txt!(place)}</span>
                                    </span>
                                </span>
                            </Show>
                            <Show when=yes!(open)>
                                <Button label=t!("Mở task") kind="soft" icon="link" on_press=on_open />
                                <span data-hue=at!(place_hue) style="flex: 1 1 auto; min-width: 0; display: flex; align-items: center; gap: 5px; padding: 0 2px 0 8px; color: var(--ink-2); font-size: 15px; font-weight: 800; white-space: nowrap">
                                    <Icon icon=place_icon size=18.0 fill="var(--fill)" stroke="var(--tink)" w=2.2 />
                                    <span style="min-width: 0; overflow: hidden; text-overflow: ellipsis">
                                        {t!("trong ")}
                                        <span>{txt!(place)}</span>
                                    </span>
                                </span>
                            </Show>
                        </div>
                    </Show>
                    <div style="display: flex; align-items: center; gap: 2px">
                        <Show when=yes!(solo_open)>
                            <Button label=t!("Mở task") kind="soft" icon="link" on_press=on_open />
                            <BarLine />
                        </Show>
                        <Show when=yes!(short)>
                            <Button label=t!("Kiểu") kind="soft" icon="palette" on_press=on_style />
                            <BarLine />
                        </Show>
                        {crop()}
                        <Show when=yes!(hues)>
                            <span style="flex: 1; min-width: 0; padding: 0 4px">
                                <ColorPick phone=true hue=hue on_pick=on_hue own=own on_own=on_own />
                            </span>
                        </Show>
                        <Show when=yes!(pens)>
                            <span style="flex: 1; min-width: 0">
                                <InkRow phone=true ink=ink on_pick=on_ink />
                            </span>
                        </Show>
                        <IconButton icon="trash-2" label=t!("Xóa") kind="plain" size=42.0 glyph=21.0 on_press=on_remove />
                        <IconButton icon="ellipsis" label=t!("Tùy chọn khác") kind="plain" size=42.0 glyph=22.0 on_press=on_more />
                    </div>
                </FloatBar>
            </Show>
            <Show when=yes!(desk)>
                <FloatBar label=t!("Món đang chọn") point=point tip=tip>
                    <Show when=yes!(dot)>
                        <button type="button" data-hue=at!(hue) on:click=fire!(on_color) aria-label=t!("Đổi màu") title=t!("Đổi màu") style="flex: none; width: 42px; height: 42px; padding: 0; border: 0; background: transparent; display: flex; align-items: center; justify-content: center; cursor: pointer">
                            <span style=css!("{}width: 28px; height: 28px; box-sizing: border-box; border-radius: 50%; background: var(--face); border: 2px solid var(--edge); border-bottom-width: 4px", tones) />
                        </button>
                        <BarLine />
                    </Show>
                    <Show when=yes!(picking)>
                        <span style="padding: 0 4px">
                            <ColorPick hue=hue on_pick=on_hue own=own on_own=on_own />
                        </span>
                        <BarLine />
                    </Show>
                    <Show when=yes!(inks)>
                        <InkRow ink=ink on_pick=on_ink />
                        <BarLine />
                    </Show>
                    <Show when=yes!(make)>
                        <Button label=t!("Thành task") icon="square-check" on_press=on_make />
                        <span data-hue=at!(place_hue) style="display: flex; align-items: center; gap: 6px; padding: 0 6px 0 8px; color: var(--ink-2); font-size: 15px; font-weight: 800; white-space: nowrap">
                            <Icon icon=place_icon size=18.0 fill="var(--fill)" stroke="var(--tink)" w=2.2 />
                            <span>
                                {t!("vào ")}
                                <span>{txt!(place)}</span>
                            </span>
                        </span>
                        <BarLine />
                    </Show>
                    <Show when=yes!(open)>
                        <Button label=t!("Mở task") kind="soft" icon="link" on_press=on_open />
                        <BarLine />
                    </Show>
                    {crop()}
                    <Show when=yes!(styles)>
                        <OptButton art="style" label=t!("Kiểu") on=styling on_press=on_style />
                    </Show>
                    <IconButton icon="trash-2" label=t!("Xóa") kind="plain" size=42.0 glyph=21.0 on_press={on_remove} {..} data-keys=DEL />
                </FloatBar>
            </Show>
        </div>
    }
}
