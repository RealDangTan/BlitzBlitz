//! D1. Việc đang làm: một thanh mảnh nhắc mình đang làm gì và đã làm bao lâu. Tick xong thì mời sang việc kế.
//!
//! Ở đây cũng có mấy thứ các widget "Giữ việc trước mắt" dùng chung: việc trước mắt là việc nào, bắt đầu một lượt, và vài
//! dòng để chọn việc.

use super::super::pomo::Aim;
use super::super::rows;
use super::super::state::State;
use super::{Brief, FrameTools, Pinned, in_view};
use crate::prelude::*;
use blitz_core::time::MINUTE_MS;
use blitz_core::wire::WidgetKind;
use blitz_core::{Task, focus};

const KIND: WidgetKind = WidgetKind::Now;
/// Bảng đổi việc chỉ để liếc và chọn nhanh, cả danh sách thì đã có ở widget Hôm nay.
const FEW: usize = 5;
/// Thanh và bảng đổi việc cao chừng này. Dưới thanh không còn đủ chỗ thì bảng mở lên trên.
const TALL: f64 = 330.0;
/// Tick xong mà không bấm gì thì lời mời đứng lại chừng này mili giây rồi nhường chỗ cho việc kế.
const STAY: u64 = 20_000;

/// Việc trước mắt: việc của lượt đang mở, không thì việc người dùng vừa chọn, không thì việc vừa làm trước giờ nghỉ, không
/// thì việc nên làm kế.
pub(super) fn doing(s: State) -> Memo<Option<Id>> {
    s.app.memo(move |d, clock| {
        if let Some(p) = focus::round(d) {
            return p.task.clone();
        }
        let aimed = match s.aim.get() {
            Aim::Task(id) => Some(id),
            Aim::First | Aim::Nothing => None,
        };
        let before = d.pomo_now().and_then(|p| p.task.clone());
        let able = aimed.into_iter().chain(before).find(|id| rows::can_do(d, id));
        able.or_else(|| focus::up_next(d, clock).map(|t| t.id))
    })
}

/// Bắt đầu một lượt cho đúng việc này, dài như lần chọn gần nhất. Lượt khác đang mở thì khép lại.
pub(super) fn begin(s: State, id: Id) {
    s.aim.set(Aim::Task(id.clone()));
    if s.app.peek(|d| d.pomo_now().is_none()) {
        s.play();
    } else {
        s.app.send(Action::PomoStart { task: Some(id), minutes: None });
    }
}

/// Việc để chọn, cho [`FewLines`].
pub(super) fn few(tasks: impl IntoIterator<Item = Task>, press: impl Fn(Id) + Copy + Send + Sync + 'static) -> Vec<PickRow> {
    let row = |t: Task| {
        let id = t.id.clone();
        PickRow { press: On::from(move |_: ev::MouseEvent| press(id.clone())), id: t.id, title: t.title, ..PickRow::default() }
    };
    tasks.into_iter().map(row).collect()
}

/// Vài dòng việc để bấm chọn.
#[component]
pub(super) fn FewLines(#[prop(into)] rows: Signal<Vec<PickRow>>) -> impl IntoView {
    view! {
        <div>
            <Each list=rows key=|_, r| r.id.clone() let:r>
                <button type="button" on:click=fire!(r.press) style="width: 100%; min-height: 40px; padding: 5px 9px; border: 0; border-radius: 12px; background: transparent; display: flex; align-items: center; gap: 9px; text-align: left; font: 800 15px/1.25 Nunito, sans-serif; color: var(--ink); cursor: pointer">
                    <Icon icon="square-check" size=18.0 fill="none" stroke="var(--ink-2)" w=2.4 />
                    <span style="flex: 1; min-width: 0; white-space: nowrap; overflow: hidden; text-overflow: ellipsis">
                        <span>{txt!(r.title)}</span>
                    </span>
                </button>
            </Each>
        </div>
    }
}

