//! Năm trò ngắn trong phòng chơi, và trang chọn trò. Chính con thú là nhân vật. Không trò nào có thua: hụt thì nó làm trò
//! buồn cười rồi chơi tiếp. Ném bóng thì nằm ngay trong phòng, xem `rooms.rs`.

use super::*;
use blitz_core::isle::{GAMES, Game};
use kit::sort::every_frame;
use std::rc::Rc;

/// Đầu trang của một ván cao bao nhiêu, và sân bên dưới.
const HEAD: f64 = 46.0;
const FIELD: f64 = TALL - HEAD - 4.0;

const ROUNDS: usize = 5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mode {
    Ready,
    Play,
    Over,
}

/// Một ván đang mở.
#[derive(Clone, Copy)]
struct Match {
    den: Den,
    game: &'static Game,
    mode: RwSignal<Mode>,
    n: RwSignal<i64>,
    /// Còn lại mấy phần của ván, từ 1 xuống 0.
    left: RwSignal<f64>,
    record: RwSignal<bool>,
    begin: StoredValue<Option<Rc<dyn Fn()>>, LocalStorage>,
}

impl Match {
    fn w(self) -> f64 {
        self.den.v.w() - 4.0
    }

    /// Mỗi trò đưa vào đây việc cần làm khi bắt đầu một ván.
    fn on_start(self, begin: impl Fn() + 'static) {
        self.begin.set_value(Some(Rc::new(begin)));
    }

    fn start(self) {
        self.den.stop("game");
        self.n.set(0);
        self.left.set(1.0);
        self.record.set(false);
        self.mode.set(Mode::Play);
        if let Some(begin) = self.begin.get_value() {
            begin();
        }
    }

    /// Chạy từng khung hình tới khi `step` trả về `false`.
    fn run(self, mut step: impl FnMut(f64) -> bool + 'static) {
        every_frame(move |dt| {
            if self.mode.try_get_untracked() != Some(Mode::Play) {
                return false;
            }
            let more = step(dt);
            if !more {
                self.finish();
            }
            more
        });
    }

    fn finish(self) {
        let n = self.n.get_untracked();
        let app = self.den.v.app;
        let best = app.peek(|d| d.cares.values().filter(|c| c.act == CareAct::Play && c.item == self.game.code).map(|c| c.n).max());
        self.record.set(n > best.unwrap_or_default());
        self.mode.set(Mode::Over);
        // Cảnh hiếm thì đợi về phòng mới diễn.
        self.den.care(CareAct::Play, self.game.code, n, move |rare| {
            self.den.hidden.try_update_value(|h| h.later = rare.or(h.later));
        });
    }

    fn wait(self, ms: u32, f: impl FnOnce() + 'static) {
        self.den.wait("game", ms, f);
    }

    /// Con trỏ đang ở đâu trong sân, tính theo bề ngang.
    fn x(self, e: &ev::PointerEvent) -> f64 {
        self.den.point(e.client_x(), e.client_y()).0 - 2.0
    }

    fn at(self, i: usize) {
        self.left.set(1.0 - i as f64 / ROUNDS as f64);
    }

    /// Cỡ con thú trong sân, để con nào cũng cao gần bằng nhau.
    fn size(self) -> f64 {
        match untrack(|| self.den.stage()) {
            "baby" => 150.0,
            "teen" => 130.0,
            _ => 116.0,
        }
    }
}

fn rand(from: f64, to: f64) -> f64 {
    from + js_sys::Math::random() * (to - from)
}

fn any(n: usize) -> usize {
    ((js_sys::Math::random() * n as f64) as usize).min(n - 1)
}

/// Đầu của một trang phủ: tên, thứ nằm giữa, nút đóng.
#[component]
pub(super) fn SheetHead(#[prop(into)] title: Signal<String>, #[prop(into)] on_close: On, #[prop(optional)] children: Option<Children>) -> impl IntoView {
    view! {
        <header style=format!("flex: none; height: {HEAD}px; box-sizing: border-box; padding: 0 4px 0 14px; display: flex; align-items: center; gap: 10px")>
            <h4 style="margin: 0; flex: 1; min-width: 0; font: 800 18px/1.2 'Baloo 2', Nunito, sans-serif; white-space: nowrap; overflow: hidden; text-overflow: ellipsis">{txt!(title)}</h4>
            {children.map(|c| c())}
            <IconButton icon="x" label=t!("Về phòng") kind="plain" size=38.0 glyph=17.0 w=3.0 on_press=on_close />
        </header>
    }
}

