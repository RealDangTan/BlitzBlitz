//! D30. Khung ảnh: một tấm ảnh người dùng đã thêm vào Habit, Task hay Profile. Bấm là sang tấm khác.

use super::{Brief, Pinned};
use crate::desk::{State, place};
use crate::prelude::*;
use ::parts::Photo;
use blitz_core::note::{LineKind, parse};
use blitz_core::wire::WidgetKind;
use std::cmp::Reverse;
use std::collections::BTreeMap;

const KIND: WidgetKind = WidgetKind::Photo;
/// Ba tấm trên dây: độ nghiêng và màu cái kẹp.
const PEGS: [(f64, Word); 3] = [(-3.0, "yellow"), (2.0, "sky"), (-2.0, "pink")];
const HAND: &str = "'Patrick Hand', 'Segoe Print', cursive";

#[derive(Clone, Debug, Default, PartialEq)]
struct Shot {
    src: String,
    name: String,
}

/// Mọi ảnh đang được gắn vào đâu đó, mới thêm thì đứng trước. Chỉ lấy ảnh còn chỗ gắn, để tấm người dùng đã bỏ không
/// hiện lại ở đây.
fn shots(d: &Data) -> Vec<Shot> {
    let mut found: BTreeMap<String, (Option<Millis>, String)> = BTreeMap::new();
    let mut add = |src: String, name: &str, at: Option<Millis>| {
        let media = src.strip_prefix("media:").map(|id| d.media.get(id).filter(|m| m.mime.starts_with("image/")));
        let at = match media {
            Some(Some(m)) => m.created.or(at),
            None if src.starts_with("file:") => at,
            _ => return,
        };
        let shot = found.entry(src).or_insert((at, String::new()));
        if shot.1.is_empty() {
            shot.1 = name.trim().to_owned();
        }
    };
    for p in d.habit_pins.values() {
        if let Some(id) = &p.media {
            add(format!("media:{id}"), &p.text, p.created);
        }
    }
    let logs = d.habit_logs.values().map(|l| (&l.text, l.created));
    for (note, at) in d.live_tasks().map(|t| (&t.note, t.created)).chain(logs) {
        for line in parse(note) {
            if let LineKind::Image { src } = line.kind {
                add(src, &line.body, at);
            }
        }
    }
    for m in d.memos.values() {
        add(m.src.clone(), &m.text, m.created);
    }
    for f in d.file_marks.values() {
        if let Some(id) = &f.media {
            let file = f.path.rsplit('/').next().unwrap_or_default();
            add(format!("media:{id}"), file.rsplit_once('.').map_or(file, |(stem, _)| stem), f.created);
        }
    }
    let mut all: Vec<_> = found.into_iter().map(|(src, (at, name))| (at, Shot { src, name })).collect();
    all.sort_by_key(|(at, _)| Reverse(*at));
    all.into_iter().map(|(_, shot)| shot).collect()
}

