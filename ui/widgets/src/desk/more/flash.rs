//! Flashcard: mỗi ngày vài từ mới và những thẻ tới hạn ôn, bấm để lật. Hôm nay lật thẻ nào là do `core/src/deck.rs` tính.

use super::{Brief, Pinned, State, WidgetKind, is_enter};
use crate::prelude::*;
use blitz_core::act::Dealing;
use blitz_core::deck::{self, Face};
use blitz_core::rules::{WORDS_LEAST, WORDS_MOST};
use blitz_core::{Flashcard, Prefs, Tongue};

const KIND: WidgetKind = WidgetKind::Flash;
const FIELD: &str = "display: block; width: 100%; height: 42px; box-sizing: border-box; margin-top: 4px; padding: 0 12px; border: 2px solid var(--line); border-radius: 13px; outline: 0; background: var(--paper); color: var(--ink); font: 700 15px Nunito, sans-serif";
const SIDE: &str = "position: absolute; inset: 0; box-sizing: border-box; padding: 10px 14px; border: 2px solid var(--edge); border-bottom-width: 7px; border-radius: 18px; backface-visibility: hidden; -webkit-backface-visibility: hidden; overflow: hidden; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 4px; text-align: center";

#[derive(Clone, Copy, PartialEq)]
enum Page {
    Ask,
    Card,
    Empty,
    Waiting,
    Over,
}

/// Thẻ đang hiện.
#[derive(Clone, PartialEq)]
struct Shown {
    id: Id,
    /// Lần trả lời trước. Còn đúng một thẻ mà chưa nhớ thì chính nó hiện lại, và phải hiện từ mặt trước.
    at: Option<Millis>,
    /// Mã ngôn ngữ, để chữ Hán hiện đúng nét của tiếng Nhật hay tiếng Trung.
    lang: Option<&'static str>,
    front: String,
    read: String,
    back: String,
}

impl Shown {
    fn of(card: &Flashcard) -> Shown {
        Shown {
            id: card.id.clone(),
            at: card.at,
            lang: (!card.is_own()).then(|| card.tongue.as_str()),
            front: card.front.clone(),
            read: card.read.clone(),
            back: card.back.clone(),
        }
    }
}

#[derive(Clone, PartialEq)]
struct Now {
    page: Page,
    /// Nhiều nhất một thẻ.
    card: Vec<Shown>,
    left: usize,
    knew: usize,
    spare: usize,
}

/// Một thẻ tự viết, trong danh sách để xóa.
#[derive(Clone, PartialEq)]
struct Mine {
    id: Id,
    front: String,
    back: String,
}

/// Cỡ chữ vừa mặt thẻ. Chữ Hán, kana và Hangul rộng gấp đôi chữ Latinh.
fn size(text: &str) -> u8 {
    let wide: usize = text.chars().map(|c| if c >= '\u{1100}' && !('\u{1e00}'..'\u{2e80}').contains(&c) { 2 } else { 1 }).sum();
    match wide {
        0..=10 => 36,
        11..=18 => 27,
        19..=40 => 20,
        _ => 16,
    }
}