/// Chọn trò. Trò nào cũng ghi kỷ lục.
#[component]
pub(super) fn Arcade(den: Den) -> impl IntoView {
    let book = den.v.app.memo(isle::book);
    let wide = den.v.wide;
    let cards = GAMES.iter().map(|g| {
        let best = calc(move || match book.with(|b| b.best.get(g.code).map(|b| b.0)) {
            Some(n) => t!("Kỷ lục: {} {}", n, t!(g.unit)),
            None => t!("Chưa chơi lần nào").to_owned(),
        });
        let art = match g.code {
            "nem-bong" => "bong",
            "nhay-may" => "may",
            "doan-ben" => "dau-hoi",
            "trao-vo" => "oc",
            "nho-tieng" => "not-nhac",
            _ => "",
        };
        let press = move |_| if g.code == "nem-bong" { den.close() } else { den.over.set(Over::Game(g.code)) };
        view! {
            <button type="button" on:click=press style="min-width: 0; box-sizing: border-box; padding: 8px 12px 8px 8px; border: 2px solid var(--line-2); border-bottom-width: 5px; border-radius: 14px; background: var(--paper); display: flex; align-items: center; gap: 10px; text-align: left; color: var(--ink); cursor: pointer">
                <span style="flex: none; width: 54px; height: 54px; border-radius: 12px; background: var(--sky-2); display: grid; place-items: center">
                    {if art.is_empty() { view! { <FoodArt art="tao-do" size=42.0 /> }.into_any() } else { view! { <ThingArt art=art size=42.0 /> }.into_any() }}
                </span>
                <span style="min-width: 0">
                    <span style="display: block; font: 800 16px/1.2 'Baloo 2', Nunito, sans-serif">{t!(g.name)}</span>
                    <span style="display: block; font: 700 13px/1.3 Nunito, sans-serif; color: var(--ink-2)">{t!(g.line)}</span>
                    <span style="display: block; margin-top: 2px; font: 800 13px/1.3 Nunito, sans-serif">{txt!(best)}</span>
                </span>
            </button>
        }
    });
    view! {
        <section aria-label=t!("Trò chơi") style=SHEET>
            <SheetHead title=t!("Trò chơi") on_close=move |_| den.close() />
            <div data-scroll style=format!("flex: 1; min-height: 0; overflow: hidden auto; padding: 0 12px 12px; display: grid; grid-template-columns: {}; align-content: start; gap: 8px", if wide { "1fr 1fr" } else { "1fr" })>
                {cards.collect_view()}
            </div>
        </section>
    }
}

/// Một ván: đầu trang có điểm và thời gian, sân ở dưới, bảng mời chơi phủ lên sân.
#[component]
pub(super) fn Round(den: Den, code: &'static str) -> impl IntoView {
    let game = isle::game(code).unwrap_or(&GAMES[0]);
    let m = Match {
        den,
        game,
        mode: RwSignal::new(Mode::Ready),
        n: RwSignal::new(0),
        left: RwSignal::new(1.0),
        record: RwSignal::new(false),
        begin: StoredValue::new_local(None),
    };
    let field = match game.code {
        "nhay-may" => view! { <Clouds m=m /> }.into_any(),
        "doan-ben" => view! { <Sides m=m /> }.into_any(),
        "trao-vo" => view! { <Shells m=m /> }.into_any(),
        "nho-tieng" => view! { <Notes m=m /> }.into_any(),
        _ => view! { <Catch m=m /> }.into_any(),
    };
    let resting = calc(move || m.mode.get() != Mode::Play);
    let over = calc(move || m.mode.get() == Mode::Over);
    let title = calc(move || match (over.get(), m.record.get()) {
        (true, true) => t!("Kỷ lục mới!"),
        (true, _) => t!("Xong một ván"),
        _ => t!(game.name),
    });
    let line = calc(move || if over.get() { t!("Được {} {}.", m.n.get(), t!(game.unit)) } else { t!(game.line).to_owned() });
    let act = calc(move || if over.get() { t!("Chơi lại") } else { t!("Chơi") }.to_owned());
    let mood = calc(move || if over.get() { "mung" } else { "vui" });
    let n = m.n;
    view! {
        <section aria-label=t!(game.name) data-hue="yellow" style=SHEET>
            <SheetHead title=t!(game.name) on_close=move |_| den.close()>
                <span role="presentation" style="flex: 1; max-width: 130px; height: 10px; border-radius: 5px; background: var(--line); overflow: hidden">
                    <span style=move || format!("display: block; height: 100%; border-radius: 5px; background: var(--edge); transform-origin: 0 50%; transform: scaleX({:.3})", m.left.get().max(0.0)) />
                </span>
                <span aria-live="polite" style="min-width: 24px; text-align: right; font: 800 18px/1 Nunito, sans-serif; font-variant-numeric: tabular-nums">{txt!(n)}</span>
            </SheetHead>
            <div style="position: relative; flex: 1; min-height: 0; overflow: hidden; background: #bfeaff; color-scheme: light; color: #23284a; user-select: none; -webkit-user-select: none">
                {field}
                <Show when=yes!(resting)>
                    <div style="position: absolute; inset: 0; z-index: 50; background: rgba(35,40,74,.38); display: flex; align-items: center; justify-content: center">
                        <div style="width: 236px; box-sizing: border-box; padding: 6px 16px 16px; border: 2px solid #c9cfe6; border-bottom-width: 6px; border-radius: 20px; background: #ffffff; display: flex; flex-direction: column; align-items: center; gap: 6px; text-align: center; animation: ph-pop .3s ease both">
                            <Me den=den mood=mood size=104.0 />
                            <strong style="font: 800 21px/1.15 'Baloo 2', Nunito, sans-serif">{txt!(title)}</strong>
                            <span role="status" style="font: 700 15px/1.35 Nunito, sans-serif; color: #4b5178">{txt!(line)}</span>
                            <span style="margin-top: 6px; display: flex; gap: 8px">
                                <Button label=act kind="color" hue="mint" icon="play" on_press=move |_| m.start() />
                            </span>
                        </div>
                    </div>
                </Show>
            </div>
        </section>
    }
}

