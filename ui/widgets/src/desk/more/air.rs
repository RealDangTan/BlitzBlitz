//! D21. Âm nền: sáu tiếng để nghe lúc làm việc, bật cùng lúc mấy tiếng cũng được.

use super::{Brief, Pinned};
use crate::air::Room;
use crate::desk::State;
use crate::prelude::*;
use blitz_core::lang::mid;
use blitz_core::wire::{Air, WidgetKind};

const KIND: WidgetKind = WidgetKind::Sound;

fn look(air: Air) -> (&'static str, Word) {
    match air {
        Air::Rain => ("cloud-rain", "sky"),
        Air::Cafe => ("coffee", "coral"),
        Air::Sea => ("waves-horizontal", "mint"),
        Air::Fire => ("flame", "yellow"),
        Air::Forest => ("tree-deciduous", "mint"),
        Air::Fan => ("fan", "grape"),
    }
}

/// Đang phát gì, kể theo thứ tự các ô: "Mưa, quán cà phê".
fn playing(on: &[Air]) -> String {
    let names: Vec<&str> = Air::ALL.into_iter().filter(|a| on.contains(a)).map(Air::label).collect();
    let Some((first, rest)) = names.split_first() else { return t!("Đang im lặng").into() };
    rest.iter().fold((*first).to_owned(), |all, name| format!("{all}, {}", mid(name)))
}

/// Những tiếng đang bật.
fn on(s: State) -> Memo<Vec<Air>> {
    Memo::new(move |_| s.app.local.with(|l| l.airs.clone()))
}

/// Cái loa. Widget này hiện được ở nhiều chỗ cùng lúc, trong thanh của mọi màn hình lẫn ngoài desktop, nên tiếng không đi
/// theo bản nào của nó: chỉ cửa sổ trên của màn hình chính phát. Nhờ vậy đóng thanh lại thì tiếng vẫn còn, và không tiếng
/// nào kêu hai lần.
pub fn speaker(s: State) {
    let first = Memo::new(move |_| s.stage.with(|stage| stage.primary && !stage.low));
    let live = Memo::new(move |_| first.get() && s.widget(KIND).on);
    let on = on(s);
    let room = StoredValue::new_local(Room::default());
    let hush = move || s.app.set_local(|l| l.airs.clear());
    Effect::new(move |_| {
        let want = if live.get() { on.get() } else { Vec::new() };
        if let Some(Err(_)) = room.try_update_value(|r| r.play(&want)) {
            hush();
            s.app.say(t!("Máy chưa phát được tiếng. Bạn thử lại nhé."));
        }
    });
    // Tắt widget thì im hẳn, bật lại không tự kêu lên.
    Effect::new(move |_| {
        if first.get() && !live.get() && on.with(|l| !l.is_empty()) {
            hush();
        }
    });
    Effect::new(move |_| {
        let Some((_, over)) = s.app.pomo.get() else { return };
        if over.is_work() && untrack(|| live.get() && s.widget(KIND).options.hush && !on.get().is_empty()) {
            hush();
        }
    });
    // Chọn tiếng khác trong Cài đặt thì nghe thử được ngay.
    let chosen = Memo::new(move |_| s.widget(KIND).options.air);
    Effect::new(move |was: Option<Air>| {
        let air = chosen.get();
        if was.is_some_and(|w| w != air) && untrack(|| live.get() && !on.get().contains(&air)) {
            s.app.set_local(|l| l.airs = vec![air]);
        }
        air
    });
    on_cleanup(move || {
        room.try_update_value(|r| r.play(&[]));
    });
}

#[component]
pub fn AirPin() -> impl IntoView {
    let s = State::here();
    let on = on(s);
    let head = s.head(KIND);
    let brief = calc(move || Brief { text: on.with(|l| playing(l)), ..Brief::of(KIND) });
    let hush = calc(move || s.widget(KIND).options.hush);
    let tile = move |air: Air| {
        let (icon, hue) = look(air);
        let lit = calc(move || on.with(|l| l.contains(&air)));
        let paint = move |yes: &'static str, no: &'static str| calc(move || if lit.get() { yes } else { no });
        let (bg, rim) = (paint("var(--face)", "var(--paper)"), paint("var(--edge)", "var(--line)"));
        let (fill, ink) = (paint("var(--paper)", "var(--light)"), paint("var(--hink)", "var(--ink-2)"));
        let press = move |_: ev::MouseEvent| {
            // Đổi cả hai ô trong một lần lưu, để cái loa không tưởng là vừa chọn tiếng khác trong Cài đặt.
            s.app.set_local(|l| {
                if l.airs.contains(&air) {
                    l.airs.retain(|a| *a != air);
                } else {
                    l.airs.push(air);
                    l.change(KIND, |w| w.options.air = air);
                }
            });
        };
        view! {
            <button type="button" on:click=press aria-pressed=at!(lit) data-hue=hue style=css!("margin: 0; padding: 0; height: 92px; box-sizing: border-box; border: 2px solid {}; border-bottom-width: 5px; border-radius: 18px; background: {}; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 5px; cursor: pointer; transition: background .16s ease", rim, bg)>
                <Icon icon=icon size=32.0 fill=fill stroke=ink w=2.0 />
                <span style=css!("font: 800 14px/18px Nunito, sans-serif; color: {}", ink)>{air.label()}</span>
            </button>
        }
    };
    view! {
        <Pinned kind=KIND brief=brief>
            <WidgetBox title=KIND.label() icon="headphones" hue="sky" float=head.float pinned=head.pinned on_pin=head.off on_fold=head.fold on_grab=head.grab>
                <div style="display: grid; grid-template-columns: repeat(3, 1fr); gap: 9px">
                    {Air::ALL.into_iter().map(tile).collect_view()}
                </div>
                <div style="margin-top: 13px">
                    <Switch on=hush label=t!("Tắt khi hết lượt") what=KIND.label() on_press=move |_: ev::MouseEvent| s.tune(KIND, |w| w.options.hush = !w.options.hush) />
                </div>
            </WidgetBox>
        </Pinned>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_small_card_names_what_is_playing() {
        assert_eq!(playing(&[]), "Đang im lặng");
        assert_eq!(playing(&[Air::Cafe]), "Quán cà phê");
        assert_eq!(playing(&[Air::Cafe, Air::Rain]), "Mưa, quán cà phê");
    }
}
