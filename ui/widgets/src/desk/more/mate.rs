//! D20. Zét ngồi làm cùng: đang làm thì Zét cũng gõ máy, nghỉ thì Zét uống nước, xong một lượt thì Zét mừng.

use super::super::Feed;
use super::super::state::State;
use super::{Brief, PinTool, Pinned};
use crate::prelude::*;
use blitz_core::PomoKind;
use blitz_core::wire::WidgetKind;

const KIND: WidgetKind = WidgetKind::Mate;
/// Xong một lượt thì Zét mừng chừng này mili giây rồi mới đi nghỉ.
const CHEER: u64 = 6000;

/// Zét đang làm gì.
#[derive(Clone, Copy, PartialEq)]
enum Mate {
    Wait,
    Work,
    Rest,
    Cheer,
}

#[component]
pub fn MatePin() -> impl IntoView {
    let (s, f) = (State::here(), Feed::here());
    let head = s.head(KIND);
    let p = f.pomo;
    let cheer = RwSignal::new(false);
    Effect::new(move |was: Option<Option<u32>>| {
        let now = s.app.pomo.get();
        let turn = now.map(|(n, _)| n);
        // Lần đầu chỉ ghi nhớ: lượt hết trước khi widget này hiện thì đã mừng rồi.
        if was.is_some_and(|was| was != turn) && now.is_some_and(|(_, over)| over.is_work()) {
            cheer.set(true);
            s.later(head.timer("mate-cheer", "mate-cheer-bar"), CHEER, move || {
                cheer.try_set(false);
            });
        }
        turn
    });
    let flow = s.app.memo(|d, _| d.pomo_now().is_some_and(|p| p.kind == PomoKind::Flow));
    let mate = Memo::new(move |_| match p.with(|p| p.mode) {
        _ if cheer.get() => Mate::Cheer,
        "work" => Mate::Work,
        "rest" => Mate::Rest,
        _ => Mate::Wait,
    });

    let hue = calc(move || match mate.get() {
        Mate::Cheer => "yellow",
        Mate::Rest => "mint",
        Mate::Work | Mate::Wait => "grape",
    });
    let mood = calc(move || match mate.get() {
        Mate::Cheer => "happy",
        // Đang tạm dừng thì Zét cũng ngừng gõ.
        Mate::Work if p.with(|p| p.on) => "think",
        _ => "idle",
    });
    let hands = calc(move || mate.get() == Mate::Cheer);
    let top = calc(move || match mate.get() {
        Mate::Cheer => 40,
        Mate::Rest => 34,
        Mate::Work | Mate::Wait => 6,
    });
    let desk = calc(move || matches!(mate.get(), Mate::Work | Mate::Wait));
    let cup = calc(move || mate.get() == Mate::Rest);
    let text = calc(move || {
        let (on, minutes) = p.with(|p| (p.on, p.minutes));
        match mate.get() {
            Mate::Cheer => t!("Được một lượt!").to_owned(),
            Mate::Rest => t!("Nghỉ tay chút").to_owned(),
            Mate::Wait => t!("Zét đang chờ bạn").to_owned(),
            Mate::Work if !on => t!("Đang tạm dừng").to_owned(),
            Mate::Work if flow.get() => t!("Được {minutes} phút", minutes),
            Mate::Work => t!("Còn {minutes} phút", minutes),
        }
    });
    let waits = calc(move || mate.get() == Mate::Wait);
    let talks = calc(move || !waits.get());
    let brief = calc(move || {
        let (mode, value, minutes) = p.with(|p| (p.mode, p.value, p.minutes));
        let open = mode != "idle";
        Brief {
            hue: hue.get(),
            text: text.get(),
            short: if open { minutes.to_string() } else { String::new() },
            ring: open.then_some(value),
            bright: mate.get() == Mate::Cheer,
            ..Brief::of(KIND)
        }
    });

    let grab = head.grab;
    view! {
        <Pinned kind=KIND brief=brief>
            <section data-widget=KIND.label() data-hue=at!(hue) on:pointerdown=fire!(grab) style="position: relative; width: 100%; height: 212px; box-sizing: border-box; overflow: hidden; background: var(--halo); border: 2px solid var(--light); border-bottom-width: 6px; border-radius: 22px; cursor: grab; touch-action: none; transition: background .3s ease">
                <div style=css!("position: absolute; left: 50%; top: {}px; margin-left: -53px", top)>
                    <Zet size=106.0 mood=mood hands=hands />
                </div>
                <Show when=yes!(desk)>
                    <svg aria-hidden="true" width="138" height="68" viewBox="0 0 150 74" style="position: absolute; left: 50%; margin-left: -69px; bottom: 58px; display: block">
                        <rect x={"19"} y="3" width="112" height="66" rx="11" fill="#9399b5" />
                        <rect x={"19"} y="0" width="112" height="64" rx="11" fill="#dde1f0" />
                        <path d={"M80 18l-15 17h9l-4 14 15-18h-9z"} fill="#ffd21f" stroke="#e0a800" stroke-width="2" stroke-linejoin="round" />
                        <rect x={"4"} y="64" width="142" height="10" rx="5" fill="#b9c1da" />
                        <circle cx={"22"} cy="58" r="9" fill="#ffae00" />
                        <circle cx={"128"} cy="58" r="9" fill="#ffae00" />
                    </svg>
                </Show>
                <Show when=yes!(cup)>
                    <svg aria-hidden="true" width="66" height="66" viewBox="0 0 66 66" style="position: absolute; left: 50%; margin-left: 34px; bottom: 58px; display: block">
                        <path d={"M18 14c-5-6 5-8 0-14M32 14c-5-6 5-8 0-14"} transform="translate(0 4)" fill="none" stroke="#9399b5" stroke-width="4" stroke-linecap="round" />
                        <path d={"M44 32h6a9 9 0 0 1 0 18h-8"} fill="none" stroke="#e0603a" stroke-width="7" />
                        <path d={"M6 24h40v26a16 16 0 0 1-16 16H22A16 16 0 0 1 6 50z"} fill="#ff8a65" />
                        <circle cx={"6"} cy="42" r="9" fill="#ffae00" />
                    </svg>
                </Show>
                <Show when=move || head.float>
                    <div style="position: absolute; left: 3px; top: 3px">
                        <IconButton icon="minus" label=t!("Thu nhỏ {}", KIND.label()) kind="plain" size=30.0 glyph=16.0 w=3.0 on_press=head.fold />
                    </div>
                </Show>
                <div style="position: absolute; right: 3px; top: 3px">
                    <PinTool kind=KIND />
                </div>
                <div style="position: absolute; left: 0; right: 0; bottom: 0; height: 58px; box-sizing: border-box; padding-top: 3px; background: var(--paper); border-top: 5px solid var(--edge); display: flex; align-items: center; justify-content: center">
                    <Show when=yes!(talks)>
                        <span style="font: 800 15px/20px Nunito, sans-serif; color: var(--ink); font-variant-numeric: tabular-nums">
                            <span>{txt!(text)}</span>
                        </span>
                    </Show>
                    <Show when=yes!(waits)>
                        <button type="button" on:click=move |_| s.play() style="height: 46px; padding: 0 16px; border: 0; background: transparent; display: flex; align-items: center; gap: 7px; font: 800 15px/20px Nunito, sans-serif; color: var(--blue); cursor: pointer">
                            <Icon icon="play" size=18.0 fill="none" stroke="var(--blue)" w=2.6 />
                            <span>{t!("Bắt đầu")}</span>
                        </button>
                    </Show>
                </div>
            </section>
        </Pinned>
    }
}