/// Bắt con trỏ và phím mũi tên để lái, cho hai trò chạy qua lại.
#[component]
fn Steer(m: Match, aim: RwSignal<f64>, say: &'static str) -> impl IntoView {
    let key = move |e: ev::KeyboardEvent| {
        let by = match e.key().as_str() {
            "ArrowLeft" => -58.0,
            "ArrowRight" => 58.0,
            _ => return,
        };
        e.prevent_default();
        e.stop_propagation();
        aim.update(|a| *a = (*a + by).clamp(0.0, m.w()));
    };
    let look = move |e: ev::PointerEvent| aim.set(m.x(&e).clamp(0.0, m.w()));
    let el = NodeRef::<html::Button>::new();
    Effect::new(move |_| {
        if m.mode.get() == Mode::Play
            && let Some(el) = el.get()
        {
            crate::desk::focus(&el);
        }
    });
    view! {
        <button type="button" node_ref=el aria-label=say on:pointermove=look on:pointerdown=look on:keydown=key style="position: absolute; inset: 0; z-index: 30; padding: 0; border: 0; outline: 0; background: transparent; cursor: none; touch-action: none" />
    }
}

// ---- Hứng quả

#[derive(Clone, Debug, PartialEq)]
struct Fall {
    id: u32,
    x: f64,
    y: f64,
    speed: f64,
    /// Mã hình, và được mấy điểm. 0 là chiếc giày.
    art: &'static str,
    worth: i64,
}

