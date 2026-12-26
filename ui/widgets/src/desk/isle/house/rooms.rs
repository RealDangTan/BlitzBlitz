//! Đồ trong bốn phòng, mỗi phòng một động tác tay: kéo món ăn vào miệng, quăng bóng, chà rồi xả, kéo dây đèn. Động tác
//! nào cũng có cách bấm hoặc phím Enter làm thay.

use super::*;
use blitz_core::isle::{Course, Taste};
use kit::sort::every_frame;

/// Món cách miệng chừng này thì nó há ra, chừng này thì ăn được.
const NEAR: f64 = 118.0;
const BITE: f64 = 74.0;
/// Nhiều nhất bấy nhiêu bọt, và từ bấy nhiêu bọt thì tắm xong là sạch hẳn.
const FOAM_MOST: usize = 45;
const FOAM_GOOD: usize = 14;
/// Sàn phòng chơi, trọng lực và cỡ quả bóng.
const FLOOR: f64 = 352.0;
const FALL: f64 = 1500.0;
const BALL: f64 = 24.0;
/// Mỗi lượt quăng nó đội được nhiều nhất bấy nhiêu lần. Bạn bấm bóng đang bay thì nó hăng lên, thêm được mấy lần.
const BREATH: i64 = 14;
const CHEER: i64 = 3;

const SOAP: &str = r##"<svg aria-hidden="true" width="56" height="34" viewBox="0 0 56 34" style="display:block;overflow:visible"><rect x="2" y="6" width="52" height="28" rx="13" fill="#d05a90"/><rect x="2" y="2" width="52" height="28" rx="13" fill="#ff9cc7"/><rect x="13" y="9" width="30" height="13" rx="6.5" fill="#ffc9e0"/><circle cx="48" cy="-2" r="6" fill="#ffffff" stroke="#b9dcf0" stroke-width="2"/><circle cx="38" cy="-5" r="4" fill="#ffffff" stroke="#b9dcf0" stroke-width="2"/></svg>"##;
const RAIN: &str = r##"<svg aria-hidden="true" width="64" height="58" viewBox="0 0 64 58" style="display:block;overflow:visible"><path d="M32 2V22" stroke="#e0a800" stroke-width="10" stroke-linecap="round"/><path d="M32 2V20" stroke="#ffd21f" stroke-width="7" stroke-linecap="round"/><path d="M6 44Q6 20 32 20T58 44Z" fill="#e0a800"/><path d="M6 41Q6 17 32 17T58 41Z" fill="#ffd21f"/><rect x="2" y="38" width="60" height="10" rx="5" fill="#b98500"/><path d="M16 32q3-7 10-9" stroke="#fff3b8" stroke-width="4" stroke-linecap="round" fill="none"/></svg>"##;
const POOP: &str = r##"<svg aria-hidden="true" width="48" height="46" viewBox="0 0 48 46" style="display:block;overflow:visible"><path d="M6 36q-4 9 6 9h24q10 0 6-9q-2-6-8-6q2-9-6-10q0-8-8-12q1 8-5 11q-6 3-4 11q-4 0-5 6Z" fill="#6d4520"/><path d="M6 33q-4 9 6 9h24q10 0 6-9q-2-6-8-6q2-9-6-10q0-8-8-12q1 8-5 11q-6 3-4 11q-4 0-5 6Z" fill="#a5773f"/><path d="M13 35q9 4 20 0M17 26q6 3 12 0" stroke="#7d5427" stroke-width="3" stroke-linecap="round" fill="none"/><path d="M20 6Q21-5 31-6Q31 4 20 6Z" fill="#5fdd9d"/></svg>"##;
pub(super) const BALL_ART: &str = r##"<svg aria-hidden="true" width="48" height="48" viewBox="0 0 48 48" style="display:block"><circle cx="24" cy="25" r="22" fill="#c23a22"/><circle cx="24" cy="22" r="21" fill="#ff6a4d"/><path d="M4.5 15Q24 30 43.5 15M8 35.5Q24 20 40 35.5" fill="none" stroke="#ffffff" stroke-width="4"/><path d="M12 11q4-5 10-6" stroke="#ffc2b3" stroke-width="4" stroke-linecap="round" fill="none"/></svg>"##;

const BARE: &str = "padding: 0; border: 0; background: transparent; cursor: grab; touch-action: none";

impl Den {
    // ---- Bếp

