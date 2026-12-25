//! Từ PomoMini.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn PomoMini(
    #[prop(into, default = "work".into())] mode: Signal<&'static str>, // ["idle","work","rest"]
    #[prop(into, default = true.into())] on: Signal<bool>,
    #[prop(into, default = "18:42".into())] clock: Signal<String>,
    #[prop(into, default = 25.0.into())] value: Signal<f64>,
    #[prop(into, default = "Vẽ 3 phương án màn chọn góc ngồi".into())] task: Signal<String>,
    /// Đang mở bảng chọn việc, và bảng tùy chọn.
    #[prop(into, optional)] picking: Signal<bool>,
    #[prop(into, optional)] more: Signal<bool>,
    #[prop(into, optional)] on_play: On,
    #[prop(into, optional)] on_task: On,
    #[prop(into, optional)] on_more: On,
    #[prop(into, optional)] on_pin: On,
    #[prop(into, optional)] on_grab: On<ev::PointerEvent>,
    /// Phần mở ra bên dưới: độ dài, bảng chọn việc, câu hỏi lúc nghỉ.
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let hue = calc(move || if mode.get() == "rest" { "mint" } else { "pink" });
    let off = calc(move || !on.get());
    let act = calc(move || if on.get() { t!("Tạm dừng") } else { t!("Chạy") });
    let say = calc(move || t!("Còn {}", clock.get()));
    let rest = calc(move || mode.get() == "rest");
    let is_work = calc(move || !rest.get());
    let more_kind = calc(move || if more.get() { "box" } else { "plain" });
    view! {
        <div>
            <div data-widget=t!("Đồng hồ Pomodoro") data-clock data-hue=at!(hue) style="width: 100%; box-sizing: border-box; padding: 9px 8px 8px 10px; background: var(--halo); border: 2px solid var(--light); border-bottom: 6px solid var(--light); border-radius: 26px">
                <div on:pointerdown=fire!(on_grab) title=t!("Kéo để dời chỗ") style="margin: -9px -8px -8px -10px; padding: 9px 8px 8px 10px; display: flex; align-items: center; gap: 12px; cursor: grab; touch-action: none">
                    <Ring value=value size=66.0 w=12.0 hue=hue say=say>
                        <button type="button" on:click=fire!(on_play) aria-label=at!(act) style="width: 42px; height: 42px; padding: 0; border: 0; border-radius: 50%; background: transparent; display: flex; align-items: center; justify-content: center; cursor: pointer">
                            <Show when=yes!(on)>
                                <Icon icon="pause" size=22.0 fill="var(--tink)" stroke="var(--tink)" w=2.4 />
                            </Show>
                            <Show when=yes!(off)>
                                <Icon icon="play" size=22.0 fill="var(--tink)" stroke="var(--tink)" w=2.4 />
                            </Show>
                        </button>
                    </Ring>
                    <div style="flex: 1; min-width: 0">
                        <div aria-live="off" style="font-size: 30px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.15; line-height: 1; color: var(--ink); font-variant-numeric: tabular-nums">
                            <span>{txt!(clock)}</span>
                        </div>
                        <Show when=yes!(rest)>
                            <div style="margin-top: 3px; font: 800 14px/1.3 Nunito, sans-serif; color: var(--ink-2); white-space: nowrap; overflow: hidden; text-overflow: ellipsis">
                                <span>{txt!(task)}</span>
                            </div>
                        </Show>
                        <Show when=yes!(is_work)>
                            <button type="button" on:click=fire!(on_task) aria-expanded=at!(picking) aria-label=move || t!("Đổi task, đang chọn {}", task.get()) title=at!(task) style="max-width: 100%; margin-top: 1px; padding: 2px 0; border: 0; background: transparent; display: flex; align-items: center; gap: 3px; font: 800 14px/1.3 Nunito, sans-serif; color: var(--ink-2); text-align: left; cursor: pointer">
                                <span style="min-width: 0; white-space: nowrap; overflow: hidden; text-overflow: ellipsis">
                                    <span>{txt!(task)}</span>
                                </span>
                                <Icon icon="chevron-down" size=15.0 fill="none" stroke="var(--ink-2)" w=3.0 />
                            </button>
                        </Show>
                    </div>
                    <div style="flex: none; display: flex">
                        <IconButton icon="sliders-horizontal" label=t!("Giờ nghỉ và chuông") kind=more_kind on=more size=34.0 glyph=17.0 on_press=on_more />
                        <IconButton icon="x" label=t!("Bỏ ghim đồng hồ") kind="plain" size=34.0 glyph=16.0 w=3.0 on_press=on_pin />
                    </div>
                </div>
                {children.map(|c| c())}
            </div>
        </div>
    }
}