#[component]
pub fn PhotoPin() -> impl IntoView {
    let s = State::here();
    let all = Memo::new(move |_| s.app.with(shots));
    let turn = RwSignal::new(0_usize);
    let shot = move |nth: usize| {
        Memo::new(move |_| {
            let at = turn.get().wrapping_add(nth);
            all.with(|l| if l.is_empty() { Shot::default() } else { l[at % l.len()].clone() })
        })
    };
    let next = move |_: ev::MouseEvent| {
        // Kéo khung đi chỗ khác thì đừng đổi ảnh.
        if !s.moved.get_value() {
            turn.update(|n| *n = n.wrapping_add(1));
        }
    };
    let none = calc(move || all.with(Vec::is_empty));
    let string = calc(move || !none.get() && s.widget(KIND).options.row);
    let single = calc(move || !none.get() && !string.get());
    let near = RwSignal::new(false);
    let show = calc(move || if near.get() { "opacity: 1" } else { "opacity: 0; pointer-events: none" });
    let turn_to = calc(move || if string.get() { t!("Hiện một ảnh") } else { t!("Treo thành dây ba tấm") });
    let turn_icon = calc(move || if string.get() { "image" } else { "layers" }.to_owned());
    let brief = calc(move || Brief {
        text: match all.with(Vec::len) {
            0 => t!("Chưa có ảnh").into(),
            n => t!("{n} ảnh", n),
        },
        ..Brief::of(KIND)
    });
    // Dây ba tấm dài hơn, nên đang đứng sát mép phải thì phải lùi vào.
    let change = move |_: ev::MouseEvent| {
        let stage = s.stage.get_untracked();
        s.tune(KIND, |w| {
            w.options.row = !w.options.row;
            let wide = place::wide_now(w);
            w.at = w.at.map(|at| stage.whole(at, wide));
        });
    };
    let head = s.head(KIND);
    let grab = head.grab;

    let first = shot(0);
    let say = calc(move || match first.with(|f| f.name.clone()) {
        name if name.is_empty() => t!("Bấm để xem ảnh khác").to_owned(),
        name => t!("{name}, bấm để xem ảnh khác", name),
    });
    let peg = move |nth: usize| {
        let ((tilt, hue), one) = (PEGS[nth], shot(nth));
        let has = calc(move || all.with(Vec::len) > nth);
        view! {
            <Show when=yes!(has)>
                <span style=format!("position: relative; flex: none; width: 132px; display: block; box-sizing: border-box; padding: 6px 6px 0; border: 2px solid var(--line-2); border-bottom-width: 5px; border-radius: 10px; background: var(--paper); transform: rotate({tilt}deg); transform-origin: 50% 0")>
                    <span aria-hidden="true" data-hue=hue style="position: absolute; z-index: 1; left: 50%; top: -11px; margin-left: -7px; width: 14px; height: 28px; box-sizing: border-box; border: 2px solid var(--edge); border-radius: 5px; background: var(--face)" />
                    <span style="display: block; height: 104px; border-radius: 5px; overflow: hidden">
                        <Photo src=sig!(one.src) label=sig!(one.name) height="104px" />
                    </span>
                    <span style=format!("display: block; height: 32px; font: 400 18px/32px {HAND}; text-align: center; white-space: nowrap; overflow: hidden; text-overflow: ellipsis")>{txt!(one.name)}</span>
                </span>
            </Show>
        }
    };
    view! {
        <Pinned kind=KIND brief=brief>
            <div data-widget=KIND.label() on:pointerenter=move |_| near.set(true) on:pointerleave=move |_| near.set(false) on:focusin=move |_| near.set(true)
                on:focusout=move |e| if focus_left(&e) { near.set(false) } style="position: relative; padding: 8px 6px 6px">
                <Show when=yes!(single)>
                    <button type="button" data-grab on:click=next on:pointerdown=fire!(grab) aria-label=at!(say) title=at!(say) style="margin: 0; display: block; width: 100%; box-sizing: border-box; padding: 11px 11px 0; border: 2px solid var(--line-2); border-bottom-width: 6px; border-radius: 12px; background: var(--paper); color: var(--ink); transform: rotate(-1.5deg); cursor: pointer; touch-action: none">
                        <span style="display: block; height: 206px; border-radius: 6px; overflow: hidden">
                            <Photo src=sig!(first.src) label=sig!(first.name) height="206px" />
                        </span>
                        <span style=format!("display: block; height: 44px; font: 400 24px/44px {HAND}; text-align: center; white-space: nowrap; overflow: hidden; text-overflow: ellipsis")>{txt!(first.name)}</span>
                    </button>
                </Show>
                <Show when=yes!(string)>
                    <button type="button" data-grab on:click=next on:pointerdown=fire!(grab) aria-label=t!("Bấm để xem ảnh khác") title=t!("Bấm để xem ảnh khác") style="position: relative; margin: 0; padding: 14px 0 6px; border: 0; background: transparent; color: var(--ink); display: block; width: 100%; cursor: pointer; touch-action: none">
                        <span aria-hidden="true" style="position: absolute; left: 0; right: 0; top: 18px; height: 4px; border-radius: 2px; background: #a0673a" />
                        <span style="position: relative; display: flex; justify-content: space-around; gap: 5px">{peg(0)}{peg(1)}{peg(2)}</span>
                    </button>
                </Show>
                <Show when=yes!(none)>
                    <div data-hue="yellow" on:pointerdown=fire!(grab) style="box-sizing: border-box; padding: 11px 11px 14px; border: 2px solid var(--line-2); border-bottom-width: 6px; border-radius: 12px; background: var(--paper); transform: rotate(-1.5deg); cursor: grab; touch-action: none">
                        <div style="height: 150px; border-radius: 6px; background: var(--tint); display: flex; align-items: center; justify-content: center">
                            <Icon icon="image" size=48.0 fill="var(--fill)" stroke="var(--tink)" w=1.8 />
                        </div>
                        <div style="margin-top: 10px; font: 800 14px/20px Nunito, sans-serif; color: var(--ink-3); text-align: center">
                            {t!("Ảnh bạn thêm vào Habit hay task sẽ được treo ở đây.")}
                        </div>
                    </div>
                </Show>
                <div style=css!("position: absolute; z-index: 2; top: 4px; right: 4px; display: flex; border: 2px solid var(--line-2); border-radius: 14px; background: var(--paper); transition: opacity .16s ease; {}", show)>
                    <Show when=move || !none.get()>
                        <IconButton icon=turn_icon label=turn_to kind="plain" size=34.0 glyph=17.0 w=2.4 on_press=change />
                    </Show>
                    <IconButton icon="minus" label=t!("Thu nhỏ {}", KIND.label()) kind="plain" size=34.0 glyph=17.0 w=3.0 on_press=head.fold />
                    <IconButton icon="x" label=t!("Bỏ ghim {}", KIND.label()) kind="plain" size=34.0 glyph=17.0 w=2.4 on_press=head.off />
                </div>
            </div>
        </Pinned>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use blitz_core::Task;
    use blitz_core::model::{HabitPin, Media};

    #[test]
    fn only_photos_that_are_still_in_use_get_a_frame() {
        let mut d = Data::default();
        for (id, mime, at) in [("cu", "image/png", 1), ("moi", "image/jpeg", 9), ("bo", "image/png", 5), ("phim", "", 7)] {
            d.put(Media { id: id.into(), created: Some(at), mime: mime.into(), ..Media::default() }.into());
        }
        d.put(HabitPin { id: "p".into(), media: Some("cu".into()), text: "Bình gốm đầu tay".into(), ..HabitPin::default() }.into());
        let note = "Đo lại\n![Quán mới](media:moi)\n![](media:cu)\n![Phim](media:phim)";
        d.put(Task { id: "t".into(), note: note.into(), ..Task::default() }.into());
        d.put(Task { id: "x".into(), note: "![Đã bỏ](media:bo)".into(), trashed: Some(3), ..Task::default() }.into());
        let names: Vec<_> = shots(&d).into_iter().map(|p| p.name).collect();
        assert_eq!(names, ["Quán mới", "Bình gốm đầu tay"]);
    }
}