    /// Đưa món này lại gần thì nó há miệng, trừ khi đang no căng.
    fn mouth_for(self, food: &Food) -> &'static str {
        let taste = self.house.with_untracked(|h| h.taste(food, 1));
        if taste == Taste::Full { "no-cang" } else { "ha-mieng" }
    }

    fn grab_food(self, e: ev::PointerEvent, food: &'static Food) {
        if e.button() != 0 {
            return;
        }
        self.calm_down();
        self.fly.set(false);
        self.hand.set(self.point(e.client_x(), e.client_y()));
        self.held.set(Held::Food(food));
        let to_mouth = move |p: Point| {
            let s = self.here();
            (p.0 - s.cx).hypot(p.1 - s.mouth)
        };
        let go = move |p: Point, _| {
            self.hand.set(p);
            let mood = if to_mouth(p) < NEAR { self.mouth_for(food) } else { "" };
            if self.mood.get_untracked() != mood {
                self.mood.set(mood);
            }
        };
        let end = move |p: Option<Point>, moved| {
            self.held.set(Held::Nothing);
            self.calm_down();
            if moved && p.is_some_and(|p| to_mouth(p) < BITE) {
                self.eat(food);
            }
        };
        self.drag(&e, go, end);
    }

    /// Bấm thì món tự bay từ quầy tới miệng.
    fn offer(self, e: &ev::MouseEvent, food: &'static Food) {
        if !self.pressed(e) || self.held.get_untracked() != Held::Nothing {
            return;
        }
        let r = event_target::<web_sys::Element>(e).get_bounding_client_rect();
        let from = self.point((r.left() + r.width() / 2.0) as i32, (r.top() + r.height() / 2.0) as i32);
        let s = self.here();
        self.stop("mood");
        self.fly.set(false);
        self.hand.set(from);
        self.held.set(Held::Food(food));
        self.mood.set(self.mouth_for(food));
        self.wait("fly", 40, move || {
            self.fly.set(true);
            self.hand.set((s.cx, s.mouth));
            self.wait("fly", 340, move || {
                self.fly.set(false);
                self.held.set(Held::Nothing);
                self.calm_down();
                self.eat(food);
            });
        });
    }

    fn eat(self, food: &'static Food) {
        let energy = self.v.peek(|s| s.energy);
        let (pet, taste) = self.house.with_untracked(|h| (h.pet.clone(), h.taste(food, energy)));
        let play = Play::Feed { pet, food: food.code.to_owned() };
        let (name, dish) = (self.name(), t!(food.name));
        match taste {
            Taste::Hates => {
                self.tell(t!("{name} chê {dish}. Cất lại đĩa vậy.", name, dish));
                self.show("che", 1500, || {});
                self.send(play, |_| {});
            }
            Taste::Full => {
                self.tell(t!("{name} no căng rồi. Đồ vặt thì vẫn còn chỗ.", name));
                self.show("no-cang", 1500, || {});
            }
            Taste::Bored => {
                self.tell(t!("Ăn mãi một món, nó ngán rồi."));
                self.act_out(&[("quay-lung", 1300), ("liec", 900)], "", || {});
            }
            Taste::Enough => {
                self.tell(t!("Hôm nay ăn đủ món ngon rồi. Mai lại có."));
                self.show("no-cang", 1500, || {});
            }
            Taste::NoEnergy => {
                self.tell(t!("Món ngon cần 1 năng lượng."));
                self.show("lech", 1200, || {});
            }
            Taste::Fine | Taste::Crave | Taste::Love => {
                let new = self.v.app.peek(|d| !d.cares.values().any(|c| c.item == food.code) && !d.meals.values().any(|m| m.food == food.code));
                let was = untrack(|| self.stage());
                self.young.set(was);
                self.stop("mood");
                self.mood.set("nhai");
                self.play_note(sound::munch);
                self.send(play, move |rare| self.wait("mood", 1500, move || self.fed(food, taste, new, was, rare)));
            }
        }
    }

    /// Nuốt xong rồi thì nó thế nào.
    fn fed(self, food: &'static Food, taste: Taste, new: bool, was: &'static str, rare: Option<&'static Moment>) {
        self.calm_down();
        let (stage, name) = (untrack(|| self.stage()), self.name());
        if stage != was {
            self.bits(false, 5, None);
            if stage == "adult" {
                let form = self.who.with_untracked(|m| isle::form(&m.pet.form));
                self.tell_as(t!("{name} lớn rồi! Dạng {}", name, t!(form.name)), t!(form.line).to_owned());
            } else {
                self.tell_as(t!("{name} cao thêm rồi!", name), t!("Từ giờ, cách bạn chăm sẽ quyết định nó lớn thành dạng nào.").to_owned());
            }
            self.act_out(&[("mung", 2600), ("mua", 1800)], "phao", move || {
                if let Some(m) = rare {
                    self.moment(m);
                }
            });
            return;
        }
        if let Some(m) = rare {
            return self.moment(m);
        }
        match taste {
            Taste::Crave => {
                self.bits(true, 3, None);
                self.tell_as(t!("Đúng món nó đang thèm!").to_owned(), t!(food.line).to_owned());
                self.act_out(&[("mung", 1100), ("mua", 1200)], "", || {});
            }
            Taste::Love => {
                self.bits(false, 3, None);
                self.tell_as(t!("{} là món ruột của nó!", t!(food.name)), t!(food.line).to_owned());
                self.show("mung", 1700, || {});
            }
            _ => {
                if new || chance(0.3) {
                    self.tell(t!(food.line));
                }
                self.show("vui", 900, || {});
            }
        }
    }

    // ---- Phòng tắm

    fn in_body(self, p: Point) -> bool {
        let s = self.here();
        ((p.0 - s.cx) / (48.0 * s.k)).powi(2) + ((p.1 - s.face) / (58.0 * s.k)).powi(2) < 1.0 && p.1 < 292.0
    }

    fn rub(self, p: Point) {
        let cx = self.here().cx;
        let n = self.foam.with_untracked(Vec::len);
        let taken = self.foam.with_untracked(|all| all.iter().any(|f| (f.x + cx - p.0).hypot(f.y - p.1) < 13.0));
        if n >= FOAM_MOST || taken || !self.in_body(p) {
            return;
        }
        // Rải lệch đi một chút cho bọt không xếp thành hàng.
        let off = |by: usize| ((n * by) % 9) as f64 - 4.0;
        self.foam.update(|all| all.push(Foam { x: p.0 - cx + off(7), y: p.1 + off(5), r: 9.0 + ((n * 5) % 9) as f64 }));
        self.hidden.update_value(|h| h.most = h.most.max(n + 1));
        self.mood.set("lim-dim");
    }

    /// Nước rơi trúng bọt nào thì bọt đó trôi. Hết bọt là tắm xong.
    fn rinse(self, p: Point) {
        let cx = self.here().cx;
        let mut hit = 0;
        self.foam.update(|all| {
            all.retain(|f| {
                let gone = hit < 2 && (f.x + cx - p.0).abs() < 34.0 && f.y > p.1;
                hit += usize::from(gone);
                !gone
            });
        });
        if hit == 0 {
            return;
        }
        self.mood.set("giu-nuoc");
        if !self.foam.with_untracked(Vec::is_empty) {
            return;
        }
        let most = self.hidden.try_update_value(|h| std::mem::take(&mut h.most)).unwrap_or_default();
        self.stop("pour");
        self.held.set(Held::Nothing);
        self.bits(false, 4, None);
        self.care(CareAct::Wash, "", if most >= FOAM_GOOD { 100 } else { 25 }, move |rare| match rare {
            Some(m) => self.moment(m),
            None => self.act_out(&[("giu-nuoc", 900), ("mung", 1300)], "", || {}),
        });
    }

    fn grab_tool(self, e: ev::PointerEvent, tool: Held) {
        if e.button() != 0 {
            return;
        }
        self.calm_down();
        self.fly.set(false);
        self.hand.set(self.point(e.client_x(), e.client_y()));
        self.held.set(tool);
        if tool == Held::Rain {
            self.every("pour", 70, move || {
                self.rinse(self.hand.get_untracked());
                self.held.get_untracked() == Held::Rain
            });
        }
        let go = move |p: Point, _| {
            self.hand.set(p);
            if tool == Held::Soap {
                self.rub(p);
            }
        };
        let end = move |_, _| {
            self.stop("pour");
            if self.held.get_untracked() == tool {
                self.held.set(Held::Nothing);
                self.calm_down();
            }
        };
        self.drag(&e, go, end);
    }

    /// Bấm thì xà phòng tự chà theo vòng xoáy, vòi sen tự đưa qua lại.
    fn use_tool(self, e: &ev::MouseEvent, tool: Held) {
        if !self.pressed(e) || self.held.get_untracked() != Held::Nothing {
            return;
        }
        let s = self.here();
        let mut i = 0.0_f64;
        self.fly.set(false);
        self.hand.set((s.cx, if tool == Held::Soap { s.face } else { s.top - 24.0 }));
        self.held.set(tool);
        self.every("pour", 50, move || {
            i += 1.0;
            if tool == Held::Soap {
                let (turn, far) = (i * 2.4, 8.0 + i * 0.95 * s.k);
                let p = (s.cx + turn.cos() * far, s.face - 8.0 + turn.sin() * far);
                self.hand.set(p);
                self.rub(p);
            } else {
                let p = (s.cx + (i / 9.0).sin() * 70.0, s.top - 24.0);
                self.hand.set(p);
                self.rinse(p);
            }
            let more = if tool == Held::Soap { i < 30.0 } else { i < 150.0 && !self.foam.with_untracked(Vec::is_empty) };
            if !more && self.held.get_untracked() == tool {
                self.held.set(Held::Nothing);
                self.calm_down();
            }
            more
        });
    }

    // ---- Phòng ngủ

    fn pull_cord(self) {
        self.stop("lamp");
        self.play_note(sound::pop);
        let asleep = untrack(|| self.asleep());
        if asleep || self.dark.get_untracked() {
            // Bật đèn lên.
            self.dark.set(false);
            self.up.set(asleep);
            self.show("ngap", 1500, || {});
            return;
        }
        self.calm_down();
        let (sleeping, evening, tucked, naps) = self.house.with_untracked(|h| (h.asleep, h.evening, h.tucked, h.naps()));
        if sleeping || (evening && tucked) {
            // Đang giờ ngủ, bạn vừa đánh thức nó một lúc. Tắt đèn thì nó ngủ tiếp.
            self.up.set(false);
        } else if evening || naps {
            let act = if evening { CareAct::Sleep } else { CareAct::Nap };
            let name = self.name();
            self.care(act, "", 0, move |rare| match rare {
                Some(m) => self.moment(m),
                None if evening => self.tell(t!("{name} ngủ ngon nha.", name)),
                None => self.tell(t!("{name} chợp mắt nửa tiếng.", name)),
            });
        } else {
            self.dark.set(true);
            self.wait("lamp", 2300, move || {
                self.dark.set(false);
                self.tell(t!("Nó còn tỉnh lắm, tự bật đèn lên rồi."));
                self.show("doi", 1700, || {});
            });
        }
    }
}