#[component]
fn Catch(m: Match) -> impl IntoView {
    const TIME: f64 = 35.0;
    let foot = FIELD - 16.0;
    let (w, size) = (m.w(), m.size());
    let (falls, aim, x) = (RwSignal::new(Vec::<Fall>::new()), RwSignal::new(w / 2.0), RwSignal::new(w / 2.0));
    let (mood, flip) = (RwSignal::new("idle"), RwSignal::new(false));
    m.on_start(move || {
        falls.set(Vec::new());
        let (mut t, mut next, mut slow, mut face, mut id) = (0.0, 0.4, 0.0, 0.0, 0);
        m.run(move |dt| {
            t += dt;
            next -= dt;
            slow -= dt;
            face -= dt;
            if next <= 0.0 && t < TIME - 1.4 {
                id += 1;
                next = (0.86 - t * 0.012).max(0.4) * rand(0.75, 1.25);
                let (art, worth) = match any(12) {
                    0 => ("ngoi-sao-nho", 3),
                    1 | 2 => ("giay", 0),
                    n => (["tao-do", "dau-tay", "chuoi", "qua-mong", "dua-mat"][n % 5], 1),
                };
                falls.update(|all| all.push(Fall { id, x: rand(30.0, w - 30.0), y: -30.0, speed: (130.0 + t * 4.0) * rand(0.85, 1.2), art, worth }));
            }
            // Vừa bị giày rơi trúng thì chạy chậm một lúc, thế thôi.
            let step = if slow > 0.0 { 170.0 } else { 560.0 } * dt;
            let by = (aim.get_untracked() - x.get_untracked()).clamp(-step, step);
            x.update(|x| *x = (*x + by).clamp(30.0, w - 30.0));
            if by.abs() > 1.0 {
                flip.set(by < 0.0);
            }
            let me = x.get_untracked();
            let mut got = None;
            falls.update(|all| {
                all.retain_mut(|f| {
                    f.y += f.speed * dt;
                    let hit = (f.x - me).abs() < 42.0 && (foot - 84.0..foot - 30.0).contains(&f.y);
                    if hit {
                        got = Some(f.worth);
                    }
                    !hit && f.y < FIELD + 30.0
                });
            });
            match got {
                Some(0) => {
                    (slow, face) = (0.9, 0.9);
                    mood.set("ngac-nhien");
                    m.den.play_note(sound::bump);
                }
                Some(worth) => {
                    m.n.update(|n| *n += worth);
                    if slow <= 0.0 {
                        face = 0.4;
                        mood.set(if worth > 1 { "mung" } else { "nhai" });
                    }
                    m.den.play_note(sound::pop);
                }
                None if face <= 0.0 => mood.set(if by.abs() > 1.0 { "chay" } else { "ha-mieng" }),
                None => {}
            }
            m.left.set(1.0 - t / TIME);
            t < TIME
        });
    });
    let at = calc(move || x.get() - size * 66.0 / 134.0);
    let top = foot - size * (132.0 / 134.0);
    view! {
        <span aria-hidden="true" style="position: absolute; left: 0; right: 0; bottom: 0; height: 34px; background: #5fdd9d; border-top: 5px solid #2fb873; box-sizing: border-box" />
        <Each list=falls key=|_, f| f.id let:f>
            {
            let look = calc(move || f.with(|f| format!("transform: translate({:.1}px, {:.1}px) rotate({:.0}deg)", f.x - 21.0, f.y - 21.0, f.y * 0.7)));
            let art = f.with_untracked(|f| if f.worth == 1 { food_svg(f.art, 42.0) } else { thing_svg(f.art, 42.0) });
            view! { <span aria-hidden="true" style=css!("position: absolute; left: 0; top: 0; z-index: 12; {}", look) inner_html=art /> }
            }
        </Each>
        <span style=move || format!("position: absolute; left: {}px; top: {top}px; z-index: 10; pointer-events: none", at.get())>
            <Me den=m.den mood=mood size=size flip=flip />
        </span>
        <Steer m=m aim=aim say=t!("Hứng quả, đưa chuột qua lại hoặc dùng phím mũi tên") />
    }
}

// ---- Nhảy mây

#[derive(Clone, Debug, PartialEq)]
struct Cloud {
    /// Đám mây thứ mấy tính từ dưới lên.
    id: i64,
    x: f64,
    /// Cao bao nhiêu so với mặt đất.
    y: f64,
    /// Trôi ngang mỗi giây bao nhiêu.
    way: f64,
    /// Cầu vồng: nhún một cái lên rất cao.
    spring: bool,
}

/// Nhún một cái lên cao chừng 142 px, nên mây kế tiếp luôn với tới.
const SPRING: f64 = 560.0;
const GRAVITY: f64 = 1100.0;

fn next_cloud(last: &Cloud, w: f64, roll: impl Fn(f64, f64) -> f64) -> Cloud {
    let id = last.id + 1;
    let gap = (56.0 + id as f64 * 0.5).min(78.0) + roll(0.0, 16.0);
    let x = (last.x + roll(-170.0, 170.0)).clamp(44.0, w - 44.0);
    let way = if id > 6 && roll(0.0, 1.0) < 0.22 { roll(34.0, 80.0) } else { 0.0 };
    Cloud { id, x, y: last.y + gap, way, spring: id > 3 && way == 0.0 && roll(0.0, 1.0) < 0.1 }
}

