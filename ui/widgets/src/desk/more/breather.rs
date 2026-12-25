//! D19. Zét rủ nghỉ: ngồi liền trước máy lâu quá thì Zét tới rủ vươn vai một phút. Đang gõ thì nó ngồi im chờ.

use crate::desk::State;
use crate::desk::state::pops;
use crate::prelude::*;
use blitz_core::remind::is_quiet;
use blitz_core::time::MINUTE_MS as MINUTE;
use serde_json::json;

type Point = (f64, f64);

/// Ngồi liền chừng này thì rủ nghỉ.
const LONG: Millis = 50 * MINUTE;
/// Không chạm máy chừng này là đã đứng dậy đi đâu đó, tức là nghỉ rồi.
const AWAY: Millis = 4 * MINUTE;
/// "Để sau" là bấy lâu nữa.
const LATER: Millis = 20 * MINUTE;
/// Ngừng tay chừng này thì mới hỏi.
const STILL: Millis = 5_000;
/// Hỏi mà không ai trả lời thì tự thôi, coi như để sau.
const PATIENCE: Millis = 2 * MINUTE;
/// Hỏi máy mỗi bấy nhiêu mili giây; lúc Zét đang chờ thì hỏi dày hơn, để thấy được lúc ngừng tay.
const SLOW: u64 = 25_000;
const FAST: u64 = 2_500;
/// Lượt vươn vai, và câu khen sau đó.
const REST: u64 = 60_000;
const PRAISE: u64 = 4_500;

/// Bề ngang của Zét ở đây, và khoảng từ giữa hai chân nó tới mép phải màn hình.
const ZET: f64 = 104.0;
const HOME: f64 = 108.0;
/// Bong bóng: bề ngang, và cao hơn chân Zét bao nhiêu.
const TALK: (f64, f64) = (300.0, 136.0);

#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Doing {
    #[default]
    Gone,
    Wait,
    Ask,
    Rest,
    Praise,
}

/// Lần ngồi liền trước máy này.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Sit {
    since: Millis,
    /// Lần hỏi máy gần nhất.
    seen: Millis,
    /// Đã hẹn để sau, tới lúc này mới hỏi lại.
    after: Millis,
    asked: Option<Millis>,
}

impl Sit {
    fn new(now: Millis) -> Sit {
        Sit { since: now, seen: now, after: now, asked: None }
    }

    /// Vừa hỏi máy: `idle` là không ai chạm máy bao lâu rồi. `quiet` là lúc này không nên rủ, nhưng giờ ngồi vẫn được đếm.
    fn look(&mut self, now: Millis, idle: Millis, quiet: bool) -> Doing {
        // Hai lần hỏi cách nhau quá xa là máy vừa ngủ dậy, người dùng cũng đã đi đâu đó.
        let slept = now - self.seen >= AWAY;
        self.seen = now;
        if slept || idle >= AWAY {
            *self = Sit::new(now);
            return Doing::Gone;
        }
        if quiet || now < self.since + LONG || now < self.after {
            self.asked = None;
            return Doing::Gone;
        }
        match self.asked {
            Some(at) if now - at >= PATIENCE => {
                self.later(now);
                Doing::Gone
            }
            // Đã đứng lên hỏi thì đứng yên đó: tay vừa cầm chuột để bấm trả lời cũng là chạm máy.
            Some(_) => Doing::Ask,
            None if idle >= STILL => {
                self.asked = Some(now);
                Doing::Ask
            }
            None => Doing::Wait,
        }
    }

    fn later(&mut self, now: Millis) {
        (self.after, self.asked) = (now + LATER, None);
    }
}

/// Giữa hai chân Zét ở đâu, tính từ mép trái. `zet` là chỗ đứng và cỡ của Zét trên desktop: nó đang chiếm góc này thì
/// đứng ngay bên trái nó.
fn stand_at((wide, tall): Point, zet: Option<(Point, Point)>) -> f64 {
    let home = wide - HOME;
    match zet {
        Some(((x, y), (w, _))) if y > tall - TALK.1 * 2.0 && (x - home).abs() < (w + ZET) / 2.0 => x - (w + ZET) / 2.0 - 8.0,
        _ => home,
    }
}

#[derive(Clone, Copy)]
struct Bench {
    s: State,
    sit: StoredValue<Sit>,
    doing: RwSignal<Doing>,
    /// Đang nghỉ Pomodoro, đang giờ yên lặng, hoặc đang có lời nhắc.
    quiet: Memo<bool>,
}