/// Thanh này đang nói gì. Tính theo phút, nên mỗi giây trôi qua không vẽ lại gì.
#[derive(Clone, Default, PartialEq)]
struct Now {
    id: Option<Id>,
    title: String,
    pr: Word,
    done: bool,
    /// Có lượt làm đang mở, và nó đang chạy chứ không tạm dừng.
    open: bool,
    runs: bool,
    minutes: i64,
    /// Bao nhiêu phần trăm của thời gian đã ước lượng.
    value: f64,
    say: String,
    next: Option<(Id, String)>,
}

impl Now {
    fn of(d: &Data, clock: &Clock, id: Option<Id>) -> Now {
        let round = focus::round(d);
        let (open, runs) = (round.is_some(), round.is_some_and(|p| p.ends.is_some()));
        let Some(t) = id.as_ref().and_then(|id| d.tasks.get(id)) else {
            let minutes = round.map_or(0, |p| p.worked(clock.now) / MINUTE_MS);
            return Now { open, runs, minutes, pr: "none", say: focus::spent(minutes), ..Now::default() };
        };
        let minutes = focus::minutes_today(d, clock, &t.id);
        let next = if t.is_done() { focus::up_next(d, clock) } else { None };
        Now {
            id: Some(t.id.clone()),
            title: t.title.clone(),
            pr: t.priority.as_str(),
            done: t.is_done(),
            open,
            runs,
            minutes,
            value: focus::filled(minutes, t.effort),
            say: t!("Đã làm {} trên {}", focus::spent(minutes), t.effort.label()),
            next: next.map(|t| (t.id, t.title)),
        }
    }

    /// Đã làm hôm nay, hoặc đang làm. Chưa đụng tới thì chưa có con số nào đáng nói.
    fn begun(&self) -> bool {
        self.open || self.minutes > 0
    }

    fn brief(&self) -> Brief {
        let begun = self.begun();
        let (icon, hue) = match (self.done, self.open, self.runs) {
            (true, ..) => ("check", "mint"),
            (_, true, false) => ("pause", "sky"),
            (_, _, runs) => ("play", if runs { "pink" } else { "sky" }),
        };
        Brief {
            icon,
            hue,
            value: if begun { focus::spent(self.minutes) } else { String::new() },
            text: if self.title.is_empty() { t!("Chưa chọn việc").into() } else { self.title.clone() },
            short: if begun { self.minutes.to_string() } else { String::new() },
            ring: begun.then_some(self.value),
            bright: self.done,
        }
    }
}