#[component]
fn Clouds(m: Match) -> impl IntoView {
    const TIME: f64 = 40.0;
    let (w, size) = (m.w(), m.size());
    let ground = move || vec![Cloud { id: 0, x: w / 2.0, y: 0.0, way: 0.0, spring: false }];
    let (clouds, aim, me, cam) = (RwSignal::new(ground()), RwSignal::new(w / 2.0), RwSignal::new((w / 2.0, 0.0)), RwSignal::new(-70.0));
    let (mood, flip, saved) = (RwSignal::new("idle"), RwSignal::new(false), RwSignal::new(false));
    m.on_start(move || {
        clouds.set(ground());
        me.set((w / 2.0, 0.0));
        cam.set(-70.0);
        saved.set(false);
        let (mut t, mut v, mut rescue) = (0.0, SPRING, 0.0);
        m.run(move |dt| {
            t += dt;
            rescue -= dt;
            let (mut x, was) = me.get_untracked();
            v -= GRAVITY * dt;
            let mut y = was + v * dt;
            let step = 430.0 * dt;
            let by = (aim.get_untracked() - x).clamp(-step, step);
            x = (x + by).clamp(24.0, w - 24.0);
            if by.abs() > 1.0 {
                flip.set(by < 0.0);
            }
            clouds.update(|all| {
                for c in all.iter_mut() {
                    c.x += c.way * dt;
                    if !(44.0..=w - 44.0).contains(&c.x) {
                        c.x = c.x.clamp(44.0, w - 44.0);
                        c.way = -c.way;
                    }
                }
                while let Some(last) = all.last().filter(|c| c.y < cam.get_untracked() + FIELD + 160.0) {
                    let next = next_cloud(last, w, rand);
                    all.push(next);
                }
                all.retain(|c| c.y > cam.get_untracked() - 60.0);
            });
            let land = clouds.with_untracked(|all| all.iter().filter(|c| v < 0.0 && was >= c.y && y <= c.y && (c.x - x).abs() < 46.0).map(|c| (c.id, c.y, c.spring)).next_back());
            if let Some((id, top, spring)) = land {
                y = top;
                v = if spring { SPRING * 1.6 } else { SPRING };
                m.n.update(|n| *n = (*n).max(id));
                m.den.play_note(sound::hop);
            }
            // Hụt chân thì Zét đỡ lên, không mất gì.
            if y < cam.get_untracked() + 6.0 && v < 0.0 {
                v = SPRING * 1.35;
                rescue = 0.7;
            }
            saved.set(rescue > 0.0);
            mood.set(if rescue > 0.0 {
                "ngac-nhien"
            } else if v > 0.0 {
                "bay"
            } else {
                "tron-mat"
            });
            me.set((x, y));
            cam.update(|c| *c = c.max(y - 170.0));
            m.left.set(1.0 - t / TIME);
            t < TIME
        });
    });
    // Càng lên cao trời càng tím.
    let sky = calc(move || format!("color-mix(in srgb, #bfeaff {:.0}%, #5a4fae)", (100.0 - cam.get().max(0.0) / 26.0).max(0.0)));
    let at = calc(move || {
        let (x, y) = me.get();
        format!("transform: translate({:.1}px, {:.1}px)", x - size * 66.0 / 134.0, FIELD - (y - cam.get()) - size * 130.0 / 134.0)
    });
    let zet = calc(move || format!("left: {:.0}px", (me.get().0 - 32.0).clamp(4.0, w - 70.0)));
    view! {
        <span aria-hidden="true" style=css!("position: absolute; inset: 0; background: {}", sky) />
        <Each list=clouds key=|_, c| c.id let:c>
            {
            let look = calc(move || c.with(|c| format!("transform: translate({:.1}px, {:.1}px)", c.x - 45.0, FIELD - (c.y - cam.get()) - 26.0)));
            let art = c.with_untracked(|c| thing_svg(if c.spring { "cau-vong" } else { "may" }, 90.0));
            view! { <span aria-hidden="true" style=css!("position: absolute; left: 0; top: 0; z-index: 8; {}", look) inner_html=art /> }
            }
        </Each>
        <span style=css!("position: absolute; left: 0; top: 0; z-index: 10; pointer-events: none; {}", at)>
            <Me den=m.den mood=mood size=size flip=flip />
        </span>
        <Show when=yes!(saved)>
            <span aria-hidden="true" style=css!("position: absolute; {}; bottom: -8px; z-index: 11", zet)>
                <Zet size=64.0 mood="happy" />
            </span>
        </Show>
        <Steer m=m aim=aim say=t!("Nhảy mây, lái trái phải bằng chuột hoặc phím mũi tên") />
    }
}

// ---- Đoán bên

/// Nó liếc những bên nào trước khi hỏi. Cái liếc cuối cùng luôn là thật; càng về sau càng nhiều cái liếc giả.
fn glances(round: usize, right: bool) -> Vec<bool> {
    let fake = [0, 0, 1, 2, 3][round.min(4)];
    (0..=fake).rev().map(|back| if back % 2 == 0 { right } else { !right }).collect()
}

