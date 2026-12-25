//! D18. Board gần đây: board vừa sửa và hai board trước đó, bấm là mở đúng board ấy.

use super::{Brief, Pinned};
use crate::desk::State;
use crate::prelude::*;
use ::board::parts::BoardThumb;
use ::board::thing::Thing;
use blitz_core::fmt;
use blitz_core::time::{MINUTE_MS, days_between};
use blitz_core::wire::{Go, WidgetKind};
use std::cmp::Reverse;

const KIND: WidgetKind = WidgetKind::Board;

#[derive(Clone, Debug, PartialEq)]
struct Recent {
    id: Id,
    name: String,
    /// Lần sửa cuối, hoặc lúc tạo khi chưa ai sửa.
    at: Millis,
}

/// Ba board vừa sửa gần nhất.
fn recent(d: &Data) -> Vec<Recent> {
    let mut all: Vec<Recent> = d
        .live_board_folders()
        .into_iter()
        .flat_map(|f| d.boards_in(&f.id))
        .map(|b| Recent {
            id: b.id.clone(),
            name: if b.name.trim().is_empty() { t!("Board mới").into() } else { b.name.clone() },
            at: b.touched_at.or(b.created).unwrap_or_default(),
        })
        .collect();
    all.sort_by_key(|b| Reverse(b.at));
    all.truncate(3);
    all
}

/// "Sửa 20 phút trước".
fn edited(at: Millis, clock: &Clock) -> String {
    let minutes = (clock.now - at).max(0) / MINUTE_MS;
    let (hours, day) = (minutes / 60, clock.day_of(at));
    match (minutes, days_between(day, clock.today())) {
        (0, _) => t!("Vừa sửa xong").into(),
        (1..60, _) => t!("Sửa {minutes} phút trước", minutes),
        (_, ..=0) => t!("Sửa {hours} giờ trước", hours),
        (_, 1) => t!("Sửa hôm qua").into(),
        _ => t!("Sửa ngày {}", fmt::date(day, clock.today())),
    }
}

#[component]
pub fn BoardPin() -> impl IntoView {
    let s = State::here();
    let list = Memo::new(move |_| s.app.with(recent));
    let shown = calc(move || !list.with(Vec::is_empty));
    let when = s.app.memo(move |_, clock| list.with(|l| l.first().map(|b| edited(b.at, clock)).unwrap_or_default()));
    let name = move |nth: usize| calc(move || list.with(|l| l.get(nth).map(|b| b.name.clone()).unwrap_or_default()));
    let first = name(0);
    let brief = calc(move || Brief { text: first.get(), ..Brief::of(KIND) });
    let head = s.head(KIND);

    let thumb = move |nth: usize| {
        let items = Memo::new(move |_| {
            let Some(id) = list.with(|l| l.get(nth).map(|b| b.id.clone())) else { return Vec::new() };
            s.app.with(|d| d.items_of(&id).into_iter().filter_map(|i| Thing::read(d, i)).collect::<Vec<_>>())
        });
        view! { <BoardThumb items=items /> }
    };
    let open = move |nth: usize| {
        move |_: ev::MouseEvent| {
            if let Some(id) = list.with_untracked(|l| l.get(nth).map(|b| b.id.clone())) {
                s.open_main(Go::Board { id, show: Id::new() });
            }
        }
    };
    let small = move |nth: usize| {
        let has = calc(move || list.with(|l| l.len() > nth));
        let name = name(nth);
        view! {
            <Show when=yes!(has)>
                <button type="button" on:click=open(nth) aria-label=move || t!("Mở board {}", name.get()) style="margin: 0; padding: 0; min-width: 0; box-sizing: border-box; border: 2px solid var(--line-2); border-bottom-width: 4px; border-radius: 14px; overflow: hidden; background: var(--paper); color: var(--ink); text-align: left; cursor: pointer">
                    <span style="display: block; height: 72px; overflow: hidden; border-bottom: 2px solid var(--line)">{thumb(nth)}</span>
                    <span style="display: block; padding: 6px 10px 7px; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; font: 800 14px/19px Nunito, sans-serif">{txt!(name)}</span>
                </button>
            </Show>
        }
    };
    view! {
        <Pinned kind=KIND brief=brief shown=shown>
            <WidgetBox title=KIND.label() icon="presentation" hue="mint" float=head.float pinned=head.pinned on_pin=head.off on_fold=head.fold on_grab=head.grab>
                <button type="button" on:click=open(0) aria-label=move || t!("Mở board {}", first.get()) style="margin: 0; padding: 0; display: block; width: 100%; box-sizing: border-box; border: 2px solid var(--line-2); border-bottom-width: 5px; border-radius: 17px; overflow: hidden; background: var(--paper); color: var(--ink); text-align: left; cursor: pointer">
                    <span style="display: block; height: 150px; overflow: hidden; border-bottom: 2px solid var(--line)">{thumb(0)}</span>
                    <span style="display: block; padding: 9px 13px 10px">
                        <span style="display: block; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; font-size: 17px; line-height: 1.15">{txt!(first)}</span>
                        <span style="display: block; font: 800 14px/19px Nunito, sans-serif; color: var(--ink-3)">{txt!(when)}</span>
                    </span>
                </button>
                <div style="margin-top: 9px; display: grid; grid-template-columns: 1fr 1fr; gap: 9px">
                    {small(1)}
                    {small(2)}
                </div>
            </WidgetBox>
        </Pinned>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use blitz_core::model::{Board, BoardFolder};

    #[test]
    fn the_time_of_the_last_edit_reads_like_speech() {
        let day: Day = "2026-12-24".parse().unwrap();
        let clock = Clock::new(0, 7 * 60);
        let clock = Clock::new(clock.at(day, 20 * 60), 7 * 60);
        let say = |minutes: i64| edited(clock.now - minutes * MINUTE_MS, &clock);
        assert_eq!(say(0), "Vừa sửa xong");
        assert_eq!(say(20), "Sửa 20 phút trước");
        assert_eq!(say(3 * 60 + 10), "Sửa 3 giờ trước");
        assert_eq!(say(24 * 60), "Sửa hôm qua");
        assert_eq!(say(10 * 24 * 60), "Sửa ngày 14/12");
    }

    #[test]
    fn the_newest_boards_come_first_and_trashed_ones_stay_out() {
        let mut d = Data::default();
        d.put(BoardFolder { id: "f".into(), ..BoardFolder::default() }.into());
        for (id, touched_at, trashed) in [("cũ", Some(1), None), ("mới", Some(9), None), ("bỏ", Some(20), Some(21)), ("giữa", None, None)] {
            d.put(Board { id: id.into(), created: Some(5), name: id.into(), folder: "f".into(), touched_at, trashed, ..Board::default() }.into());
        }
        assert_eq!(recent(&d).iter().map(|b| b.name.as_str()).collect::<Vec<_>>(), ["mới", "giữa", "cũ"]);
    }
}