impl Bench {
    /// Hỏi máy một lần rồi tự hẹn lần sau.
    fn beat(self) {
        spawn_local(async move {
            let idle = api::idle().await.unwrap_or(0);
            // Widget có thể đã tắt trong lúc đợi.
            if self.sit.is_disposed() {
                return;
            }
            let (now, quiet) = (self.s.app.now().now, self.quiet.get_untracked());
            let next = self.sit.try_update_value(|sit| sit.look(now, Millis::from(idle) * 1_000, quiet)).unwrap_or_default();
            let was = self.doing.get_untracked();
            if was != next && !matches!(was, Doing::Rest | Doing::Praise) {
                self.doing.set(next);
            }
            self.s.later("sit", if next == Doing::Gone { SLOW } else { FAST }, move || self.beat());
        });
    }

    fn rest(self) {
        self.sit.set_value(Sit::new(self.s.app.now().now));
        self.doing.set(Doing::Rest);
        self.s.later("breathe", REST, move || {
            self.doing.set(Doing::Praise);
            self.s.later("breathe", PRAISE, move || self.doing.set(Doing::Gone));
        });
    }

    fn put_off(self) {
        let now = self.s.app.now().now;
        self.sit.update_value(|sit| sit.later(now));
        self.doing.set(Doing::Gone);
    }
}