#[component]
fn Sides(m: Match) -> impl IntoView {
    let (gaze, ask, mood, hop) = (RwSignal::new(0.0), RwSignal::new(false), RwSignal::new("idle"), RwSignal::new(0.0));
    let round = RwSignal::new((0_usize, false));
    #[derive(Clone, Copy)]
    struct Say {
        m: Match,
        gaze: RwSignal<f64>,
        ask: RwSignal<bool>,
        mood: RwSignal<&'static str>,
        hop: RwSignal<f64>,
        round: RwSignal<(usize, bool)>,
    }
    impl Say {
        fn turn(self, i: usize) {
            let right = any(2) == 1;
            self.round.set((i, right));
            self.m.at(i);
            self.ask.set(false);
            self.hop.set(0.0);
            self.gaze.set(0.0);
            self.mood.set("idle");
            self.m.wait(650, move || self.look(glances(i, right), 0));
        }

        fn look(self, sides: Vec<bool>, k: usize) {
            let (i, _) = self.round.get_untracked();
            let Some(right) = sides.get(k).copied() else {
                self.ask.set(true);
                return;
            };
            self.gaze.set(if right { 1.0 } else { -1.0 });
            let long = 430 - 50 * i as u32;
            self.m.wait(long, move || {
                self.gaze.set(0.0);
                self.m.wait(long / 2, move || self.look(sides, k + 1));
            });
        }

        fn pick(self, right: bool) {
            if !self.ask.get_untracked() || self.m.mode.get_untracked() != Mode::Play {
                return;
            }
            self.ask.set(false);
            let (i, truth) = self.round.get_untracked();
            self.hop.set(if truth { 1.0 } else { -1.0 });
            self.gaze.set(if truth { 1.0 } else { -1.0 });
            if truth == right {
                self.m.n.update(|n| *n += 1);
                self.mood.set("mung");
                self.m.den.play_note(sound::hop);
            } else {
                self.mood.set("le");
                self.m.den.play_note(sound::bump);
            }
            self.m.wait(1200, move || if i + 1 < ROUNDS { self.turn(i + 1) } else { self.m.finish() });
        }
    }
    let say = Say { m, gaze, ask, mood, hop, round };
    m.on_start(move || say.turn(0));
    let size = m.size() * 1.55;
    let far = m.w() / 2.0 - 70.0;
    let me = calc(move || format!("transform: translateX({:.0}px); transition: transform .3s ease; --gx: {}", hop.get() * far * 0.55, gaze.get()));
    let line = calc(move || if ask.get() { t!("Nó sắp nhảy sang bên nào?") } else { t!("Nhìn mắt nó. Cái liếc cuối cùng là thật.") });
    let side = move |right: bool| {
        let fade = calc(move || if ask.get() { "1" } else { ".45" });
        let (name, sign) = if right { (t!("Phải"), "→") } else { (t!("Trái"), "←") };
        view! {
            <button type="button" on:click=move |_| say.pick(right) aria-label=name style=css!("width: 84px; height: 58px; box-sizing: border-box; border: 2px solid #e0a800; border-bottom-width: 6px; border-radius: 16px; background: #ffd21f; color: #23284a; font: 800 26px/1 Nunito, sans-serif; opacity: {}; cursor: pointer", fade)>
                {sign}
            </button>
        }
    };
    view! {
        <span aria-hidden="true" style="position: absolute; left: 0; right: 0; bottom: 0; height: 96px; background: #5fdd9d; border-top: 5px solid #2fb873; box-sizing: border-box" />
        <p role="status" style="position: absolute; left: 12px; right: 12px; top: 12px; margin: 0; text-align: center; font: 800 15px/1.35 Nunito, sans-serif">{txt!(line)}</p>
        <div style="position: absolute; left: 0; right: 0; bottom: 78px; display: flex; justify-content: center">
            <div style=css!("{}", me)>
                <Me den=m.den mood=mood size=size />
            </div>
        </div>
        <div style="position: absolute; left: 14px; right: 14px; bottom: 14px; display: flex; justify-content: space-between">
            {side(false)} {side(true)}
        </div>
    }
}

// ---- Tráo vỏ ốc

