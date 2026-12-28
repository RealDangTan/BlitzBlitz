//! Từ ManyBar.dc.html của bản vẽ.
use crate::prelude::*;
use crate::screen::keys::{Cmd, DEL};

#[component]
pub fn ManyBar(
    #[prop(into, default = 5.0.into())] count: Signal<f64>,
    #[prop(into, default = 4.0.into())] notes: Signal<f64>,
    #[prop(into, default = "Company A".into())] place: Signal<String>,
    /// Như của `NoteBar`.
    #[prop(into, default = "folder".into())]
    place_icon: Signal<String>,
    #[prop(into, default = "grape".into())] place_hue: Signal<&'static str>, // ["yellow","sky","coral","grape","mint","pink"]
    #[prop(into, default = "down".into())] point: Signal<&'static str>, // ["none","down","up"]
    #[prop(into, default = "left: 300px".into())] tip: Signal<String>,
    #[prop(into, optional)] on_make: On,
    #[prop(into, optional)] on_gather: On,
    #[prop(into, optional)] on_tidy: On,
    #[prop(into, optional)] on_copy: On,
    #[prop(into, optional)] on_remove: On,
    #[prop(into, optional)] phone: Signal<bool>,
    #[prop(into, default = 392.0.into())] wide: Signal<f64>,
) -> impl IntoView {
    let desk = calc(move || !phone.get());
    let one = calc(move || count.get() < 2.0);
    let low_row = calc(move || !one.get());
    let tell = calc(move || wide.get() > 360.0 || count.get() != notes.get());
    let span = calc(move || match (one.get(), wide.get()) {
        (true, _) => 0.0,
        (_, w) if w > 0.0 => w.min(392.0),
        _ => 392.0,
    });
    let make = calc(move || notes.get() > 0.0);
    let no_make = calc(move || !make.get());
    let top_row = calc(move || make.get() && !one.get());
    let make_label = calc(move || if notes.get() > 1.0 { t!("Thành {} task", notes.get()) } else { t!("Thành task").to_owned() });
    view! {
        <div>
            <Show when=yes!(phone)>
                <FloatBar label=t!("Các món đang chọn") phone=true wide=span>
                    <Show when=yes!(one)>
                        <div style="min-height: 44px; padding: 0 10px; display: flex; align-items: center; gap: 10px; font-size: 15px; font-weight: 800">
                            <span style="white-space: nowrap">
                                {t!("1 món")}
                            </span>
                            <BarLine />
                            <span style="color: var(--ink-2)">
                                {t!("Chạm món khác để chọn thêm")}
                            </span>
                        </div>
                    </Show>
                    <Show when=yes!(top_row)>
                        <div style="display: flex; align-items: center; gap: 2px">
                            <Show when=yes!(tell)>
                                <span style="padding: 0 4px 0 5px; font-size: 15px; font-weight: 800; white-space: nowrap">
                                    <span>{txt!(count)}</span>
                                    {t!(" món")}
                                </span>
                            </Show>
                            <Button label=make_label icon="square-check" on_press=on_make />
                            <span data-hue=at!(place_hue) style="flex: 1 1 auto; min-width: 0; display: flex; align-items: center; gap: 5px; padding: 0 2px 0 8px; color: var(--ink-2); font-size: 15px; font-weight: 800; white-space: nowrap">
                                <Icon icon=place_icon size=18.0 fill="var(--fill)" stroke="var(--tink)" w=2.2 />
                                <span style="min-width: 0; overflow: hidden; text-overflow: ellipsis">
                                    {t!("vào ")}
                                    <span>{txt!(place)}</span>
                                </span>
                            </span>
                        </div>
                    </Show>
                    <Show when=yes!(low_row)>
                        <div style="display: flex; flex-wrap: wrap; align-items: center; gap: 2px">
                            <Show when=yes!(no_make)>
                                <span style="padding: 0 6px; font-size: 15px; font-weight: 800; white-space: nowrap">
                                    <span>{txt!(count)}</span>
                                    {t!(" món")}
                                </span>
                            </Show>
                            <Button label=t!("Gom vào khung") kind="soft" icon="group" on_press=on_gather />
                            <span style="margin-left: auto; display: flex">
                                <IconButton icon="layout-grid" label=t!("Xếp ngay ngắn") kind="plain" size=42.0 glyph=21.0 on_press=on_tidy />
                                <IconButton icon="copy" label=t!("Nhân đôi") kind="plain" size=42.0 glyph=21.0 on_press=on_copy />
                                <IconButton icon="trash-2" label=t!("Xóa") kind="plain" size=42.0 glyph=21.0 on_press=on_remove />
                            </span>
                        </div>
                    </Show>
                </FloatBar>
            </Show>
            <Show when=yes!(desk)>
                <FloatBar label=t!("Các món đang chọn") point=point tip=tip>
                    <span style="padding: 0 8px 0 10px; color: var(--ink); font-size: 15px; font-weight: 800; white-space: nowrap">
                        <span>{txt!(count)}</span>
                        {t!(" món")}
                    </span>
                    <BarLine />
                    <Show when=yes!(make)>
                        <Button label=make_label icon="square-check" on_press=on_make />
                        <span data-hue=at!(place_hue) style="display: flex; align-items: center; gap: 6px; padding: 0 6px 0 8px; color: var(--ink-2); font-size: 15px; font-weight: 800; white-space: nowrap">
                            <Icon icon=place_icon size=18.0 fill="var(--fill)" stroke="var(--tink)" w=2.2 />
                            <span>
                                {t!("vào ")}
                                <span>{txt!(place)}</span>
                            </span>
                        </span>
                        <BarLine />
                    </Show>
                    <Button label=t!("Gom vào khung") kind="soft" icon="group" on_press={on_gather} {..} data-keys=Cmd::Gather.keys() />
                    <IconButton icon="layout-grid" label=t!("Xếp ngay ngắn") kind="plain" size=42.0 glyph=21.0 on_press={on_tidy} {..} data-keys=Cmd::Tidy.keys() />
                    <IconButton icon="copy" label=t!("Nhân đôi") kind="plain" size=42.0 glyph=21.0 on_press={on_copy} {..} data-keys=Cmd::Double.keys() />
                    <IconButton icon="trash-2" label=t!("Xóa") kind="plain" size=42.0 glyph=21.0 on_press={on_remove} {..} data-keys=DEL />
                </FloatBar>
            </Show>
        </div>
    }
}
