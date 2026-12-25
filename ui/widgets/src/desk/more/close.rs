//! D26. Khép ngày: buổi tối nhìn lại việc đã xong, chọn sẵn việc cho ngày mai rồi nghỉ.
use super::{Brief, Pinned, State, WidgetKind};
use crate::prelude::*;
use blitz_core::model::AskKind;
use blitz_core::time::add_days;
use blitz_core::{ask, recap};

const KIND: WidgetKind = WidgetKind::Close;
/// Đủ để đọc hết lời chào mà không phải tự tắt nó.
const BYE: u64 = 7_000;
/// Nhiều hơn thì con số bên cạnh nói thay.
const TICKS: usize = 5;

#[derive(Clone, PartialEq)]
struct Star {
    id: Id,
    title: String,
    on: bool,
}

#[component]
pub fn ClosePin() -> impl IntoView {
    let s = State::here();
    let asks = s.app.memo(|d, clock| recap::is_evening(clock) && ask::may_ask(d, clock, AskKind::Close));
    // Số việc đang đợi ngày mai, trong mấy giây lời chào còn hiện. Lúc đó ngày đã khép nên không còn gì để hỏi nữa.
    let bye = RwSignal::new(None::<usize>);
    let is_bye = calc(move || bye.with(Option::is_some));
    let asking = calc(move || !is_bye.get());
    let shown = calc(move || is_bye.get() || asks.get());
    let count = s.app.memo(|d, clock| recap::done_today(d, clock).len());
    let has_done = calc(move || count.get() > 0);
    let tick = |_: usize| {
        view! {
            <span style="width: 23px; height: 23px; box-sizing: border-box; border: 2px solid var(--edge); border-radius: 7px; background: var(--face); display: flex; align-items: center; justify-content: center">
                <Icon icon="check" size=15.0 fill="none" stroke="var(--hink)" w=3.8 />
            </span>
        }
    };
    let done = calc(move || match count.get() {
        0 => t!("Hôm nay nhẹ nhàng, vậy cũng ổn.").to_owned(),
        n => t!("{n} việc đã xong", n),
    });
    let stars = s.app.memo(|d, clock| recap::tomorrow(d, clock).into_iter().map(|(t, on)| Star { id: t.id, title: t.title, on }).collect::<Vec<_>>());
    let has_stars = calc(move || stars.with(|l| !l.is_empty()));
    let left = calc(move || match bye.get() {
        Some(n) if n > 0 => t!("Mai có {n} việc đang đợi", n),
        _ => t!("Mai tính tiếp").to_owned(),
    });
    let brief = Signal::stored(Brief { text: t!("Xem lại hôm nay").into(), ..Brief::of(KIND) });

    let flip = move |star: Star| {
        let day = add_days(s.app.now().today(), 1);
        let task = star.id;
        s.app.send(if star.on { Action::Unpick { task, day } } else { Action::Pick { task, day } });
    };
    let head = s.head(KIND);
    let shut = move |_: ev::MouseEvent| {
        bye.set(Some(stars.with_untracked(|l| l.iter().filter(|x| x.on).count())));
        s.app.send(Action::CloseDay { skipped: false });
        s.later(head.timer("bye", "bye-bar"), BYE, move || {
            bye.try_set(None);
        });
    };
    let skip = move |_: ev::MouseEvent| s.app.send(Action::CloseDay { skipped: true });
    view! {
        <Pinned kind=KIND brief=brief shown=shown>
            <Show when=yes!(asking)>
                <WidgetBox title=KIND.label() icon="moon" hue="grape" float=head.float pinned=head.pinned on_fold=head.fold on_pin=head.off on_grab=head.grab>
                    <div data-hue="mint" style="padding: 11px 14px; border-radius: 16px; background: var(--tint); display: flex; align-items: center; gap: 12px">
                        <Show when=yes!(has_done)>
                            <span aria-hidden="true" style="flex: none; display: flex; gap: 4px">
                                {move || (0..count.get().min(TICKS)).map(tick).collect_view()}
                            </span>
                        </Show>
                        <span style="font: 800 15px/20px Nunito, sans-serif; color: var(--ink)">
                            <span>{txt!(done)}</span>
                        </span>
                    </div>
                    <Show when=yes!(has_stars)>
                        <div style="margin: 13px 0 7px; font: 800 15px/20px Nunito, sans-serif; color: var(--ink-2)">
                            <span>{t!("Mai định làm gì?")}</span>
                        </div>
                        <div style="display: flex; flex-direction: column; gap: 7px">
                            <Each list=stars key=|_, x| x.id.clone() let:x>
                                {
                                let on = sig!(x.on);
                                let look = calc(move || if on.get() { "border-color: var(--edge); background: var(--tint)" } else { "border-color: var(--line); background: var(--paper)" });
                                let fill = calc(move || if on.get() { "var(--face)" } else { "none" });
                                let ink = calc(move || if on.get() { "var(--hink)" } else { "var(--ink-4)" });
                                view! {
                                <button type="button" data-hue="yellow" aria-pressed=at!(on) on:click=move |_| flip(x.get_untracked()) style=css!("width: 100%; min-height: 48px; box-sizing: border-box; margin: 0; padding: 5px 13px; border: 2px solid; border-bottom-width: 4px; border-radius: 15px; {}; display: flex; align-items: center; gap: 11px; color: var(--ink); text-align: left; cursor: pointer", look)>
                                    <Icon icon="star" size=23.0 fill=fill stroke=ink w=2.0 />
                                    <span style="flex: 1; min-width: 0; font: 800 15px/20px Nunito, sans-serif; overflow-wrap: anywhere">
                                        <span>{txt!(x.title)}</span>
                                    </span>
                                </button>
                                }
                                }
                            </Each>
                        </div>
                    </Show>
                    <div style="margin-top: 13px; display: flex; flex-wrap: wrap; align-items: center; gap: 4px">
                        <Button label=t!("Khép ngày") icon="moon" on_press=shut />
                        <Button label=t!("Để tối mai") kind="plain" on_press=skip />
                    </div>
                </WidgetBox>
            </Show>
            <Show when=yes!(is_bye)>
                <section data-widget=KIND.label() data-hue="grape" style="position: relative; width: 290px; min-height: 258px; box-sizing: border-box; margin: 0 auto; padding: 20px 20px 22px; background: var(--halo); border: 2px solid var(--light); border-bottom: 6px solid var(--light); border-radius: 22px; overflow: hidden; text-align: center; animation: bz-drop .16s ease">
                    <svg aria-hidden="true" width="286" height="130" viewBox="0 0 286 130" style="position: absolute; left: 0; top: 0; display: block">
                        <circle data-hue="yellow" cx={"226"} cy="46" r="26" fill="var(--face)" />
                        <circle cx={"214"} cy="39" r="23" fill="var(--halo)" />
                        <g fill={"var(--face)"}>
                            <circle cx={"40"} cy="38" r="4" />
                            <circle cx={"78"} cy="22" r="3" />
                            <circle cx={"58"} cy="82" r="3" />
                            <circle cx={"250"} cy="98" r="3.5" />
                        </g>
                    </svg>
                    <span style="position: relative; display: block; width: 104px; margin: 34px auto 0">
                        <Zet size=104.0 mood="happy" hands=false />
                    </span>
                    <div role="status" style="position: relative; margin-top: 12px; color: var(--ink)">
                        <div style="font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; font-size: 24px; line-height: 1.15">
                            <span>{t!("Hẹn mai nhé!")}</span>
                        </div>
                        <div style="font: 800 15px/20px Nunito, sans-serif; color: var(--tink)">
                            <span>{txt!(left)}</span>
                        </div>
                    </div>
                </section>
            </Show>
        </Pinned>
    }
}
