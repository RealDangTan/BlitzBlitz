//! D29. Đảo nhỏ ở mép dưới: một dải đảo đứng trên taskbar cùng thú thật của người dùng, chỉ để ngắm.

use crate::desk::State;
use crate::prelude::*;
use blitz_core::isle::{Member, Scene, scene, species};
use blitz_core::wire::WidgetKind;

const KIND: WidgetKind = WidgetKind::Strip;
/// Dải đảo rộng và cao bao nhiêu, như trên bản vẽ.
const SIZE: (f64, f64) = (560.0, 150.0);
/// Đất chỉ đủ chỗ cho chừng này con.
const MOST: usize = 5;
/// Thú đứng quanh điểm này, cách nhau nhiều nhất và trải ra rộng nhất chừng này.
const MIDDLE: f64 = 285.0;
const STEP: f64 = 107.0;
const SPREAD: f64 = 290.0;
/// Chân thú chạm đất ở độ cao này của dải đảo, và ở phần này của khung vẽ con thú.
const GROUND: f64 = 104.0;
const FEET: f64 = 0.955;
/// Bề ngang của thẻ con.
const SMALL: f64 = 200.0;

#[derive(Clone, Debug, Default, PartialEq)]
struct One {
    id: Id,
    name: String,
    /// Để vẽ đúng tuổi, dạng và đồ nó đeo.
    m: Member,
    x: f64,
}

fn called(m: &Member) -> String {
    match m.pet.name.as_str() {
        "" => species(&m.pet.sp).map_or("", |s| t!(s.name)).to_owned(),
        name => name.to_owned(),
    }
}

/// Những con đang ở nhà, trừ đội đang đi xa. Đông quá thì mấy con nở sau được đứng.
fn crowd(s: &Scene) -> Vec<One> {
    let away = |m: &Member| !s.back && s.trip.as_ref().is_some_and(|t| t.crew.contains(&m.pet.id));
    let home: Vec<&Member> = s.pets.iter().filter(|m| !away(m)).collect();
    let shown = &home[home.len().saturating_sub(MOST)..];
    let gaps = shown.len().saturating_sub(1) as f64;
    let step = (SPREAD / gaps.max(1.0)).min(STEP);
    let one = |(i, m): (usize, &&Member)| One {
        id: m.pet.id.clone(),
        name: called(m),
        m: (*m).clone(),
        x: MIDDLE + (i as f64 - gaps / 2.0) * step,
    };
    shown.iter().enumerate().map(one).collect()
}