#[component]
pub fn FlashPin() -> impl IntoView {
    let s = State::here();
    let now = s.app.memo(|d, clock| {
        let round = deck::round(d, clock);
        let (page, card) = match deck::face(d, &round) {
            Face::Ask => (Page::Ask, None),
            Face::Card(card) => (Page::Card, Some(Shown::of(card))),
            Face::Empty => (Page::Empty, None),
            Face::Waiting => (Page::Waiting, None),
            Face::Over => (Page::Over, None),
        };
        Now { page, card: card.into_iter().collect(), left: round.cards.len(), knew: round.knew, spare: round.spare }
    });
    let mine = s.app.memo(|d, _| {
        let mut all: Vec<&Flashcard> = d.flashcards.values().filter(|c| c.is_own()).collect();
        all.sort_by_key(|c| std::cmp::Reverse(c.created));
        all.into_iter().map(|c| Mine { id: c.id.clone(), front: c.front.clone(), back: c.back.clone() }).collect::<Vec<_>>()
    });
    let writing = RwSignal::new(false);
    let on = move |page: Page| calc(move || !writing.get() && now.with(|n| n.page == page));
    let (ask, card, empty, waiting, over) = (on(Page::Ask), on(Page::Card), on(Page::Empty), on(Page::Waiting), on(Page::Over));

    // ---- Lần đầu: học gì, mỗi ngày mấy từ
    let start = s.app.peek(|d| d.prefs().words_a_day);
    let (pick, many) = (RwSignal::new(Tongue::En), RwSignal::new(start));
    let counts = calc(move || pick.get() != Tongue::Own);
    let a_day = calc(move || t!("{} từ mỗi ngày", many.get()));
    let begin = move |_: ev::MouseEvent| {
        let prefs = s.app.peek(|d| d.prefs());
        let prefs = Prefs { tongue: Some(pick.get_untracked()), words_a_day: many.get_untracked(), ..prefs };
        s.app.send(Action::Save(vec![prefs.into()]));
    };

    // ---- Lật và trả lời
    let cards = Memo::new(move |_| now.with(|n| n.card.clone()));
    let turned = RwSignal::new(None::<(Id, Option<Millis>)>);
    let is_turned = calc(move || cards.with(|c| c.first().is_some_and(|c| turned.with(|t| t.as_ref().is_some_and(|t| t.0 == c.id && t.1 == c.at)))));
    let is_front = calc(move || !is_turned.get());
    let flip = move |_: ev::MouseEvent| {
        let to = cards.with_untracked(|c| c.first().map(|c| (c.id.clone(), c.at))).filter(|_| !is_turned.get_untracked());
        turned.set(to);
    };
    let answer = move |knew: bool| {
        let Some(card) = cards.with_untracked(|c| c.first().map(|c| c.id.clone())) else { return };
        let last = knew && now.with_untracked(|n| n.left == 1);
        spawn_local(async move {
            match s.app.act(Action::Deck(Dealing::Answer { card, knew })).await {
                Ok(_) if last && s.app.peek(|d| d.prefs().cheer) => s.leap(),
                Ok(_) => {}
                Err(e) => s.app.say(e.0),
            }
        });
    };
    let left = calc(move || t!("Còn {} thẻ", now.with(|n| n.left)));
    let done = calc(move || now.with(|n| format!("{:.0}", 100.0 * n.knew as f64 / (n.knew + n.left).max(1) as f64)));
    let knew = calc(move || t!("Bạn nhớ được {} thẻ.", now.with(|n| n.knew)));
    let can_more = calc(move || now.with(|n| n.spare > 0));
    let more = move |_: ev::MouseEvent| s.app.send(Action::Deck(Dealing::More));

    // ---- Tự viết thẻ
    let (front, back) = (RwSignal::new(String::new()), RwSignal::new(String::new()));
    let (front_ref, back_ref) = (NodeRef::<html::Input>::new(), NodeRef::<html::Input>::new());
    let go = move |field: NodeRef<html::Input>| {
        if let Some(el) = field.get_untracked() {
            crate::desk::focus(&el);
        }
    };
    let head = s.head(KIND);
    let write = move |_: ev::MouseEvent| {
        let open = !writing.get_untracked();
        writing.set(open);
        if open {
            s.later(head.timer("flash-pin", "flash-bar"), 40, move || go(front_ref));
        }
    };
    let save = move || {
        let (a, b) = (front.with_untracked(|t| t.trim().to_owned()), back.with_untracked(|t| t.trim().to_owned()));
        if a.is_empty() {
            return go(front_ref);
        }
        if b.is_empty() {
            return go(back_ref);
        }
        spawn_local(async move {
            match s.app.act(Action::Deck(Dealing::Write { front: a, back: b })).await {
                Ok(_) => {
                    front.try_set(String::new());
                    back.try_set(String::new());
                    go(front_ref);
                }
                Err(e) => s.app.say(e.0),
            }
        });
    };
    let on_key = move |e: ev::KeyboardEvent| {
        if is_enter(&e) && event_target::<web_sys::Element>(&e).tag_name() == "INPUT" {
            e.prevent_default();
            save();
        } else if e.key() == "Escape" {
            e.stop_propagation();
            writing.set(false);
        }
    };
    let remove = move |card: Signal<Mine>| {
        move |_: ev::MouseEvent| {
            let id = card.with_untracked(|c| c.id.clone());
            s.app.send_undoable(Action::Remove { items: vec![(Kind::Flashcard, id)] }, |_| t!("Đã xóa thẻ").into());
        }
    };
    let has_mine = calc(move || mine.with(|m| !m.is_empty()));
    // Chưa chọn học gì thì chưa có lượt nào để xếp thẻ vào.
    let add_label = calc(move || if now.with(|n| n.page == Page::Ask) { String::new() } else { t!("Thêm thẻ").to_owned() });

    let brief = calc(move || {
        now.with(|n| match n.page {
            Page::Ask => Brief { text: t!("Mỗi ngày vài từ mới").into(), ..Brief::of(KIND) },
            Page::Card => Brief {
                value: t!("{} thẻ", n.left),
                text: t!("đang đợi").into(),
                short: n.left.to_string(),
                ring: Some(100.0 * n.knew as f64 / (n.knew + n.left) as f64),
                ..Brief::of(KIND)
            },
            Page::Empty => Brief { text: t!("Chưa có thẻ nào").into(), ..Brief::of(KIND) },
            Page::Waiting => Brief { text: t!("Đang lấy từ mới").into(), ..Brief::of(KIND) },
            Page::Over => Brief { text: t!("Hôm nay học xong rồi").into(), ..Brief::of(KIND) },
        })
    });
    let tongue = move |tongue: Tongue| {
        view! { <Chip label=tongue.label() icon="" hue="mint" on=calc(move || pick.get() == tongue) on_press=move |_: ev::MouseEvent| pick.set(tongue) /> }
    };
    view! {
        <Pinned kind=KIND brief=brief>
            <WidgetBox title=KIND.label() icon="languages" hue="mint" float=head.float pinned=head.pinned add_label=add_label on_add=write on_pin=head.off on_fold=head.fold on_grab=head.grab>
                <Show when=yes!(ask)>
                    <div style="font: 800 15px/20px Nunito, sans-serif; color: var(--ink-2)">
                        <span>{t!("Bạn muốn học gì?")}</span>
                    </div>
                    <div role="group" aria-label=t!("Bạn muốn học gì?") style="margin-top: 8px; display: flex; flex-wrap: wrap; gap: 7px">
                        {Tongue::ALL.into_iter().map(tongue).collect_view()}
                    </div>
                    <div style="margin-top: 12px; display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 8px">
                        <Show when=yes!(counts)>
                            <div style="display: flex; align-items: center; gap: 2px; font: 800 15px/20px Nunito, sans-serif; color: var(--ink); font-variant-numeric: tabular-nums">
                                <IconButton icon="minus" label=t!("Bớt một từ") kind="plain" size=36.0 glyph=17.0 w=3.0 on_press=move |_: ev::MouseEvent| many.update(|n| *n = n.saturating_sub(1).max(WORDS_LEAST)) />
                                <span aria-live="polite">{txt!(a_day)}</span>
                                <IconButton icon="plus" label=t!("Thêm một từ") kind="plain" size=36.0 glyph=17.0 w=3.0 on_press=move |_: ev::MouseEvent| many.update(|n| *n = (*n + 1).min(WORDS_MOST)) />
                            </div>
                        </Show>
                        <Button label=t!("Bắt đầu") on_press=begin />
                    </div>
                </Show>

                <Show when=yes!(card)>
                    <div style="display: flex; align-items: center; gap: 10px; margin-bottom: 11px">
                        <span aria-hidden="true" style="flex: 1; height: 10px; border-radius: 5px; background: var(--line); overflow: hidden">
                            <span style=css!("display: block; width: {}%; height: 100%; border-radius: 5px; background: var(--face); transition: width .25s ease", done) />
                        </span>
                        <span style="font: 800 14px/20px Nunito, sans-serif; color: var(--ink-2)">
                            <span>{txt!(left)}</span>
                        </span>
                    </div>
                    <div aria-live="polite" style="position: relative; height: 158px">
                        <Each list=cards key=|_, c| (c.id.clone(), c.at) let:c>
                            {
                            let say = calc(move || c.with(|c| if is_turned.get() { format!("{}: {}", c.front, c.back) } else { t!("{}. Bấm để lật", c.front) }));
                            let spin = calc(move || if is_turned.get() { "rotateY(180deg)" } else { "none" });
                            let has_read = calc(move || c.with(|c| !c.read.is_empty()));
                            let big = calc(move || c.with(|c| size(&c.front)));
                            let wide = calc(move || c.with(|c| size(&c.back)));
                            view! {
                            // Nút nào rê chuột vào cũng sáng lên bằng `filter`, mà `filter` ép thẻ 3D thành phẳng: mặt trước hiện ngược
                            // thay cho nghĩa. Nên riêng thẻ này không có `filter`.
                            <div style="position: absolute; inset: 0; perspective: 900px; animation: bz-rise .2s ease">
                                <button type="button" on:click=flip aria-label=at!(say) style=css!("position: relative; display: block; width: 100%; height: 100%; padding: 0; border: 0; background: transparent; color: var(--ink); cursor: pointer; filter: none; transform-style: preserve-3d; transition: transform .38s cubic-bezier(.3, 1.3, .5, 1); transform: {}", spin)>
                                    <span aria-hidden="true" style=format!("{SIDE}; background: var(--paper)")>
                                        <span lang=move || c.with(|c| c.lang) style=css!("max-width: 100%; font: 800 {}px/1.2 'Baloo 2', Nunito, sans-serif; overflow-wrap: anywhere", big)>
                                            {txt!(c.front)}
                                        </span>
                                        <Show when=yes!(has_read)>
                                            <span style="font: 700 16px/22px Nunito, sans-serif; color: var(--ink-2); overflow-wrap: anywhere">
                                                {txt!(c.read)}
                                            </span>
                                        </Show>
                                    </span>
                                    <span aria-hidden="true" style=format!("{SIDE}; background: var(--tint); transform: rotateY(180deg)")>
                                        // Baloo 2 cao hơn dòng chữ. Thiếu lề trên dưới thì chữ ngắn cũng có thanh cuộn, và chữ hoa bị xén dấu.
                                        <span style=css!("box-sizing: border-box; max-width: 100%; max-height: 100%; padding: .2em 0; overflow: hidden auto; scrollbar-width: thin; font: 800 {}px/1.25 'Baloo 2', Nunito, sans-serif; overflow-wrap: anywhere", wide)>
                                            {txt!(c.back)}
                                        </span>
                                    </span>
                                </button>
                            </div>
                            }
                            }
                        </Each>
                    </div>
                    <div style="margin-top: 12px; min-height: 44px; display: flex; justify-content: center; gap: 8px">
                        <Show when=yes!(is_front)>
                            <Button label=t!("Lật thẻ") icon="rotate-ccw" kind="soft" on_press=flip />
                        </Show>
                        <Show when=yes!(is_turned)>
                            <Button label=t!("Chưa nhớ") kind="soft" on_press=move |_: ev::MouseEvent| answer(false) />
                            <Button label=t!("Nhớ") icon="check" kind="color" hue="mint" on_press=move |_: ev::MouseEvent| answer(true) />
                        </Show>
                    </div>
                </Show>

                <Show when=yes!(over)>
                    <div style="padding: 10px 0 4px; display: flex; flex-direction: column; align-items: center; gap: 4px; text-align: center">
                        <div style="font: 800 21px/1.2 'Baloo 2', Nunito, sans-serif; color: var(--ink)">
                            <span>{t!("Hôm nay học xong rồi")}</span>
                        </div>
                        <div style="font: 800 15px/20px Nunito, sans-serif; color: var(--ink-2)">
                            <span>{txt!(knew)}</span>
                        </div>
                        <Show when=yes!(can_more)>
                            <div style="margin-top: 9px">
                                <Button label=t!("Học thêm") icon="plus" kind="soft" on_press=more />
                            </div>
                        </Show>
                    </div>
                </Show>

                <Show when=yes!(waiting)>
                    <div style="padding: 8px 0 4px; font: 800 15px/21px Nunito, sans-serif; color: var(--ink-2)">
                        <div style="font: 800 19px/1.25 'Baloo 2', Nunito, sans-serif; color: var(--ink)">
                            <span>{t!("Đang lấy từ mới")}</span>
                        </div>
                        <span>{t!("Lần đầu cần có mạng. Sau đó app cất sẵn từ cho nhiều ngày, mất mạng vẫn học được.")}</span>
                    </div>
                </Show>

                <Show when=yes!(empty)>
                    <div style="padding: 8px 0 4px; display: flex; flex-direction: column; align-items: center; gap: 11px; text-align: center; font: 800 15px/21px Nunito, sans-serif; color: var(--ink-2)">
                        <span>{t!("Chưa có thẻ nào. Viết thẻ đầu tiên nhé?")}</span>
                        <Button label=t!("Thêm thẻ") icon="plus" on_press=write />
                    </div>
                </Show>

                <Show when=yes!(writing)>
                    <div on:keydown=on_key style="display: flex; flex-direction: column; gap: 9px; font: 800 14px/20px Nunito, sans-serif; color: var(--ink-2)">
                        <label data-caption style="display: block">
                            <span>{t!("Mặt trước")}</span>
                            <input node_ref=front_ref autocomplete="off" maxlength="80" placeholder=t!("Từ hoặc câu hỏi") prop:value=txt!(front) on:input=move |e| front.set(event_target_value(&e)) style=FIELD />
                        </label>
                        <label data-caption style="display: block">
                            <span>{t!("Mặt sau")}</span>
                            <input node_ref=back_ref autocomplete="off" maxlength="200" placeholder=t!("Nghĩa hoặc câu trả lời") prop:value=txt!(back) on:input=move |e| back.set(event_target_value(&e)) style=FIELD />
                        </label>
                        <div style="display: flex; align-items: center; gap: 4px">
                            <Button label=t!("Lưu thẻ") on_press=move |_: ev::MouseEvent| save() />
                            <Button label=t!("Xong") kind="plain" on_press=write />
                        </div>
                        <Show when=yes!(has_mine)>
                            <div role="group" aria-label=t!("Thẻ của tôi") style="max-height: 148px; overflow: hidden auto; scrollbar-width: thin; padding-top: 6px; border-top: 2px dashed var(--line)">
                                <Each list=mine key=|_, m| m.id.clone() let:m>
                                    <div style="min-height: 36px; display: flex; align-items: center; gap: 8px; animation: bz-rise .2s ease">
                                        <span style="flex: 1; min-width: 0; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; color: var(--ink)">
                                            <span>{txt!(m.front)}</span>
                                            <span style="color: var(--ink-3)">{move || m.with(|m| format!(" · {}", m.back))}</span>
                                        </span>
                                        <IconButton icon="x" label=calc(move || m.with(|m| t!("Xóa thẻ {}", m.front))) kind="plain" size=34.0 glyph=15.0 w=2.6 on_press=remove(m) />
                                    </div>
                                </Each>
                            </div>
                        </Show>
                    </div>
                </Show>
            </WidgetBox>
        </Pinned>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_and_wide_words_get_a_smaller_font() {
        assert_eq!((size("borrow"), size("giường"), size("友達"), size("đáng tin cậy")), (36, 36, 36, 27));
        assert!(size("приключение") > 0 && size("コンピューター") < size("友達"));
        assert_eq!(size(&"dài ".repeat(20)), 16);
    }
}
