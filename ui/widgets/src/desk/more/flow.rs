//! D7. Đếm xuôi: làm tới lúc nào muốn nghỉ thì nghỉ, làm càng lâu nghỉ càng dài. Cùng một lượt với đồng hồ Pomodoro.

use super::super::state::State;
use super::now::doing;
use super::{Brief, FrameTools, Pinned};
use crate::prelude::*;
use blitz_core::PomoKind;
use blitz_core::act::flow_rest;
use blitz_core::focus::{self, FLOW_STEP};
use blitz_core::time::MINUTE_MS;
use blitz_core::wire::WidgetKind;

const KIND: WidgetKind = WidgetKind::Flow;

/// Lượt đếm xuôi đang mở. Tính theo phút, nên mỗi giây trôi qua không vẽ lại gì.
#[derive(Clone, Copy, Default, PartialEq)]
struct Run {
    open: bool,
    /// Đang chạy, không phải tạm dừng.
    on: bool,
    minutes: i64,
    /// Nghỉ bây giờ thì được bao nhiêu phút.
    rest: u16,
}

#[component]
pub fn FlowPin() -> impl IntoView {
    let s = State::here();
    let ahead = doing(s);
    let run = s.app.memo(move |d, _| {
        s.second.track();
        let Some(p) = focus::round(d).filter(|p| p.kind == PomoKind::Flow) else { return Run::default() };
        let worked = p.worked(s.app.now().now);
        Run { open: true, on: p.ends.is_some(), minutes: worked / MINUTE_MS, rest: flow_rest(worked) }
    });
    // Vừa bấm "Nghỉ tay", đang hỏi lại. Lượt này khép thì câu hỏi cũng thôi.
    let asking = RwSignal::new(false);
    Effect::new(move |_| {
        if !run.with(|r| r.open) {
            asking.set(false);
        }
    });

    let open = calc(move || run.with(|r| r.open));
    let asks = calc(move || open.get() && asking.get());
    let counts = calc(move || open.get() && !asking.get());
    let still = calc(move || !open.get());
    let on = calc(move || run.with(|r| r.on));
    let minutes = calc(move || run.with(|r| r.minutes));
    let state = calc(move || if on.get() { t!("phút, đang vào guồng") } else { t!("phút, đang tạm dừng") });
    let cells = calc(move || focus::steps(minutes.get()));
    let say = calc(move || t!("Đã làm {}", focus::spent(minutes.get())));
    let rest = calc(move || t!("Nghỉ {} phút nhé", run.with(|r| r.rest)));
    let worked = calc(move || t!("Bạn vừa làm liền {}", focus::spent(minutes.get())));
    let task = s.app.memo(move |d, _| ahead.get().and_then(|id| d.tasks.get(&id).map(|t| t.title.clone())).unwrap_or_default());
    let brief = calc(move || {
        let r = run.get();
        if !r.open {
            return Brief { text: KIND.label().into(), ..Brief::of(KIND) };
        }
        Brief {
            icon: if r.on { "timer" } else { "pause" },
            value: focus::spent(r.minutes),
            short: r.minutes.to_string(),
            ring: Some((r.minutes % FLOW_STEP * 100 / FLOW_STEP) as f64),
            ..Brief::of(KIND)
        }
    });

    let start = move |_: ev::MouseEvent| s.app.send(Action::FlowStart { task: ahead.get_untracked() });
    let pause_icon = calc(move || if on.get() { "pause" } else { "play" }.to_owned());
    let pause_label = calc(move || if on.get() { t!("Tạm dừng") } else { t!("Làm tiếp") }.to_owned());
    let take = move |_: ev::MouseEvent| {
        asking.set(false);
        s.next_round();
    };
    let head = s.head(KIND);
    let grab = head.grab;
    let boxed = calc(move || !asks.get());
    view! {
        <Pinned kind=KIND brief=brief>
            <Show when=yes!(boxed)>
                <WidgetBox title=KIND.label() icon="timer" hue="mint" float=head.float pinned=head.pinned on_fold=head.fold on_pin=head.off on_grab=head.grab>
                    <Show when=yes!(counts)>
                        <div style="display: flex; align-items: baseline; gap: 8px">
                            <span style="font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; font-size: 46px; line-height: 1; color: var(--ink); font-variant-numeric: tabular-nums">
                                <span>{txt!(minutes)}</span>
                            </span>
                            <span style="font: 800 16px/20px Nunito, sans-serif; color: var(--ink-2)">
                                <span>{txt!(state)}</span>
                            </span>
                        </div>
                        <div role="img" aria-label=at!(say) style="margin-top: 11px; display: grid; grid-template-columns: repeat(6, 1fr); gap: 6px">
                            <Each list=cells key=|i, _| i let:part>
                                <span style=move || format!("display: block; height: 26px; box-sizing: border-box; border: 2px solid var({}); border-radius: 8px; overflow: hidden; background: var(--soft)", if part.get() > 0.0 { "--edge" } else { "--line" })>
                                    <span style=css!("display: block; width: {}%; height: 100%; background: var(--face); transition: width .6s ease", part) />
                                </span>
                            </Each>
                        </div>
                        <div style="margin-top: 7px; font: 800 14px/20px Nunito, sans-serif; color: var(--ink-3)">
                            <span>{t!("Mỗi ô là 10 phút, không giới hạn")}</span>
                        </div>
                        <div style="margin-top: 11px; display: flex; flex-wrap: wrap; gap: 8px">
                            <Button label=t!("Nghỉ tay") kind="color" icon="coffee" hue="mint" on_press=move |_: ev::MouseEvent| asking.set(true) />
                            <Button label=pause_label kind="soft" icon=pause_icon on_press=move |_: ev::MouseEvent| s.play() />
                        </div>
                    </Show>
                    <Show when=yes!(still)>
                        <div style="font: 800 15px/20px Nunito, sans-serif; color: var(--ink-2)">
                            <span>{t!("Làm tới lúc nào muốn nghỉ thì nghỉ.")}</span>
                        </div>
                        <Show when=yes!(task)>
                            <div style="margin-top: 3px; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; font: 800 14px/20px Nunito, sans-serif; color: var(--ink-3)">
                                <span>{txt!(task)}</span>
                            </div>
                        </Show>
                        <div style="margin-top: 11px">
                            <Button label=t!("Bắt đầu") kind="color" icon="play" hue="mint" on_press=start />
                        </div>
                    </Show>
                </WidgetBox>
            </Show>
            <Show when=yes!(asks)>
                <section data-widget=KIND.label() data-hue="mint" on:pointerdown=fire!(grab) style="width: 100%; box-sizing: border-box; padding: 12px 8px 14px 16px; background: var(--halo); border: 2px solid var(--light); border-bottom: 6px solid var(--light); border-radius: 22px; cursor: grab; touch-action: none; animation: bz-rise .2s ease">
                    <div style="display: flex; align-items: center; gap: 12px">
                        <span style="flex: none; width: 58px; height: 58px; border-radius: 18px; background: var(--paper); display: flex; align-items: center; justify-content: center">
                            <Icon icon="coffee" size=34.0 fill="var(--fill)" stroke="var(--tink)" w=2.0 />
                        </span>
                        <div style="flex: 1; min-width: 0">
                            <div style="font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; font-size: 22px; line-height: 1.15; color: var(--ink)">
                                <span>{txt!(rest)}</span>
                            </div>
                            <div style="margin-top: 2px; font: 800 14px/20px Nunito, sans-serif; color: var(--tink)">
                                <span>{txt!(worked)}</span>
                            </div>
                        </div>
                        <span style="align-self: flex-start">
                            <FrameTools kind=KIND />
                        </span>
                    </div>
                    <div style="margin-top: 14px; display: flex; gap: 6px">
                        <Button label=t!("Nghỉ") kind="primary" on_press=take />
                        <Button label=t!("Làm tiếp") kind="plain" on_press=move |_: ev::MouseEvent| asking.set(false) />
                    </div>
                </section>
            </Show>
        </Pinned>
    }
}