#[component]
fn Shells(m: Match) -> impl IntoView {
    #[derive(Clone, Copy)]
    struct Table {
        m: Match,
        /// Vỏ thứ i đang nằm ở chỗ nào.
        seats: RwSignal<[usize; 3]>,
        home: RwSignal<usize>,
        up: RwSignal<[bool; 3]>,
        ask: RwSignal<bool>,
        mood: RwSignal<&'static str>,
        speed: RwSignal<u32>,
    }
    impl Table {
        fn turn(self, i: usize) {
            self.m.at(i);
            self.ask.set(false);
            self.mood.set("vui");
            let home = any(3);
            self.home.set(home);
            self.up.set([0, 1, 2].map(|k| k == home));
            self.speed.set(430 - 62 * i as u32);
            self.m.wait(1100, move || {
                self.up.set([false; 3]);
                self.m.wait(420, move || self.swap(3 + 2 * i));
            });
        }

        fn swap(self, more: usize) {
            if more == 0 {
                self.ask.set(true);
                return;
            }
            let (a, b) = [(0, 1), (1, 2), (0, 2)][any(3)];
            self.seats.update(|s| s.swap(a, b));
            self.m.wait(self.speed.get_untracked() + 50, move || self.swap(more - 1));
        }

        fn pick(self, k: usize) {
            if !self.ask.get_untracked() || self.m.mode.get_untracked() != Mode::Play {
                return;
            }
            self.ask.set(false);
            let home = self.home.get_untracked();
            self.up.set([0, 1, 2].map(|x| x == k || x == home));
            if k == home {
                self.m.n.update(|n| *n += 1);
                self.mood.set("mung");
                self.m.den.play_note(sound::hop);
            } else {
                self.mood.set("cuoi");
                self.m.den.play_note(sound::bump);
            }
            let i = (ROUNDS as f64 * (1.0 - self.m.left.get_untracked())).round() as usize;
            self.m.wait(1300, move || if i + 1 < ROUNDS { self.turn(i + 1) } else { self.m.finish() });
        }
    }
    let t = Table {
        m,
        seats: RwSignal::new([0, 1, 2]),
        home: RwSignal::new(1),
        up: RwSignal::new([false, true, false]),
        ask: RwSignal::new(false),
        mood: RwSignal::new("vui"),
        speed: RwSignal::new(400),
    };
    m.on_start(move || t.turn(0));
    let w = m.w();
    let (cell, shell) = (w / 3.0, if m.den.v.wide { 118.0 } else { 88.0 });
    let ask = t.ask;
    let line = calc(move || if ask.get() { t!("Nó đang ở dưới vỏ nào?") } else { t!("Nhìn theo cái vỏ có nó.") });
    let ease = move || format!("transition: left {}ms ease-in-out", t.speed.get());
    let size = m.size() * 0.74;
    let pet = calc(move || {
        let seat = t.seats.get()[t.home.get()];
        format!("left: {:.0}px; {}; opacity: {}", (seat as f64 + 0.5) * cell - size * 0.5, ease(), if t.up.get()[t.home.get()] { 1 } else { 0 })
    });
    let shells = (0..3).map(|k| {
        let look = calc(move || {
            let lift = if t.up.get()[k] { -86 } else { 0 };
            format!("left: {:.0}px; transform: translateY({lift}px); {}, transform .24s ease", (t.seats.get()[k] as f64 + 0.5) * cell - shell / 2.0, ease())
        });
        let say = calc(move || t!("Vỏ ốc thứ {}", t.seats.get()[k] + 1));
        view! {
            <button type="button" on:click=move |_| t.pick(k) aria-label=at!(say) style=css!("position: absolute; bottom: 58px; z-index: 12; padding: 0; border: 0; background: transparent; cursor: pointer; {}", look)>
                <ThingArt art="oc" size=shell />
            </button>
        }
    });
    let mood = t.mood;
    view! {
        <span aria-hidden="true" style="position: absolute; left: 0; right: 0; bottom: 0; height: 110px; background: #ffe2a8; border-top: 5px solid #e6bf6d; box-sizing: border-box" />
        <p role="status" style="position: absolute; left: 12px; right: 12px; top: 12px; margin: 0; text-align: center; font: 800 15px/1.35 Nunito, sans-serif">{txt!(line)}</p>
        <span style=css!("position: absolute; bottom: 54px; z-index: 10; pointer-events: none; {}", pet)>
            <Me den=m.den mood=mood size=size />
        </span>
        {shells.collect_view()}
    }
}

// ---- Nhớ tiếng

/// Màu mặt và màu cạnh của bốn phím.
const PADS: [(&str, &str); 4] = [("#ff8f75", "#c23a22"), ("#ffd21f", "#b98500"), ("#5fdd9d", "#1d8a53"), ("#6fd0ff", "#1e7fb5")];
/// Nhớ được bấy nhiêu nốt là hết bài.
const SONG: usize = 20;