#[component]
pub fn IsleShore() -> impl IntoView {
    let s = State::here();
    let pets = s.app.memo(|d, clock| scene(d, clock).map(|s| crowd(&s)).unwrap_or_default());
    let small = Memo::new(move |_| s.widget(KIND).fold);
    let big = calc(move || !small.get());
    let open = RwSignal::new(false);
    // Nút nở ra hay cả dải thu nhỏ thì vùng nhận chuột phải đo lại.
    Effect::new(move |_| {
        small.track();
        open.track();
        untrack(|| s.redraw());
    });

    let bottom = calc(move || s.floor.get() + 2.0);
    let shut = calc(move || !open.get());
    let playing = calc(move || {
        let isle = s.widget(WidgetKind::Isle);
        isle.on && isle.desk
    });
    let play = move |_: ev::MouseEvent| {
        open.set(false);
        if playing.get_untracked() {
            s.unpin(WidgetKind::Isle);
        } else {
            s.tune(WidgetKind::Isle, |w| (w.on, w.desk, w.edge) = (true, true, None));
        }
    };
    let play_label = calc(move || if playing.get() { t!("Cất Đảo nhỏ") } else { t!("Mở Đảo nhỏ") });
    let fold = move |_: ev::MouseEvent| {
        open.set(false);
        s.fold(KIND, true);
    };
    let off = move |_: ev::MouseEvent| s.unpin(KIND);

    let text = calc(move || {
        pets.with(|l| match l.as_slice() {
            [] => t!("Đảo đang vắng").to_owned(),
            [one] => one.name.clone(),
            more => {
                let n = more.len();
                t!("{n} bạn trên đảo", n)
            }
        })
    });
    let first = calc(move || pets.with(|l| l.first().map(|p| p.m.pet.sp.clone()).unwrap_or_default()));
    let young = calc(move || pets.with(|l| l.first().map_or("baby", |p| p.m.stage())));
    let sign = calc(move || if first.with(String::is_empty) { "tree-palm" } else { "" });
    let (wide, tall) = SIZE;
    view! {
        <Show when=yes!(big)>
            <div data-widget=KIND.label() style=css!("position: absolute; z-index: 10; left: 50%; bottom: {}px; width: 560px; height: 150px; margin-left: -280px; pointer-events: none", bottom)>
                <svg aria-hidden="true" width=wide height=tall viewBox="0 0 560 150" style="position: absolute; inset: 0; display: block; overflow: visible">
                    <path d={"M22 128Q30 104 92 100H468Q530 104 538 128Q540 150 500 150H60Q20 150 22 128Z"} fill="#e0a800" />
                    <path d={"M22 122Q30 98 92 94H468Q530 98 538 122Q540 144 500 144H60Q20 144 22 122Z"} fill="#ffe270" />
                    <path d={"M46 108Q64 78 140 80Q210 58 300 76Q400 62 452 80Q508 82 516 108Q470 124 280 124Q90 124 46 108Z"} fill="#5fdd9d" />
                    <path d={"M46 108Q90 124 280 124Q470 124 516 108Q510 134 280 134Q56 134 46 108Z"} fill="#2fb873" />
                    <g transform="translate(88 96)">
                        <rect x={"-6"} y={"-44"} width={"12"} height={"46"} rx={"5"} fill="#a0673a" />
                        <circle cx={"0"} cy={"-58"} r={"26"} fill="#2fb873" />
                        <circle cx={"0"} cy={"-62"} r={"26"} fill="#6cd9a0" />
                        <circle cx={"-9"} cy={"-68"} r={"6"} fill="#97eac0" />
                    </g>
                    <g transform="translate(478 100)">
                        <path d={"M-16 0V-22L0-38L16-22V0z"} fill="#ff8a65" />
                        <path d={"M-22-20L0-42L22-20z"} fill="#e0603a" />
                        <rect x={"-6"} y={"-14"} width={"12"} height={"14"} rx={"4"} fill="#571a05" />
                    </g>
                </svg>
                <Each list=pets key=|_, p| p.id.clone() let:p>
                    {
                        let size = calc(move || if p.with(|p| p.m.adult()) { 80.0 } else { 60.0 });
                        let spot = calc(move || {
                            let size = size.get();
                            format!("position: absolute; left: {}px; top: {}px; transition: left .5s ease", p.with(|p| p.x) - size / 2.0, GROUND - size * FEET)
                        });
                        let flip = calc(move || p.with(|p| p.x > MIDDLE));
                        let stage = calc(move || p.with(|p| p.m.stage()));
                        view! {
                            <span style=spot>
                                <Pet sp=sig!(p.m.pet.sp) stage=stage form=sig!(p.m.pet.form) wear=sig!(p.m.pet.wear) flip=flip size=size />
                            </span>
                        }
                    }
                </Each>
                <div class="hit" style="position: absolute; right: 12px; bottom: 6px; display: flex; border: 2px solid var(--line-2); border-radius: 14px; background: var(--paper); pointer-events: auto">
                    <Show when=yes!(open)>
                        <IconButton icon="tree-palm" label=play_label kind="plain" size=36.0 glyph=19.0 w=2.0 on_press=play />
                        <IconButton icon="minus" label=t!("Thu nhỏ {}", KIND.label()) kind="plain" size=36.0 glyph=18.0 w=3.0 on_press=fold />
                        <IconButton icon="x" label=t!("Tắt {}", KIND.label()) kind="plain" size=36.0 glyph=18.0 w=2.4 on_press=off />
                        <IconButton icon="chevron-right" label=t!("Đóng") kind="plain" size=36.0 glyph=18.0 w=2.4 on_press=move |_: ev::MouseEvent| open.set(false) />
                    </Show>
                    <Show when=yes!(shut)>
                        <IconButton icon="ellipsis" label=t!("Tùy chọn {}", KIND.label()) kind="plain" size=36.0 glyph=18.0 w=2.4 on_press=move |_: ev::MouseEvent| open.set(true) />
                    </Show>
                </div>
            </div>
        </Show>
        <Show when=yes!(small)>
            <div class="hit" style=move || format!("position: absolute; z-index: 11; left: 50%; bottom: {}px; width: {SMALL}px; margin-left: {}px", bottom.get() + 8.0, -SMALL / 2.0)>
                <WidgetMini icon=sign hue="mint" text=text hint=t!("Bấm để mở ra") on_press=move |_: ev::MouseEvent| s.fold(KIND, false)>
                    <Show when=yes!(first)>
                        <Pet sp=first stage=young size=36.0 />
                    </Show>
                </WidgetMini>
            </div>
        </Show>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use blitz_core::model::{Pet as Beast, Trip};

    fn home(n: usize) -> Scene {
        let one = |i: usize| Member { pet: Beast { id: format!("p{i}"), name: format!("Bé {i}"), ..Beast::default() }, ..Member::default() };
        Scene { pets: (0..n).map(one).collect(), ..Scene::default() }
    }

    #[test]
    fn three_pets_stand_where_the_drawing_puts_them() {
        assert_eq!(crowd(&home(3)).iter().map(|p| p.x).collect::<Vec<_>>(), [178.0, 285.0, 392.0]);
        assert_eq!(crowd(&home(1))[0].x, MIDDLE);
        assert!(crowd(&home(0)).is_empty());
    }

    #[test]
    fn a_crowd_stays_on_the_grass_and_shows_the_newest() {
        let seen = crowd(&home(8));
        assert_eq!((seen.len(), seen[0].name.as_str()), (MOST, "Bé 3"));
        assert!(seen[0].x >= 140.0 && seen[MOST - 1].x <= 430.0);
    }

    #[test]
    fn the_crew_is_missing_until_it_comes_back() {
        let trip = Some(Trip { crew: vec!["p1".into()], ..Trip::default() });
        let away = Scene { trip, ..home(3) };
        assert_eq!(crowd(&away).iter().map(|p| p.name.as_str()).collect::<Vec<_>>(), ["Bé 0", "Bé 2"]);
        assert_eq!(crowd(&Scene { back: true, ..away }).len(), 3);
    }
}