#[component]
pub fn Breather() -> impl IntoView {
    let s = State::here();
    let resting = s.app.memo(|d, clock| is_quiet(d.prefs().hush, clock.minute()) || d.pomo_now().is_some_and(|p| !p.kind.is_work()));
    let quiet = Memo::new(move |_| resting.get() || !pops(s.app) || s.card.with(Option::is_some) || s.loud.with(Option::is_some));
    let doing = RwSignal::new(Doing::Gone);
    let b = Bench { s, sit: StoredValue::new(Sit::new(s.app.now().now)), doing, quiet };
    b.beat();
    on_cleanup(move || {
        s.stop("sit");
        s.stop("breathe");
    });

    let is = move |what: Doing| calc(move || doing.get() == what);
    let (asks, rests, praises) = (is(Doing::Ask), is(Doing::Rest), is(Doing::Praise));
    let here = calc(move || doing.get() != Doing::Gone && !quiet.get());
    let talks = calc(move || here.get() && doing.get() != Doing::Wait);
    // Bong bóng hiện hay ẩn thì vùng nhận chuột phải đo lại.
    Effect::new(move |_| {
        talks.track();
        doing.track();
        untrack(|| s.redraw());
    });

    let x = Memo::new(move |_| {
        let stage = s.stage.get();
        stand_at((stage.w(), stage.h()), s.has_zet().then(|| (s.feet(), s.zet_size())))
    });
    let body = calc(move || {
        // Ngồi thì lùn xuống, rủ thì vươn dài ra, nghỉ thì thở đều.
        let pose = match doing.get() {
            Doing::Ask => "transform: scale(.92, 1.16) rotate(4deg)",
            Doing::Rest => "animation: pet-breathe 5s ease-in-out infinite",
            Doing::Praise => "transform: none",
            _ => "transform: scale(.97, .8)",
        };
        format!("display: block; transform-origin: 50% 100%; transition: transform .35s ease; {pose}")
    });
    let mood = calc(move || match doing.get() {
        Doing::Ask => "wave",
        Doing::Praise => "happy",
        _ => "idle",
    });
    let spot = calc(move || format!("position: absolute; z-index: 44; left: {}px; bottom: {}px; pointer-events: none", x.get() - ZET / 2.0, s.floor.get()));
    let left = calc(move || s.stage.get().fit_x(x.get() + 78.0 - TALK.0, TALK.0));
    let lift = calc(move || s.floor.get() + TALK.1);
    let tail = calc(move || (x.get() - left.get() - 8.0).clamp(20.0, TALK.0 - 40.0));
    let wide = TALK.0;

    let bar = NodeRef::<html::Div>::new();
    Effect::new(move |_| {
        if let Some(el) = bar.get() {
            let easing = if calm_motion() { "steps(6, end)" } else { "linear" };
            let _ = animate(&el, json!([{ "transform": "scaleX(0)" }, { "transform": "scaleX(1)" }]), json!({ "duration": REST, "easing": easing, "fill": "forwards" }));
        }
    });
    view! {
        <Show when=yes!(here)>
            <span style=spot>
                <span style="display: block; animation: wg-rise .4s ease both">
                    <span style=body>
                        <Zet size=ZET mood=mood />
                    </span>
                </span>
            </span>
        </Show>
        <Show when=yes!(talks)>
            <div class="hit" role="status" style=move || format!("position: absolute; z-index: 45; left: {}px; bottom: {}px; width: {wide}px", left.get(), lift.get())>
                <div data-hue="yellow" style="position: relative; box-sizing: border-box; padding: 13px 16px 15px; background: var(--paper); border: 3px solid var(--fill); border-radius: 20px; color: var(--ink); font: 800 17px/22px Nunito, sans-serif; animation: wg-rise .3s ease both">
                    <Show when=yes!(asks)>
                        <div>{t!("Vươn vai với mình không?")}</div>
                        <div style="margin-top: 10px; display: flex; gap: 8px">
                            <Button label=t!("Nghỉ 1 phút") kind="primary" hue="mint" on_press=move |_: ev::MouseEvent| b.rest() />
                            <Button label=t!("Để sau" @ "nút") kind="plain" hue="mint" on_press=move |_: ev::MouseEvent| b.put_off() />
                        </div>
                    </Show>
                    <Show when=yes!(rests)>
                        <div>{t!("Đứng lên, vươn vai rồi nhìn ra xa một chút nhé.")}</div>
                        <div data-hue="mint" style="margin-top: 12px; height: 12px; border-radius: 6px; background: var(--halo); overflow: hidden">
                            <div node_ref=bar style="height: 100%; border-radius: 6px; background: var(--fill); transform: scaleX(0); transform-origin: 0 50%" />
                        </div>
                    </Show>
                    <Show when=yes!(praises)>
                        <div>{t!("Xong rồi, nhẹ người hẳn ra nhỉ!")}</div>
                    </Show>
                    <span aria-hidden="true" style=css!("position: absolute; left: {}px; bottom: -12px; width: 17px; height: 17px; box-sizing: border-box; background: var(--paper); border-right: 3px solid var(--fill); border-bottom: 3px solid var(--fill); rotate: 45deg", tail) />
                </div>
            </div>
        </Show>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Ngồi gõ liền tới phút `to`, hỏi máy nửa phút một lần.
    fn typing(sit: &mut Sit, from: Millis, to: Millis) -> Doing {
        (from * 2..=to * 2).map(|half| sit.look(half * MINUTE / 2, 0, false)).last().unwrap_or_default()
    }

    #[test]
    fn it_waits_for_the_hands_to_stop_before_asking() {
        let mut sit = Sit::new(0);
        assert_eq!(typing(&mut sit, 0, 49), Doing::Gone);
        assert_eq!(typing(&mut sit, 50, 53), Doing::Wait);
        let now = 53 * MINUTE + 5_000;
        assert_eq!(sit.look(now, STILL, false), Doing::Ask);
        assert_eq!(sit.look(now + 3_000, 0, false), Doing::Ask, "tay cầm chuột để trả lời thì Zét vẫn đứng đó");
    }

    #[test]
    fn later_means_twenty_minutes_and_so_does_no_answer() {
        let mut sit = Sit::new(0);
        typing(&mut sit, 0, 50);
        sit.later(50 * MINUTE);
        assert_eq!(typing(&mut sit, 50, 69), Doing::Gone);
        assert_eq!(typing(&mut sit, 70, 70), Doing::Wait);
        assert_eq!(sit.look(70 * MINUTE + STILL, STILL, false), Doing::Ask);
        assert_eq!(typing(&mut sit, 71, 72), Doing::Ask);
        assert_eq!(typing(&mut sit, 73, 90), Doing::Gone);
    }

    #[test]
    fn leaving_the_desk_or_closing_the_laptop_counts_as_a_rest() {
        let mut sit = Sit::new(0);
        typing(&mut sit, 0, 45);
        assert_eq!(sit.look(45 * MINUTE + 30_000, AWAY, false), Doing::Gone);
        assert_eq!(typing(&mut sit, 46, 90), Doing::Gone);
        let mut sit = Sit::new(0);
        typing(&mut sit, 0, 49);
        assert_eq!(typing(&mut sit, 120, 169), Doing::Gone);
        assert_eq!(typing(&mut sit, 170, 170), Doing::Wait);
    }

    #[test]
    fn quiet_times_hold_the_question_but_not_the_clock() {
        let mut sit = Sit::new(0);
        typing(&mut sit, 0, 51);
        assert_eq!(sit.look(51 * MINUTE + STILL, STILL, true), Doing::Gone);
        assert_eq!(typing(&mut sit, 52, 52), Doing::Wait);
    }

    #[test]
    fn it_never_stands_on_the_other_zet() {
        let stage = (1440.0, 860.0);
        assert_eq!(stand_at(stage, None), 1332.0);
        assert_eq!(stand_at(stage, Some(((400.0, 860.0), (102.0, 98.0)))), 1332.0);
        let x = stand_at(stage, Some(((1333.0, 860.0), (102.0, 98.0))));
        assert!(x + ZET / 2.0 <= 1333.0 - 51.0);
    }
}