#[component]
pub fn NowPin() -> impl IntoView {
    let s = State::here();
    let head = s.head(KIND);
    // Việc vừa tick ở đây. Không có lượt nào chạy thì chỉ còn chỗ này nhớ để mời sang việc kế.
    let fresh = RwSignal::new(None::<Id>);
    let ahead = doing(s);
    let now = s.app.memo(move |d, _| {
        s.second.track();
        let round = focus::round(d);
        let just = fresh.get().filter(|id| {
            let done = d.tasks.get(id).is_some_and(|t| t.is_done());
            done && round.is_none_or(|p| p.task.as_ref() == Some(id))
        });
        Now::of(d, &s.app.now(), just.or_else(|| ahead.get()))
    });
    let brief = calc(move || now.with(Now::brief));

    // Bảng đổi việc nằm ngoài khung nên tự mang `hit`. Khung đang nép vào mép thì bảng cũng không được nhận chuột. Trong
    // thanh thì nó đẩy các widget sau xuống, vì nổi lên trên sẽ bị thanh cắt mất.
    let pick = RwSignal::new(false);
    let seat = Memo::new(move |_| s.pin(KIND, 1).filter(|_| head.float).map(|seat| (seat.live, seat.room < TALL)));
    let live = calc(move || seat.get().is_some_and(|(live, _)| live));
    let place = calc(move || match seat.get() {
        _ if !head.float => "margin-top: 6px",
        Some((_, true)) => "position: absolute; left: 0; right: 0; bottom: calc(100% + 6px)",
        _ => "position: absolute; left: 0; right: 0; top: calc(100% + 6px)",
    });
    Effect::new(move |_| {
        let on = pick.get();
        untrack(|| s.redraw());
        if on && !head.float {
            in_view(s, KIND);
        }
    });
    let choose = move |id: Id| {
        pick.set(false);
        fresh.set(None);
        s.aim.set(Aim::Task(id.clone()));
        if s.app.peek(|d| focus::round(d).is_some()) {
            s.app.send(Action::PomoTask { task: Some(id) });
        }
    };
    let list = calc(move || {
        let (clock, late) = (s.app.clock.get(), s.widget(WidgetKind::Today).options.late);
        let here = now.with(|n| n.id.clone());
        let all = s.app.with(|d| rows::choices(d, &clock, late, ""));
        let others = all.into_iter().flat_map(|(_, tasks)| tasks).filter(move |t| here.as_ref() != Some(&t.id));
        few(others.take(FEW), choose)
    });
    let none = calc(move || list.with(Vec::is_empty));
    let keys = move |e: ev::KeyboardEvent| {
        if e.key() == "Escape" && pick.get_untracked() {
            e.stop_propagation();
            pick.set(false);
        }
    };
    let left = move |e: ev::FocusEvent| {
        if focus_left(&e) {
            pick.set(false);
        }
    };

    let tick = move |_: ev::MouseEvent| {
        let Some(id) = now.with_untracked(|n| n.id.clone()) else { return };
        pick.set(false);
        fresh.set(Some(id.clone()));
        s.later(head.timer("now-done", "now-done-bar"), STAY, move || {
            fresh.try_set(None);
        });
        // Bấm nhầm thì thanh đã đổi sang lời mời, nên phải có chỗ để lấy lại.
        s.app.send_undoable(Action::Done { id, on: None }, move |r| {
            let more = s.done_more(r);
            t!("Xong rồi{more}", more)
        });
    };
    let toggle = move |_: ev::MouseEvent| {
        let (open, id) = now.with_untracked(|n| (n.open, n.id.clone()));
        match id {
            _ if open => s.play(),
            Some(id) => begin(s, id),
            None => s.app.send(Action::PomoStart { task: None, minutes: None }),
        }
    };
    let go_on = move |_: ev::MouseEvent| {
        if let Some((id, _)) = now.with_untracked(|n| n.next.clone()) {
            fresh.set(None);
            begin(s, id);
        }
    };

    let grab = head.grab;
    let busy = calc(move || now.with(|n| !n.done));
    let has_task = calc(move || now.with(|n| n.id.is_some()));
    let has_next = calc(move || now.with(|n| n.next.is_some()));
    let hue = calc(move || if now.with(|n| n.runs) { "pink" } else { "sky" });
    let title = calc(move || match now.with(|n| (n.title.clone(), n.open)) {
        (title, _) if !title.is_empty() => title,
        (_, true) => t!("Đang tập trung").to_owned(),
        _ => t!("Chưa chọn việc").to_owned(),
    });
    let time = calc(move || now.with(|n| if n.begun() { focus::spent(n.minutes) } else { String::new() }));
    let glyph = calc(move || if now.with(|n| n.runs) { "pause" } else { "play" }.to_owned());
    let act = calc(move || {
        let label = match now.with(|n| (n.open, n.runs)) {
            (_, true) => t!("Tạm dừng"),
            (true, _) => t!("Làm tiếp"),
            _ => t!("Bắt đầu"),
        };
        label.to_owned()
    });
    let cheer = calc(move || match now.with(|n| n.minutes) {
        0 => t!("Xong rồi!").to_owned(),
        minutes => t!("Xong, {}!", focus::spent(minutes)),
    });
    let ahead_text = calc(move || match now.with(|n| n.next.clone()) {
        Some((_, title)) => t!("Tiếp theo: {title}", title),
        None => t!("Hôm nay hết việc rồi, nghỉ thôi.").to_owned(),
    });
    view! {
        <Pinned kind=KIND brief=brief>
            <div on:keydown=keys on:focusout=left style="position: relative">
                <Show when=yes!(now.done)>
                    <section data-widget=KIND.label() data-hue="mint" on:pointerdown=fire!(grab) style="width: 100%; box-sizing: border-box; padding: 9px 8px 9px 13px; background: var(--halo); border: 2px solid var(--light); border-bottom: 6px solid var(--light); border-radius: 22px; display: flex; flex-wrap: wrap; align-items: center; gap: 4px 12px; cursor: grab; touch-action: none; animation: bz-rise .2s ease">
                        <span style="flex: none; margin-top: 14px">
                            <Zet size=54.0 mood="happy" hands=false />
                        </span>
                        <div style="flex: 1 1 150px; min-width: 0">
                            <div style="font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; font-size: 20px; line-height: 1.15; color: var(--ink)">
                                <span>{txt!(cheer)}</span>
                            </div>
                            <div style="margin-top: 2px; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; font: 800 15px/20px Nunito, sans-serif; color: var(--ink-2)">
                                <span>{txt!(ahead_text)}</span>
                            </div>
                        </div>
                        <Show when=yes!(has_next)>
                            <Button label=t!("Bắt đầu") kind="primary" on_press=go_on />
                        </Show>
                        <span style="margin-left: auto">
                            <FrameTools kind=KIND />
                        </span>
                    </section>
                </Show>
                <Show when=yes!(busy)>
                    <section data-widget=KIND.label() data-hue=at!(hue) on:pointerdown=fire!(grab) style="width: 100%; box-sizing: border-box; padding: 9px 6px 9px 15px; background: var(--paper); border: 2px solid var(--line-2); border-bottom: 6px solid var(--line-2); border-radius: 22px; display: flex; flex-wrap: wrap; align-items: center; gap: 4px 12px; cursor: grab; touch-action: none">
                        <Show when=yes!(has_task)>
                            <TaskCheck priority=sig!(now.pr) size=28.0 on_press=tick />
                        </Show>
                        // Khung hẹp như trong thanh thì mấy nút xuống dòng dưới, để tên việc còn chỗ.
                        <div style="flex: 1 1 200px; min-width: 0">
                            <div style="white-space: nowrap; overflow: hidden; text-overflow: ellipsis; font: 800 17px/23px Nunito, sans-serif; color: var(--ink)" title=at!(title)>
                                <span>{txt!(title)}</span>
                            </div>
                            <div style="margin-top: 5px; display: flex; align-items: center; gap: 10px">
                                <span style="flex: 1; min-width: 0">
                                    <Meter fill=true value=sig!(now.value) label=sig!(now.say) hue=hue />
                                </span>
                                <Show when=yes!(time)>
                                    <span style="font: 800 15px/20px Nunito, sans-serif; color: var(--ink-2); font-variant-numeric: tabular-nums">
                                        <span>{txt!(time)}</span>
                                    </span>
                                </Show>
                            </div>
                        </div>
                        <div style="flex: none; margin-left: auto; display: flex; align-items: center">
                            <IconButton icon=glyph label=act kind="plain" size=42.0 glyph=22.0 w=2.6 on_press=toggle />
                            <IconButton icon="arrow-down-up" label=t!("Đổi sang việc khác") kind="plain" size=42.0 glyph=21.0 w=2.6 on_press=move |_: ev::MouseEvent| pick.update(|on| *on = !*on) />
                            <FrameTools kind=KIND />
                        </div>
                    </section>
                </Show>
                <Show when=yes!(pick)>
                    <div class:hit=live role="group" aria-label=t!("Đổi sang việc khác") style=css!("{}; box-sizing: border-box; padding: 6px; background: var(--paper); border: 2px solid var(--line-2); border-bottom: 6px solid var(--line-2); border-radius: 18px", place)>
                        <FewLines rows=list />
                        <Show when=yes!(none)>
                            <div style="padding: 9px; font: 700 15px/1.3 Nunito, sans-serif; color: var(--ink-3)">
                                <span>{t!("Chưa có việc nào khác.")}</span>
                            </div>
                        </Show>
                    </div>
                </Show>
            </div>
        </Pinned>
    }
}