/// Món đang cầm, đi theo tay.
#[component]
pub(super) fn Hand(den: Den) -> impl IntoView {
    let on = calc(move || den.held.get() != Held::Nothing);
    let at = calc(move || {
        let (x, y) = den.hand.get();
        format!("transform: translate({x:.1}px, {y:.1}px); transition: {}", if den.fly.get() { "transform .32s ease" } else { "none" })
    });
    let art = Memo::new(move |_| match den.held.get() {
        Held::Food(f) => format!(r#"<div style="position:absolute;left:-32px;top:-32px;transform:rotate(-8deg)">{}</div>"#, food_svg(f.code, 64.0)),
        Held::Soap => format!(r#"<div style="position:absolute;left:-28px;top:-17px;transform:rotate(-12deg)">{SOAP}</div>"#),
        Held::Rain => {
            let drop = |(i, x): (usize, i32)| format!(r#"<span style="position:absolute;left:{x}px;top:50px;width:5px;height:20px;border-radius:3px;background:#4cc3ff;animation:ph-drop .55s linear {:.2}s infinite"></span>"#, (i as f64 * 0.37) % 0.55);
            let drops: String = [4, 14, 24, 35, 45, 55].into_iter().enumerate().map(drop).collect();
            format!(r#"<div style="position:absolute;left:-32px;top:-30px">{RAIN}{drops}</div>"#)
        }
        Held::Nothing => String::new(),
    });
    view! {
        <Show when=yes!(on)>
            <div aria-hidden="true" style=css!("position: absolute; left: 0; top: 0; z-index: 60; pointer-events: none; {}", at) inner_html=move || art.get() />
        </Show>
    }
}

/// Quầy bếp: ba món của ngăn đang mở, và ba nút ngăn.
#[component]
pub(super) fn Kitchen(den: Den) -> impl IntoView {
    let wide = den.v.wide;
    let first = den.house.with_untracked(|h| if h.want() == Some(FULL) { Course::Full } else { Course::Snack });
    let tab = RwSignal::new(first);
    let foods = Memo::new(move |_| den.house.with(|h| h.menu.iter().copied().filter(|f| f.course == tab.get()).collect::<Vec<_>>()));
    let poor = Memo::new(move |_| den.v.see(|s| s.energy < 1));
    let left = Memo::new(move |_| den.house.with(House::treats_left));
    let (gap, cols, space, font) = if wide { (34, "1fr 1fr 1fr", 5, 14) } else { (22, "1fr .9fr 1.3fr", 2, 13) };
    let tabs = Course::ALL.map(|course| {
        let (name, say) = match course {
            Course::Full => (t!("Món no"), t!("Món no, miễn phí, ăn cho no")),
            Course::Snack => (t!("Đồ vặt"), t!("Đồ vặt, miễn phí, ăn cho vui")),
            Course::Treat => (t!("Món ngon"), t!("Món ngon, 1 năng lượng, ăn để lớn")),
        };
        let on = calc(move || tab.get() == course);
        let paint = calc(move || if on.get() { "border: 2px solid #8a4f1d; background: #ffd9a8" } else { "border: 2px solid #c27c3e; background: #e8a963" });
        view! {
            <button type="button" role="radio" aria-checked=at!(on) aria-label=say title=say on:click=move |_| tab.set(course)
                style=move || format!("height: 32px; box-sizing: border-box; padding: 0; {}; border-radius: 10px; display: flex; align-items: center; justify-content: center; gap: {space}px; font: 800 {font}px/1 Nunito, sans-serif; color: #4a2508; white-space: nowrap; cursor: pointer", paint.get())>
                {name}
                {(course == Course::Treat).then(|| view! {
                    <svg aria-hidden="true" width="15" height="15" viewBox="0 0 24 24" style="flex: none; display: block; overflow: visible">
                        <path d="M14.5 1.5L4 14.5h7l-2 9L20 10h-7.2Z" fill="#4cc3ff" stroke="#0b4f78" stroke-width="2.4" stroke-linejoin="round" />
                    </svg>
                })}
            </button>
        }
    });
    let known = Memo::new(move |_| {
        let pet = den.house.with(|h| h.pet.clone());
        den.v.app.clock.track();
        den.v.app.with(|d| isle::page(d, &pet))
    });
    view! {
        <div style=format!("position: absolute; left: 8px; right: 8px; top: 292px; height: 60px; z-index: 30; display: flex; justify-content: center; align-items: flex-end; gap: {gap}px")>
            <Each list=foods key=|_, f| f.code let:f>
                {
                let food = f.get_untracked();
                let treat = food.course == Course::Treat;
                let name = t!(food.name);
                let say = calc(move || {
                    if known.with(|k| k.love == Some(food)) {
                        t!("{name}, món ruột của nó", name)
                    } else if den.house.with(|h| h.crave == Some(food)) {
                        t!("{name}, nó đang thèm", name)
                    } else {
                        t!("Cho ăn {name}", name)
                    }
                });
                let fade = calc(move || {
                    let taken = den.held.get() == Held::Food(food);
                    if taken { 0.25 } else if treat && (poor.get() || left.get() == 0) { 0.5 } else { 1.0 }
                });
                // Món nó đang thèm thì nhún nhẹ trên quầy.
                let bob = calc(move || if den.house.with(|h| h.crave == Some(food)) { "animation: ph-bob 1.8s ease-in-out infinite" } else { "" });
                let art = food.code.to_owned();
                view! {
                <button type="button" on:pointerdown=move |e| den.grab_food(e, food) on:click=move |e: ev::MouseEvent| den.offer(&e, food) aria-label=at!(say) title=at!(say)
                    style=move || format!("{BARE}; border-radius: 12px; opacity: {}; {}", fade.get(), bob.get())>
                    <span style="display: block; pointer-events: none">
                        <FoodArt art=art size=58.0 />
                    </span>
                </button>
                }
                }
            </Each>
        </div>
        <div role="radiogroup" aria-label=t!("Ngăn đồ ăn") style=format!("position: absolute; left: 8px; right: 8px; bottom: 5px; z-index: 31; display: grid; grid-template-columns: {cols}; gap: 6px")>
            {tabs.into_iter().collect_view()}
        </div>
    }
}

/// Bồn tắm: bọt trên người nó, xà phòng và vòi sen. Tắm nhiều rồi thì có con vịt ở lại.
#[component]
pub(super) fn Bath(den: Den) -> impl IntoView {
    let wide = den.v.wide;
    let foam = den.foam;
    let cx = den.v.w() / 2.0;
    let tool = move |what: Held, art: &'static str, say: &'static str, at: String| {
        let fade = calc(move || if den.held.get() == what { 0.2 } else { 1.0 });
        view! {
            <button type="button" on:pointerdown=move |e| den.grab_tool(e, what) on:click=move |e: ev::MouseEvent| den.use_tool(&e, what) aria-label=say title=say
                style=move || format!("position: absolute; {at}; z-index: 32; {BARE}; opacity: {}", fade.get()) inner_html=art />
        }
    };
    let washed = den.v.app.memo(|d, _| d.cares.values().filter(|c| c.act == CareAct::Wash).count());
    let duck = calc(move || washed.get() >= 10);
    let quack = move |_| {
        den.play_note(sound::quack);
        den.tell(t!("Con vịt nói: cạp."));
    };
    view! {
        <svg aria-hidden="true" width=format!("{}", den.v.w()) height="396" style="position: absolute; left: 0; top: 0; z-index: 14; pointer-events: none; display: block">
            <Each list=foam key=|i, _| i let:f>
                {
                let x = calc(move || f.with(|f| f.x + cx));
                let y = calc(move || f.with(|f| f.y));
                let r = calc(move || f.with(|f| f.r));
                let (sx, sy, sr) = (calc(move || f.with(|f| f.x + cx - f.r * 0.3)), calc(move || f.with(|f| f.y - f.r * 0.3)), calc(move || f.with(|f| f.r * 0.3)));
                view! {
                <g>
                    <circle cx=at!(x) cy=at!(y) r=at!(r) fill="#ffffff" stroke="#b9dcf0" stroke-width="2" />
                    <circle cx=at!(sx) cy=at!(sy) r=at!(sr) fill="#dff3fd" />
                </g>
                }
                }
            </Each>
        </svg>
        <Show when=yes!(duck)>
            <button type="button" on:click=quack aria-label=t!("Con vịt cao su") style=format!("position: absolute; left: {}px; top: 262px; z-index: 22; padding: 0; border: 0; background: transparent; cursor: pointer; animation: ph-swim 7s ease-in-out infinite", cx + if wide { 118.0 } else { 78.0 })>
                <ThingArt art="vit" size=48.0 />
            </button>
        </Show>
        {tool(Held::Soap, SOAP, t!("Xà phòng, chà lên người nó"), format!("left: {}px; top: 250px", cx - if wide { 144.0 } else { 138.0 }))}
        {tool(Held::Rain, RAIN, t!("Vòi sen, xả cho sạch bọt"), format!("left: {}px; top: 62px", cx + if wide { 104.0 } else { 72.0 }))}
    }
}

/// Quả bóng lúc này.
#[derive(Clone, Copy, Default)]
struct Flight {
    x: f64,
    y: f64,
    vx: f64,
    vy: f64,
    /// Con thú lệch khỏi chỗ đứng bao nhiêu.
    pet: f64,
    /// Lượt quăng này đã đội trúng mấy lần, và nảy sàn mấy lần liền.
    hits: i64,
    floor: u8,
    /// Nó còn đủ hơi đội mấy lần nữa.
    breath: i64,
    on: bool,
}

/// Một bước của quả bóng và con thú chạy theo. Trả về nó vừa đội trúng hay không.
fn fly_on(b: &mut Flight, s: &Spot, dt: f64) -> bool {
    b.vy += FALL * dt;
    b.x += b.vx * dt;
    b.y += b.vy * dt;
    if b.y < BALL {
        (b.y, b.vy) = (BALL, b.vy.abs() * 0.4);
    }
    if b.x < BALL {
        (b.x, b.vx) = (BALL, b.vx.abs() * 0.8);
    }
    if b.x > s.w - BALL {
        (b.x, b.vx) = (s.w - BALL, -b.vx.abs() * 0.8);
    }
    if b.y > FLOOR {
        (b.y, b.vy, b.vx) = (FLOOR, -b.vy.abs() * 0.62, b.vx * 0.82);
        b.floor = b.floor.saturating_add(1);
    }
    // Đội càng nhiều thì càng thở, chạy chậm dần rồi đứng nhìn, nên lượt nào cũng có lúc hết.
    let speed = (330.0 * b.breath as f64 / BREATH as f64).clamp(110.0, 330.0) * dt;
    let room = (s.w / 2.0 - 60.0).max(0.0);
    let to = (b.x - s.cx).clamp(-room, room);
    b.pet += (to - b.pet).clamp(-speed, speed);
    let near = (b.x - s.cx - b.pet).abs() < 52.0;
    if near && b.breath > 0 && b.vy > 0.0 && (s.top - 26.0..s.top + 50.0).contains(&b.y) {
        b.hits += 1;
        b.breath -= 1;
        b.floor = 0;
        b.y = s.top - 26.0;
        b.vy = -620.0;
        b.vx = (s.cx - b.x) * 0.9 + if b.hits % 2 == 0 { -130.0 } else { 130.0 } * (1.0 + b.hits as f64 * 0.06);
        return true;
    }
    false
}

/// Phòng chơi: quả bóng, đống phân đợi quét, nút chọn trò, và khung ảnh treo tường.
#[component]
pub(super) fn PlayRoom(den: Den) -> impl IntoView {
    let wide = den.v.wide;
    let (cx, w) = (den.v.w() / 2.0, den.v.w());
    let home = (cx + if wide { 128.0 } else { 106.0 }, FLOOR);
    let ball = RwSignal::new(Flight { x: home.0, y: home.1, ..Flight::default() });
    let at = calc(move || ball.with(|b| format!("translate({:.1}px, {:.1}px) rotate({:.0}deg)", b.x - BALL, b.y - BALL, b.x * 2.3)));

    // Hết một lượt quăng: đủ ba lần đội trúng thì tính là một lượt chơi, rồi cả hai về chỗ.
    let rest = move || {
        let hits = ball.with_untracked(|b| b.hits);
        den.playing.set(false);
        let back = move || {
            let mut turns = 0;
            den.every("back", 16, move || {
                turns += 1;
                ball.update(|b| {
                    b.pet *= 0.86;
                    b.x += (home.0 - b.x) * 0.14;
                    b.y += (home.1 - b.y) * 0.2;
                });
                let pet = if turns > 34 { 0.0 } else { ball.with_untracked(|b| b.pet) };
                den.shift.set((pet, 0.0, 0.0));
                turns <= 34
            });
        };
        if hits >= 3 {
            den.bits(false, 3, None);
            den.tell(t!("Đội trúng {} lần!", hits));
            den.care(CareAct::Play, "nem-bong", hits, move |rare| {
                den.after(rare, "vui", 1300);
                back();
            });
        } else {
            den.show("lech", 700, back);
        }
    };
    let toss = move |vx: f64, vy: f64| {
        den.stop("back");
        if calm_motion() {
            ball.update(|b| b.hits = 3);
            rest();
            return;
        }
        let flying = ball.with_untracked(|b| b.on);
        ball.update(|b| {
            (b.vx, b.vy, b.on, b.floor) = (vx, vy, true, 0);
            if den.playing.get_untracked() {
                b.breath = (b.breath + CHEER).min(BREATH);
            } else {
                (b.hits, b.breath) = (0, BREATH);
            }
        });
        den.playing.set(true);
        if flying {
            return;
        }
        let s = den.here();
        every_frame(move |dt| {
            // Rời phòng giữa chừng thì `playing` tắt, hoặc cả trang đã được gỡ.
            if den.playing.try_get_untracked() != Some(true) || ball.is_disposed() || !ball.with_untracked(|b| b.on) {
                return false;
            }
            let was = ball.with_untracked(|b| b.pet);
            let hit = ball.try_update(|b| fly_on(b, &s, dt)).unwrap_or_default();
            let b = ball.get_untracked();
            den.shift.set((b.pet, 0.0, ((b.pet - was) * 2.0).clamp(-4.0, 4.0)));
            den.look((b.x, b.y));
            if hit {
                den.play_note(sound::hop);
                den.mood.set("mung");
                den.wait("mood", 420, move || den.mood.set(""));
            }
            // Nảy sàn ba lần mà không ai đỡ là hết lượt.
            if b.floor < 3 {
                return true;
            }
            ball.update(|b| b.on = false);
            rest();
            false
        });
    };
    let grab = move |e: ev::PointerEvent| {
        if e.button() != 0 {
            return;
        }
        den.stop("back");
        let trail = RefCell::new(Vec::<(f64, f64, f64)>::new());
        let trail = std::rc::Rc::new(trail);
        let mine = trail.clone();
        let go = move |p: Point, _| {
            ball.update(|b| (b.on, b.x, b.y) = (false, p.0.clamp(BALL, w - BALL), p.1.clamp(BALL, FLOOR)));
            let mut t = mine.borrow_mut();
            t.push((p.0, p.1, clock_ms()));
            if t.len() > 5 {
                t.remove(0);
            }
        };
        let end = move |_: Option<Point>, moved: bool| {
            if !moved {
                return;
            }
            let t = trail.borrow();
            let (Some(a), Some(z)) = (t.first(), t.last()) else { return };
            // Dừng tay rồi mới thả thì bóng chỉ rơi xuống.
            let per = if z.2 > a.2 && clock_ms() - z.2 < 90.0 { 1000.0 / (z.2 - a.2) } else { 0.0 };
            toss(((z.0 - a.0) * per).clamp(-900.0, 900.0), ((z.1 - a.1) * per).clamp(-900.0, 900.0));
        };
        den.drag(&e, go, end);
    };
    // Bấm vào bóng thì tung nó lên, kể cả lúc đang bay.
    let tap = move |e: ev::MouseEvent| {
        if den.pressed(&e) {
            let side = if ball.with_untracked(|b| b.x) > cx { -1.0 } else { 1.0 };
            toss(side * 240.0, -760.0);
        }
    };

    let piles = Memo::new(move |_| (0..den.house.with(|h| h.poop)).collect::<Vec<_>>());
    let sweep = move |x: f64| {
        den.bits(false, 3, Some((x + 24.0, 330.0)));
        den.care(CareAct::Sweep, "", 0, move |rare| {
            den.tell(t!("Thành phân bón rồi. Ngoài đảo có khóm hoa vừa nở."));
            if let Some(m) = rare {
                den.moment(m);
            }
        });
    };
    let seen = den.v.app.memo(|d, clock| isle::book(d, clock).moments.len());
    let framed = calc(move || seen.get() >= 12);
    view! {
        <Show when=yes!(framed)>
            <button type="button" on:click=move |_| den.over.set(Over::Book) aria-label=t!("Khung ảnh, mở cuốn sổ") style=format!("position: absolute; left: {}px; top: {}px; z-index: 5; padding: 0; border: 0; background: transparent; cursor: pointer", if wide { 118 } else { 96 }, if wide { 64 } else { 58 })>
                <ThingArt art="khung-anh" size=62.0 />
            </button>
        </Show>
        <Each list=piles key=|_, i| *i let:i>
            {
            let x = cx - if wide { 166.0 } else { 134.0 } + i.get_untracked() as f64 * if wide { 34.0 } else { 26.0 };
            view! {
            <button type="button" on:click=move |_| sweep(x) aria-label=t!("Quét đi, thành phân bón cho cây trên đảo") title=t!("Quét đi") style=format!("position: absolute; left: {x}px; top: 336px; z-index: 15; padding: 0; border: 0; background: transparent; cursor: pointer") inner_html=POOP />
            }
            }
        </Each>
        <div style=css!("position: absolute; left: 0; top: 0; width: 48px; height: 48px; z-index: 16; transform: {}", at)>
            <button type="button" on:pointerdown=grab on:click=tap aria-label=t!("Quả bóng, quăng cho nó chơi") style=format!("{BARE}; display: block; border-radius: 50%") inner_html=BALL_ART />
        </div>
        <button type="button" data-hue="yellow" on:click=move |_| den.over.set(Over::Games) style=format!("{CARD}; position: absolute; left: 10px; top: 10px; z-index: 50; padding: 0 12px 0 8px; display: flex; align-items: center; gap: 6px; font: 800 15px/1 Nunito, sans-serif")>
            <Icon icon="gamepad-2" size=20.0 fill="var(--face)" stroke="var(--hink)" w=2.2 />
            {t!("Trò chơi")}
        </button>
    }
}

/// Đèn ngủ và sợi dây.
#[component]
pub(super) fn Lamp(den: Den, asleep: Memo<bool>) -> impl IntoView {
    let x = den.v.w() / 2.0 - 138.0;
    let lit = calc(move || !asleep.get() && !den.dark.get());
    let paint = move |on: &'static str, off: &'static str| calc(move || if lit.get() { on } else { off });
    let (rod, cord, bulb) = (paint("#8564ba", "#4d3d80"), paint("#6d4fa3", "#9b8ad0"), paint("#fff1a8", "#5b4b91"));
    let (face, edge, shine) = (paint("#ffd21f", "#5d4c94"), paint("#e0a800", "#41336f"), paint("#fff3b8", "#7a68b3"));
    let say = calc(move || if lit.get() { t!("Kéo dây, tắt đèn") } else { t!("Kéo dây, bật đèn") });
    let pull = RwSignal::new(None::<f64>);
    let hang = calc(move || match pull.get() {
        Some(by) => format!("transform: translateY({by}px)"),
        None => "transition: transform .25s cubic-bezier(.3,1.8,.5,1)".to_owned(),
    });
    let grab = move |e: ev::PointerEvent| {
        let from = den.point(e.client_x(), e.client_y()).1;
        let end = move |_, _| {
            let by = pull.get_untracked().unwrap_or_default();
            pull.set(None);
            if by > 14.0 {
                den.pull_cord();
            }
        };
        den.drag(&e, move |p, _| pull.set(Some((p.1 - from).clamp(0.0, 34.0))), end);
    };
    view! {
        <svg aria-hidden="true" width="84" height="86" viewBox="0 0 84 86" style=format!("position: absolute; left: {x}px; top: 0; z-index: 44; display: block; overflow: visible; pointer-events: none")>
            <Show when=yes!(lit)>
                <path d="M4 66L-74 400H158L80 66Z" fill="#fff1a8" opacity=".22" />
            </Show>
            <path d="M42 0V26" stroke=at!(rod) stroke-width="5" />
            <ellipse cx="42" cy="68" rx="14" ry="10" fill=at!(bulb) />
            <path d="M30 22H54L80 64Q42 76 4 64Z" fill=at!(edge) />
            <path d="M30 20H54L80 60Q42 72 4 60Z" fill=at!(face) />
            <path d="M30 28L18 54" stroke=at!(shine) stroke-width="5" stroke-linecap="round" />
        </svg>
        <button type="button" on:pointerdown=grab on:click=move |e: ev::MouseEvent| if den.pressed(&e) { den.pull_cord() } aria-label=at!(say) title=at!(say)
            style=format!("position: absolute; left: {}px; top: 62px; width: 44px; height: 92px; z-index: 45; {BARE}; display: flex; justify-content: center", x + 48.0)>
            <span style=css!("display: flex; flex-direction: column; align-items: center; {}", hang)>
                <span style=css!("width: 3px; height: 62px; background: {}", cord) />
                <span style="width: 18px; height: 22px; box-sizing: border-box; border-radius: 7px 7px 10px 10px; background: #ffd21f; border-bottom: 4px solid #e0a800" />
            </span>
        </button>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Quăng thẳng lên thì nó đội được nhiều lần, và lượt nào rồi cũng hết.
    #[test]
    fn a_toss_is_headed_a_few_times_and_always_ends() {
        for (w, vx) in [(WIDE, 0.0), (WIDE, 240.0), (WIDE, -900.0), (SLIM, 60.0), (SLIM, 900.0)] {
            let s = spot(w, "choi", "adult", "tho-la");
            let mut b = Flight { x: w / 2.0 + 100.0, y: FLOOR, vx, vy: -760.0, on: true, breath: BREATH, ..Flight::default() };
            let mut t = 0.0;
            while b.floor < 3 && t < 40.0 {
                fly_on(&mut b, &s, 1.0 / 60.0);
                t += 1.0 / 60.0;
                assert!((0.0..=w).contains(&b.x) && b.y <= FLOOR);
                assert!((s.cx + b.pet - 60.0) >= -1.0 && s.cx + b.pet + 60.0 <= w + 1.0);
            }
            assert!(t < 40.0 && b.hits <= BREATH, "bóng bay mãi: {} lần", b.hits);
        }
    }
}