#[component]
fn Notes(m: Match) -> impl IntoView {
    #[derive(Clone, Copy)]
    struct Song {
        m: Match,
        notes: RwSignal<Vec<usize>>,
        lit: RwSignal<Option<usize>>,
        /// Tới lượt người chơi, và đã bấm đúng mấy nốt.
        mine: RwSignal<Option<usize>>,
        slips: RwSignal<u32>,
        mood: RwSignal<&'static str>,
    }
    impl Song {
        fn ring(self, note: usize) {
            self.lit.set(Some(note));
            if self.m.den.sound() {
                sound::sing(note);
            }
        }

        fn sing(self, k: usize) {
            self.mine.set(None);
            let Some(note) = self.notes.with_untracked(|n| n.get(k).copied()) else {
                self.mood.set("tron-mat");
                self.mine.set(Some(0));
                return;
            };
            self.mood.set("hat");
            self.ring(note);
            let long = 460_u32.saturating_sub(16 * self.notes.with_untracked(Vec::len) as u32).max(220);
            self.m.wait(long, move || {
                self.lit.set(None);
                self.m.wait(150, move || self.sing(k + 1));
            });
        }

        fn press(self, note: usize) {
            let Some(k) = self.mine.get_untracked().filter(|_| self.m.mode.get_untracked() == Mode::Play) else { return };
            let (want, len) = self.notes.with_untracked(|n| (n[k], n.len()));
            self.ring(note);
            if note != want {
                self.slips.update(|s| *s += 1);
                self.mine.set(None);
                self.mood.set("cuoi");
                let done = self.slips.get_untracked() > 1;
                self.m.left.set(if done { 0.0 } else { 0.5 });
                // Lần đầu bấm nhầm thì nó cười rồi hát lại cho nghe.
                self.m.wait(1000, move || {
                    self.lit.set(None);
                    if done { self.m.finish() } else { self.sing(0) }
                });
                return;
            }
            if k + 1 < len {
                self.mine.set(Some(k + 1));
                self.m.wait(200, move || self.lit.set(None));
                return;
            }
            self.m.n.set(len as i64);
            self.mine.set(None);
            self.mood.set("mung");
            self.m.wait(700, move || {
                self.lit.set(None);
                if len >= SONG {
                    return self.m.finish();
                }
                self.notes.update(|n| n.push(any(4)));
                self.sing(0);
            });
        }
    }
    let s = Song { m, notes: RwSignal::default(), lit: RwSignal::new(None), mine: RwSignal::new(None), slips: RwSignal::new(0), mood: RwSignal::new("vui") };
    m.on_start(move || {
        s.slips.set(0);
        s.lit.set(None);
        s.notes.set(vec![any(4), any(4)]);
        s.sing(0);
    });
    let names = [t!("Nốt cam"), t!("Nốt vàng"), t!("Nốt xanh lá"), t!("Nốt xanh trời")];
    let line = calc(move || match s.mine.get() {
        Some(k) => t!("Tới bạn: nốt {} trên {}", k + 1, s.notes.with(Vec::len)),
        None => t!("Nghe nó hát, nhớ thứ tự.").to_owned(),
    });
    let pads = (0..4).map(|i| {
        let (face, edge) = PADS[i];
        let look = calc(move || {
            let on = s.lit.get() == Some(i);
            let glow = if on { "transform: translateY(3px) scale(1.04); filter: brightness(1.25) saturate(1.3); box-shadow: 0 0 0 5px #ffffff" } else { "" };
            format!("opacity: {}; {glow}", if on || s.mine.get().is_some() { 1.0 } else { 0.72 })
        });
        view! {
            <button type="button" on:click=move |_| s.press(i) aria-label=names[i] style=move || format!("height: 84px; box-sizing: border-box; border: 2px solid {edge}; border-bottom-width: 8px; border-radius: 18px; background: {face}; font: 800 24px/1 Nunito, sans-serif; color: #23284a; cursor: pointer; transition: transform .08s, filter .08s; {}", look.get())>
                {i + 1}
            </button>
        }
    });
    let mood = s.mood;
    let size = m.size() * 1.35;
    view! {
        <p role="status" style="position: absolute; left: 12px; right: 12px; top: 10px; margin: 0; text-align: center; font: 800 15px/1.35 Nunito, sans-serif">{txt!(line)}</p>
        <span aria-hidden="true" style="position: absolute; left: 0; right: 0; bottom: 0; height: 128px; background: #ffd3bf; border-top: 5px solid #f0a88b; box-sizing: border-box" />
        <span style="position: absolute; left: 0; right: 0; bottom: 116px; display: flex; justify-content: center; pointer-events: none">
            <Me den=m.den mood=mood size=size />
        </span>
        <div style="position: absolute; left: 12px; right: 12px; bottom: 14px; display: grid; grid-template-columns: repeat(4, 1fr); gap: 8px">{pads.collect_view()}</div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_last_glance_is_always_true() {
        for round in 0..ROUNDS {
            for right in [true, false] {
                let all = glances(round, right);
                assert_eq!(all.last(), Some(&right));
                assert!(all.windows(2).all(|w| w[0] != w[1]));
            }
        }
        assert_eq!((glances(0, true).len(), glances(4, true).len()), (1, 4));
    }

    #[test]
    fn the_next_cloud_is_always_within_one_jump() {
        let reach = SPRING * SPRING / (2.0 * GRAVITY);
        for far in [0.0, 1.0] {
            let mut c = Cloud { id: 0, x: 200.0, y: 0.0, way: 0.0, spring: false };
            for _ in 0..200 {
                let next = next_cloud(&c, SLIM, |a, b| a + (b - a) * far);
                assert!(next.y - c.y < reach && (44.0..=SLIM - 44.0).contains(&next.x));
                c = next;
            }
        }
    }
}
