//! Từ PomoWidget.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn PomoWidget(
    #[prop(into, default = "idle".into())] mode: Signal<&'static str>, // ["idle","work","rest"]
    #[prop(into, optional)] on: Signal<bool>,
    #[prop(into, default = "25:00".into())] clock: Signal<String>,
    #[prop(into, optional)] value: Signal<f64>,
    #[prop(into, default = "Vẽ 3 phương án màn chọn góc ngồi".into())] task: Signal<String>,
    #[prop(into, default = "lượt 1/4".into())] round: Signal<String>,
    /// Trò chơi đang mở, hoặc đang tắt trong Cài đặt: không mời chơi nữa.
    #[prop(into, optional)] gaming: Signal<bool>,
    #[prop(into, optional)] float: Signal<bool>,
    #[prop(into, optional)] pinned: Signal<bool>,
    /// Đang mở bảng chọn việc, và bảng tùy chọn.
    #[prop(into, optional)] picking: Signal<bool>,
    #[prop(into, optional)] more: Signal<bool>,
    #[prop(into, optional)] on_play: On,
    #[prop(into, optional)] on_rest: On,
    #[prop(into, optional)] on_work: On,
    #[prop(into, optional)] on_task: On,
    #[prop(into, optional)] on_more: On,
    #[prop(into, optional)] on_game: On,
    #[prop(into, optional)] on_pin: On,
    #[prop(into, optional)] on_grab: On<ev::PointerEvent>,
    #[prop(into, optional)] on_open: On,
    #[prop(into, optional)] phone: Signal<bool>,
    /// Phần mở ra bên dưới: độ dài, bảng chọn việc, câu hỏi lúc nghỉ.
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let hue = calc(move || if mode.get() == "rest" { "mint" } else { "pink" });
    let is_work = calc(move || mode.get() != "rest");
    let idle = calc(move || mode.get() == "idle");
    let work = calc(move || mode.get() == "work");
    let rest = calc(move || mode.get() == "rest");
    let status = calc(move || match mode.get() {
        "rest" => t!("Nghỉ tay một chút"),
        "idle" => t!("Sẽ làm"),
        _ if on.get() => t!("Đang làm"),
        _ => t!("Tạm dừng"),
    });
    let desk = calc(move || !phone.get());
    let act = calc(move || if on.get() { t!("Tạm dừng") } else { t!("Chạy") });
    let face = calc(move || if on.get() { "pause" } else { "play" }.to_owned());
    let can_play = calc(move || rest.get() && !gaming.get() && desk.get());
    let say = calc(move || t!("Còn {}", clock.get()));
    // "180:00" dài hơn một chữ số nên phải nhỏ lại mới lọt trong vòng.
    let big = calc(move || if clock.with(String::len) > 5 { 20 } else { 25 });
    let more_kind = calc(move || if more.get() { "box" } else { "plain" });
    view! {
        <div data-clock>
            <WidgetBox title="Pomodoro" icon="timer" hue=hue tone="color" note=round float=float pinned=pinned phone=phone on_open=on_open on_pin=on_pin on_grab=on_grab>
                <Show when=yes!(phone)>
                    <div style="display: flex; align-items: center; gap: 8px">
                        <Ring value=value size=68.0 w=12.0 hue=hue say=say>
                            <button type="button" on:click=fire!(on_play) aria-label=at!(act) style="width: 48px; height: 48px; padding: 0; border: 0; border-radius: 50%; background: transparent; display: flex; align-items: center; justify-content: center; cursor: pointer">
                                <Icon icon=face size=23.0 fill="var(--tink)" stroke="var(--tink)" w=2.4 />
                            </button>
                        </Ring>
                        <span aria-live="off" style="font-size: 28px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1; color: var(--ink); font-variant-numeric: tabular-nums">
                            <span>{txt!(clock)}</span>
                        </span>
                    </div>
                    <button type="button" on:click=fire!(on_open) style="width: 100%; min-height: 40px; margin: 4px 0 -4px; padding: 0; border: 0; background: transparent; text-align: left; font: 800 14px/1.3 Nunito, sans-serif; color: var(--ink-2); cursor: pointer">
                        <span style="display: -webkit-box; -webkit-line-clamp: 2; -webkit-box-orient: vertical; overflow: hidden">
                            <span>{txt!(task)}</span>
                        </span>
                    </button>
                </Show>
                <Show when=yes!(desk)>
                    <div style="display: flex; align-items: center; gap: 14px">
                        <Ring value=value size=104.0 w=11.0 hue=hue say=say>
                            <span aria-hidden="true" style=css!("font-size: {}px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.15; color: var(--ink); font-variant-numeric: tabular-nums", big)>
                                <span>{txt!(clock)}</span>
                            </span>
                        </Ring>
                        <div style="flex: 1; min-width: 0; display: flex; flex-direction: column; gap: 10px">
                            <div>
                                <div style="min-height: 30px; display: flex; align-items: center; font: 800 14px/1.3 Nunito, sans-serif; color: var(--ink-2)">
                                    <span style="flex: 1">
                                        <span>{txt!(status)}</span>
                                    </span>
                                    <IconButton icon="sliders-horizontal" label=t!("Giờ nghỉ và chuông") kind=more_kind on=more size=34.0 glyph=17.0 on_press=on_more />
                                </div>
                                <Show when=yes!(is_work)>
                                    <button type="button" on:click=fire!(on_task) aria-expanded=at!(picking) aria-label=move || t!("Đổi task, đang chọn {}", task.get()) style="width: 100%; min-height: 34px; padding: 0; border: 0; background: transparent; display: flex; align-items: center; gap: 4px; color: var(--ink); text-align: left; cursor: pointer">
                                        <span style="flex: 1; min-width: 0; font: 800 15px/1.25 Nunito, sans-serif; color: var(--ink); display: -webkit-box; -webkit-line-clamp: 2; -webkit-box-orient: vertical; overflow: hidden">
                                            <span>{txt!(task)}</span>
                                        </span>
                                        <Icon icon="chevron-down" size=17.0 fill="none" stroke="var(--ink-2)" w=3.0 />
                                    </button>
                                </Show>
                            </div>
                            <div style="display: flex; align-items: center; gap: 6px">
                                <Show when=yes!(idle)>
                                    <Button label=t!("Bắt đầu") kind="color" hue="pink" icon="play" on_press=on_play />
                                </Show>
                                <Show when=yes!(work)>
                                    <PlayButton on=on hue="pink" size=46.0 on_press=on_play />
                                    <Button label=t!("Nghỉ luôn") kind="soft" on_press=on_rest />
                                </Show>
                                <Show when=yes!(rest)>
                                    <Button label=t!("Làm tiếp") kind="color" hue="mint" icon="play" on_press=on_work />
                                </Show>
                            </div>
                        </div>
                    </div>
                </Show>
                {children.map(|c| c())}
                <Show when=yes!(can_play)>
                    <button type="button" on:click=fire!(on_game) style="width: 100%; min-height: 48px; margin-top: 12px; padding: 0 12px 0 10px; box-sizing: border-box; background: var(--paper); border: 2px solid var(--light); border-bottom: 5px solid var(--light); border-radius: 14px; display: flex; align-items: center; gap: 10px; font: 800 15px/1.3 Nunito, sans-serif; color: var(--ink); cursor: pointer">
                        <Zet size=28.0 hands=false />
                        <span style="flex: 1; text-align: left">
                            {t!("Chơi Zét nhảy")}
                        </span>
                        <Icon icon="chevron-right" size=18.0 fill="none" stroke="var(--ink-2)" w=3.0 />
                    </button>
                </Show>
            </WidgetBox>
        </div>
    }
}
