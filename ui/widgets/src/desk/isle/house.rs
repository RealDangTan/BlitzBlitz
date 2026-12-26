//! Nhà của thú: con thú cỡ lớn, bốn phòng, và mọi cách chạm vào nó. Luật ở mục 2 của docs/game-nuoi-thu.md, phép tính
//! ở `blitz_core::isle::House`.
//!
//! File này giữ trạng thái, máy diễn cảnh và cách chạm. Đồ trong từng phòng ở `house/rooms.rs`, trò ngắn ở
//! `house/games.rs`, trang của con thú và cuốn sổ ở `house/book.rs`.

mod book;
mod games;
mod rooms;

use super::*;
use crate::desk::widget;
use crate::sound;
use blitz_core::isle::{Beat, CLEAN, FULL, FUN, Food, House, IDLES, Moment, REST, notch};
use blitz_core::model::CareAct;
use blitz_core::progress;
use blitz_core::rules::MEALS_TO_GROW;
use blitz_core::time::DAY_MS;
use blitz_core::wire::WidgetKind;
use std::cell::RefCell;
use std::collections::HashMap;
use std::time::Duration;

type Point = (f64, f64);

const HEART: &str = "M12 21C4 15 2 10 4 6.500C6 3 10.500 3.500 12 7C13.500 3.500 18 3 20 6.500C22 10 20 15 12 21Z";
const STAR: &str = "M12 2Q12 12 22 12Q12 12 12 22Q12 12 2 12Q12 12 12 2Z";
/// Cái thẻ trắng nổi trên cảnh: tên con thú, nút sổ, nút trò chơi.
const CARD: &str = "min-height: 36px; box-sizing: border-box; border: 2px solid #c9cfe6; border-bottom-width: 4px; border-radius: 12px; background: #ffffff; color: #23284a; cursor: pointer";
/// Trang phủ lên cảnh.
const SHEET: &str = "position: absolute; inset: 0; z-index: 70; box-sizing: border-box; border: 2px solid var(--line-2); border-radius: 16px; background: var(--paper); color: var(--ink); display: flex; flex-direction: column; overflow: hidden; animation: ph-in .2s ease both";

/// Zét kể hai đứa vừa làm gì lúc bạn vắng.
const MINDED: [&str; 10] = [
    vi!("Hai đứa vừa thi nhìn nhau, xem ai chớp mắt trước."),
    vi!("Hai đứa xây một cái lều bằng gối. Lều sập rồi, vui lắm."),
    vi!("Mình dạy nó đếm tới mười. Nó dừng ở bốn vì thích số bốn."),
    vi!("Nó nấu cho mình một món. Mình chưa hỏi món gì."),
    vi!("Hai đứa chơi trốn tìm. Nó trốn sau cái đèn ngủ, đang bật."),
    vi!("Hai đứa đặt tên cho từng đám mây. Có một đám tên là Tủ Lạnh."),
    vi!("Nó thổi bong bóng, mình canh cho bong bóng khỏi vỡ."),
    vi!("Hai đứa mở tiệc trà. Khách mời là quả bóng."),
    vi!("Mình đọc truyện cho nó nghe. Nó ngủ trước cả câu đầu."),
    vi!("Hai đứa thi đứng im. Chưa phân thắng bại."),
];

struct Room {
    code: &'static str,
    name: &'static str,
    /// Thanh mà phòng này làm đầy, và tên của thanh.
    gauge: usize,
    bar: &'static str,
    hue: &'static str,
    icon: &'static str,
}

const ROOMS: [Room; 4] = [
    Room { code: "bep", name: vi!("Bếp"), gauge: FULL, bar: vi!("No"), hue: "coral", icon: "cooking-pot" },
    Room { code: "choi", name: vi!("Chơi"), gauge: FUN, bar: vi!("Vui"), hue: "yellow", icon: "volleyball" },
    Room { code: "tam", name: vi!("Tắm"), gauge: CLEAN, bar: vi!("Sạch"), hue: "sky", icon: "shower-head" },
    Room { code: "ngu", name: vi!("Ngủ"), gauge: REST, bar: vi!("Khỏe"), hue: "grape", icon: "moon" },
];

/// Tên phòng và tên thanh. Hai từ đã có nghĩa khác trong bảng dịch thì ghi rõ nơi dùng.
fn word(name: &'static str) -> &'static str {
    match name {
        "Bếp" => t!("Bếp" @ "phòng"),
        "Khỏe" => t!("Khỏe" @ "thú"),
        _ => t!(name),
    }
}

fn room_of(gauge: usize) -> &'static Room {
    ROOMS.iter().find(|r| r.gauge == gauge).unwrap_or(&ROOMS[0])
}

/// Con thú đứng ở đâu trong cảnh, tính bằng px của cảnh.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Spot {
    w: f64,
    cx: f64,
    /// Cạnh của khung hình, và góc trên bên trái.
    size: f64,
    x: f64,
    y: f64,
    /// Một đơn vị của khung hình dài mấy px.
    k: f64,
    mouth: f64,
    face: f64,
    top: f64,
    foot: f64,
}

fn spot(w: f64, room: &str, stage: &str, sp: &str) -> Spot {
    let size = match stage {
        "baby" => 310.0,
        "teen" => 275.0,
        _ => 250.0,
    };
    let foot = match room {
        "bep" => 320.0,
        "choi" => 374.0,
        "tam" => 318.0,
        "ngu" => 330.0,
        _ => 308.0,
    };
    let (k, one) = (grown(stage), size / 134.0);
    let y = foot - one * (128.0 + 4.0 * k);
    let at = |u: f64| y + (128.0 - (114.0 - u) * k) * one;
    Spot { w, cx: w / 2.0, size, x: w / 2.0 - size * 66.0 / 134.0, y, k: k * one, mouth: at(91.0), face: at(78.0), top: at(crown(sp)), foot }
}

/// Phần người nó chạm được trong phòng này: trái, trên, ngang, cao. Quầy bếp và thành bồn che bớt bên dưới.
fn touchable(s: &Spot, room: &str) -> [f64; 4] {
    let low = match room {
        "bep" => 296.0,
        "tam" => 276.0,
        "ngu" => 310.0,
        _ => s.foot,
    };
    [s.cx - 46.0 * s.k, s.top, 92.0 * s.k, (s.foot.min(low) - s.top).max(60.0)]
}

/// Trang nào đang phủ lên cảnh.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Over {
    #[default]
    Nothing,
    /// Trang của con thú đang ở nhà.
    Pet,
    Book,
    /// Chọn trò.
    Games,
    Game(&'static str),
}

/// Đang cầm gì trên tay.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Held {
    #[default]
    Nothing,
    Food(&'static Food),
    Soap,
    Rain,
}

/// Tim hoặc sao bay lên.
#[derive(Clone, Debug, PartialEq)]
struct Bit {
    id: u32,
    x: f64,
    y: f64,
    heart: bool,
}

/// Một bọt xà phòng. `x` tính từ giữa con thú.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Foam {
    x: f64,
    y: f64,
    r: f64,
}

/// Thứ không cần vẽ lại khi đổi.
#[derive(Default)]
struct Hidden {
    waits: HashMap<&'static str, TimeoutHandle>,
    drag: Option<Drag>,
    /// Vừa kéo xong, nên cú `click` đi kèm không phải là bấm.
    dragged: bool,
    pokes: Vec<f64>,
    /// Lần tắm này đã nổi nhiều nhất mấy bọt.
    most: usize,
    /// Cảnh hiếm đợi diễn khi trang phủ đóng lại.
    later: Option<&'static Moment>,
    count: u32,
}

#[derive(Clone, Copy)]
struct Den {
    v: Visit,
    house: Memo<House>,
    who: Memo<Member>,
    room: RwSignal<&'static str>,
    over: RwSignal<Over>,
    /// Nét mặt đang diễn. Trống là theo tình trạng của nó.
    mood: RwSignal<&'static str>,
    prop: RwSignal<&'static str>,
    /// Tên cảnh và câu kể.
    line: RwSignal<(String, String)>,
    bits: RwSignal<Vec<Bit>>,
    held: RwSignal<Held>,
    /// Món đang cầm ở đâu, và có đang tự bay tới không.
    hand: RwSignal<Point>,
    fly: RwSignal<bool>,
    foam: RwSignal<Vec<Foam>>,
    /// Vừa tắt đèn mà nó còn tỉnh.
    dark: RwSignal<bool>,
    /// Bật đèn lên lúc nó đang ngủ, nên nó dậy với bạn.
    up: RwSignal<bool>,
    /// Đang có bóng bay.
    playing: RwSignal<bool>,
    /// Nó dời khỏi chỗ đứng: ngang, dọc, nghiêng.
    shift: RwSignal<(f64, f64, f64)>,
    gaze: RwSignal<Point>,
    /// Chuột đang ở trong cảnh.
    inside: RwSignal<bool>,
    /// Giữ tuổi cũ tới khi nhai xong, để thấy nó lớn lên.
    young: RwSignal<&'static str>,
    scene: NodeRef<html::Div>,
    hidden: StoredValue<Hidden, LocalStorage>,
}

/// Nhìn dáng là biết nó đang thèm gì.
pub(super) fn mood_of(h: &House) -> &'static str {
    match (h.whim, h.want()) {
        _ if h.minded => "mung",
        _ if h.asleep || h.evening => "buon-ngu",
        (Some((_, w)), _) => w.mood,
        (_, Some(FULL)) => "them-an",
        (_, Some(FUN)) => "them-choi",
        (_, Some(REST)) => "buon-ngu",
        (_, Some(_)) => "lam",
        _ => "idle",
    }
}

pub(super) fn mess_of(h: &House) -> String {
    let dirt = match notch(h.gauges[CLEAN]) {
        0..=2 => "vun bun",
        3 => "vun",
        _ => "",
    };
    if h.leaves { format!("la {dirt}") } else { dirt.to_owned() }
}

fn chance(n: f64) -> bool {
    js_sys::Math::random() < n
}

impl Den {
    fn new(v: Visit) -> Den {
        let house = Memo::new(move |_| v.see(|s| s.house.clone()).unwrap_or_default());
        let now = house.get_untracked();
        let room = match now.want() {
            _ if now.working => "ban",
            _ if now.asleep => "ngu",
            Some(gauge) => room_of(gauge).code,
            None => "choi",
        };
        Den {
            v,
            house,
            who: Memo::new(move |_| v.see(|s| s.resident().cloned()).unwrap_or_default()),
            room: RwSignal::new(room),
            over: RwSignal::new(Over::Nothing),
            mood: RwSignal::new(""),
            prop: RwSignal::new(""),
            line: RwSignal::default(),
            bits: RwSignal::default(),
            held: RwSignal::default(),
            hand: RwSignal::default(),
            fly: RwSignal::new(false),
            foam: RwSignal::default(),
            dark: RwSignal::new(false),
            up: RwSignal::new(false),
            playing: RwSignal::new(false),
            shift: RwSignal::default(),
            gaze: RwSignal::default(),
            inside: RwSignal::new(false),
            young: RwSignal::new(""),
            scene: NodeRef::new(),
            hidden: StoredValue::new_local(Hidden::default()),
        }
    }

    fn stage(self) -> &'static str {
        let held = self.young.get();
        if held.is_empty() { self.who.with(Member::stage) } else { held }
    }

    fn spot(self) -> Spot {
        spot(self.v.w(), self.room.get(), self.stage(), &self.who.with(|m| m.pet.sp.clone()))
    }

    fn here(self) -> Spot {
        untrack(|| self.spot())
    }

    fn name(self) -> String {
        self.who.with_untracked(called)
    }

    /// Đang ngủ, và chưa bị ai bật đèn.
    fn asleep(self) -> bool {
        self.house.with(|h| h.asleep) && !self.up.get()
    }

    /// Không ai đang làm gì với nó, nên nó được tự ý.
    fn idle(self) -> bool {
        let h = self.house;
        self.mood.with(|m| m.is_empty())
            && self.held.get() == Held::Nothing
            && self.over.get() == Over::Nothing
            && self.foam.with(Vec::is_empty)
            && !self.playing.get()
            && !self.dark.get()
            && !self.asleep()
            && !h.with(|h| h.away || h.minded)
            && self.room.get() != "ban"
    }

    /// Nét mặt lúc không diễn gì.
    fn rest_mood(self) -> &'static str {
        if self.playing.get() {
            return "vui";
        }
        if self.room.get() == "ban" {
            return "lam-viec";
        }
        if self.asleep() {
            return "ngu";
        }
        self.house.with(mood_of)
    }

    fn mess(self) -> String {
        if self.foam.with(|f| f.len() > 18) {
            return String::new();
        }
        self.house.with(mess_of)
    }

    fn sound(self) -> bool {
        self.v.app.local.with_untracked(|l| widget(l, WidgetKind::Isle).options.sound)
    }

    fn play_note(self, make: fn()) {
        if self.sound() {
            make();
        }
    }

    // ---- Hẹn giờ

    /// Làm `f` sau bấy nhiêu mili giây. Hẹn lại cùng tên thì lần trước bị bỏ.
    fn wait(self, key: &'static str, ms: u32, f: impl FnOnce() + 'static) {
        self.stop(key);
        let run = set_timeout_with_handle(f, Duration::from_millis(ms.into()));
        self.hidden.try_update_value(|h| run.ok().map(|run| h.waits.insert(key, run)));
    }

    fn stop(self, key: &'static str) {
        if let Some(run) = self.hidden.try_update_value(|h| h.waits.remove(key)).flatten() {
            run.clear();
        }
    }

    /// Lặp lại tới khi `step` trả về `false`.
    fn every(self, key: &'static str, ms: u32, mut step: impl FnMut() -> bool + 'static) {
        self.wait(key, ms, move || {
            if step() {
                self.every(key, ms, step);
            }
        });
    }

    fn leave(self) {
        let old = self.hidden.try_update_value(|h| (std::mem::take(&mut h.waits), h.drag.take()));
        if let Some((waits, drag)) = old {
            waits.into_values().for_each(|run| run.clear());
            drag.iter().for_each(Drag::stop);
        }
    }

    // ---- Diễn

    /// Thôi diễn, về lại nét mặt theo tình trạng.
    fn calm_down(self) {
        self.stop("mood");
        self.mood.set("");
        self.prop.set("");
        self.young.set("");
    }

    fn act_out(self, beats: &'static [Beat], prop: &'static str, then: impl FnOnce() + 'static) {
        self.prop.set(prop);
        self.beat(beats, 0, Box::new(then));
    }

    fn beat(self, beats: &'static [Beat], i: usize, then: Box<dyn FnOnce()>) {
        match beats.get(i) {
            Some((mood, ms)) => {
                self.mood.set(mood);
                self.wait("mood", *ms, move || self.beat(beats, i + 1, then));
            }
            None => {
                self.calm_down();
                then();
            }
        }
    }

    /// Một nét mặt trong một lúc.
    fn show(self, mood: &'static str, ms: u32, then: impl FnOnce() + 'static) {
        self.mood.set(mood);
        self.wait("mood", ms, move || {
            self.calm_down();
            then();
        });
    }

    fn tell(self, text: impl Into<String>) {
        self.tell_as(String::new(), text.into());
    }

    fn tell_as(self, title: String, text: String) {
        // Câu dài thì để lâu hơn cho đọc kịp.
        let long = 1700 + 45 * (title.chars().count() + text.chars().count()) as u32;
        self.line.set((title, text));
        self.wait("line", long, move || self.line.set(Default::default()));
    }

    fn bits(self, heart: bool, n: usize, at: Option<Point>) {
        let (s, off) = (self.here(), self.shift.get_untracked().0);
        let (x, y) = at.unwrap_or((s.cx + off, s.top));
        let from = self.hidden.try_update_value(|h| {
            h.count += n as u32;
            h.count
        });
        let one = |i: usize| Bit { id: from.unwrap_or_default() + i as u32, x: x - 13.0 + (i as f64 - (n as f64 - 1.0) / 2.0) * 38.0, y: y + (i % 2) as f64 * 14.0, heart };
        self.bits.set((0..n).map(one).collect());
        self.wait("bits", 1500, move || self.bits.set(Vec::new()));
    }

    /// Diễn một khoảnh khắc hiếm.
    fn moment(self, m: &'static Moment) {
        self.tell_as(t!(m.name).to_owned(), t!(m.line).to_owned());
        self.bits(false, 3, None);
        self.act_out(m.beats, m.prop, || {});
    }

    // ---- Gửi việc

    /// Gửi một việc, xong thì `then` nhận cảnh hiếm nếu việc đó ra một cảnh.
    fn send(self, play: Play, then: impl FnOnce(Option<&'static Moment>) + 'static) {
        let app = self.v.app;
        spawn_local(async move {
            match app.act(Action::Isle(play)).await {
                Ok(_) if self.mood.is_disposed() => {}
                Ok(reply) => then(app.peek(|d| {
                    let of = |id: &Id| d.cares.get(id).and_then(|c| c.rare.clone()).or_else(|| d.meals.get(id).and_then(|m| m.rare.clone()));
                    isle::moment_of(&reply.made.iter().find_map(of)?)
                })),
                Err(e) => {
                    app.say(e.0);
                    if !self.mood.is_disposed() {
                        self.calm_down();
                    }
                }
            }
        });
    }

    fn care(self, act: CareAct, item: &str, n: i64, then: impl FnOnce(Option<&'static Moment>) + 'static) {
        self.send(Play::Care { act, item: item.to_owned(), n }, then);
    }

    /// Có cảnh hiếm thì diễn, không thì làm nét mặt này.
    fn after(self, rare: Option<&'static Moment>, mood: &'static str, ms: u32) {
        match rare {
            Some(m) => self.moment(m),
            None => self.show(mood, ms, || {}),
        }
    }

    // ---- Tay và chuột

    fn point(self, x: i32, y: i32) -> Point {
        let Some(el) = self.scene.get_untracked() else { return Point::default() };
        let box_ = el.get_bounding_client_rect();
        let zoom = if box_.width() > 0.0 { self.v.w() / box_.width() } else { 1.0 };
        ((f64::from(x) - box_.left()) * zoom, (f64::from(y) - box_.top()) * zoom)
    }

    fn look(self, (x, y): Point) {
        let s = self.here();
        let near = |v: f64| (v.clamp(-1.0, 1.0) * 50.0).round() / 50.0;
        self.gaze.set((near((x - s.cx - self.shift.get_untracked().0) / 130.0), near((y - s.face) / 110.0)));
    }

    /// Theo tay từ lúc nhấn tới lúc thả. `end` nhận chỗ thả (`None` là bị hệ thống ngắt) và có kéo thật không.
    fn drag(self, e: &ev::PointerEvent, go: impl FnMut(Point, Point) + 'static, end: impl FnOnce(Option<Point>, bool) + 'static) {
        if e.button() != 0 {
            return;
        }
        e.prevent_default();
        let from = self.point(e.client_x(), e.client_y());
        let far = StoredValue::new_local(0.0_f64);
        let live = RefCell::new((go, from));
        let step = move |e: ev::PointerEvent| {
            let p = self.point(e.client_x(), e.client_y());
            far.try_update_value(|f| *f = f.max((p.0 - from.0).hypot(p.1 - from.1)));
            self.look(p);
            let (go, was) = &mut *live.borrow_mut();
            go(p, *was);
            *was = p;
        };
        let stop = move |e: ev::PointerEvent| {
            let moved = far.try_get_value().unwrap_or_default() > 5.0;
            self.hidden.try_update_value(|h| h.dragged = moved);
            end((e.type_() != "pointercancel").then(|| self.point(e.client_x(), e.client_y())), moved);
        };
        let new = Drag::start(step, stop);
        let old = self.hidden.try_update_value(|h| {
            h.dragged = false;
            h.drag.replace(new)
        });
        old.flatten().iter().for_each(Drag::stop);
    }

    /// Cú `click` này là bấm thật, không phải đuôi của một lần kéo. Phím Enter thì luôn là bấm.
    fn pressed(self, e: &ev::MouseEvent) -> bool {
        let dragged = self.hidden.try_update_value(|h| std::mem::take(&mut h.dragged)).unwrap_or_default();
        !dragged || e.detail() == 0
    }

    // ---- Đi lại trong nhà

    fn go(self, room: &'static str) {
        for key in ["fly", "pour", "lamp", "back"] {
            self.stop(key);
        }
        self.calm_down();
        self.held.set(Held::Nothing);
        self.foam.set(Vec::new());
        self.dark.set(false);
        self.playing.set(false);
        self.shift.set(Default::default());
        self.over.set(Over::Nothing);
        // Đang ngủ mà bị rủ sang phòng khác thì nó dậy đi theo.
        self.up.set(room != "ngu" && self.house.with_untracked(|h| h.asleep));
        self.room.set(room);
    }

    fn step(self, by: usize) {
        let now = ROOMS.iter().position(|r| r.code == self.room.get_untracked()).unwrap_or(ROOMS.len() - by);
        self.go(ROOMS[(now + by) % ROOMS.len()].code);
    }

    /// Đóng trang đang phủ, rồi diễn cảnh còn nợ.
    fn close(self) {
        self.stop("game");
        self.over.set(Over::Nothing);
        if let Some(m) = self.hidden.try_update_value(|h| h.later.take()).flatten() {
            self.moment(m);
        }
    }

    // ---- Chạm vào nó

    fn touch(self, e: ev::PointerEvent) {
        let (from, asleep) = (self.point(e.client_x(), e.client_y()), untrack(|| self.asleep()));
        let run = StoredValue::new_local((0.0_f64, false, false)); // đã vuốt bao xa, đang bị nhấc, đã tính vuốt lâu
        if !asleep {
            self.wait("hold", 420, move || {
                if run.try_get_value().is_some_and(|r| r.0 < 8.0) {
                    run.update_value(|r| r.1 = true);
                    self.stop("mood");
                    self.mood.set("bi-nhac");
                    self.shift.set((0.0, -26.0, 0.0));
                }
            });
        }
        let go = move |p: Point, was: Point| {
            let Some((far, up, done)) = run.try_update_value(|r| {
                r.0 += (p.0 - was.0).hypot(p.1 - was.1);
                *r
            }) else {
                return;
            };
            if up {
                self.shift.set((p.0 - from.0, (p.1 - from.1 - 26.0).min(0.0), 0.0));
                return;
            }
            if far <= 8.0 {
                return;
            }
            self.stop("hold");
            let s = self.here();
            let itch = self.house.with_untracked(|h| isle::itch(&h.pet));
            let at = (p.1 - s.top) / (s.foot - s.top);
            let mood = if asleep {
                "ngu"
            } else if far > 260.0 && (itch.from..itch.to).contains(&at) {
                "suong"
            } else {
                "lim-dim"
            };
            if self.mood.get_untracked() != mood {
                self.stop("mood");
                self.mood.set(mood);
            }
            if far > 620.0 && !done {
                run.update_value(|r| r.2 = true);
                self.bits(true, 3, None);
                self.play_note(sound::purr);
            }
        };
        let end = move |_, _| {
            self.stop("hold");
            let (far, up, long) = run.try_get_value().unwrap_or_default();
            self.hidden.try_update_value(|h| h.dragged = true);
            if up {
                self.shift.set(Default::default());
                self.show("ngac-nhien", 500, || {});
            } else if long && self.house.with_untracked(|h| h.stroke) {
                self.care(CareAct::Stroke, "", 0, move |rare| self.after(rare, if asleep { "ngu" } else { "vui" }, 900));
            } else if far > 8.0 {
                self.show(if asleep { "ngu" } else { "vui" }, 700, || {});
            } else if !asleep {
                self.poke();
            }
        };
        self.drag(&e, go, end);
    }

    /// Bấm phím thì vuốt một lần trọn vẹn.
    fn stroke(self) {
        self.bits(true, 3, None);
        self.play_note(sound::purr);
        if self.house.with_untracked(|h| h.stroke) {
            self.care(CareAct::Stroke, "", 0, move |rare| self.after(rare, "lim-dim", 1200));
        } else {
            self.show("lim-dim", 1200, || {});
        }
    }

    fn poke(self) {
        if let Some((_, whim)) = self.house.with_untracked(|h| h.whim) {
            self.tell(t!(whim.done));
            self.bits(true, 2, None);
            self.care(CareAct::Whim, whim.code, 0, move |rare| {
                self.act_out(whim.beats, whim.prop, move || {
                    if let Some(m) = rare {
                        self.moment(m);
                    }
                });
            });
            return;
        }
        let now = clock_ms();
        let many = self.hidden.try_update_value(|h| {
            h.pokes.retain(|at| now - at < 1700.0);
            h.pokes.push(now);
            h.pokes.len()
        });
        self.play_note(sound::pop);
        if many >= Some(4) {
            self.hidden.update_value(|h| h.pokes.clear());
            self.act_out(&[("quay-lung", 2200), ("liec", 900), ("doi", 1000)], "", || {});
        } else {
            self.show("ngac-nhien", 520, || {});
        }
    }

    /// Cứ một lúc không ai làm gì thì nó tự tìm việc.
    fn wander(self) {
        let ms = 25_000 + (js_sys::Math::random() * 20_000.0) as u32;
        self.wait("wander", ms, move || {
            if untrack(|| self.idle() && self.house.with(|h| h.whim.is_none())) {
                let mind = self.house.with_untracked(|h| isle::mind(&h.pet).code);
                // Việc hợp tính nó thì hay làm hơn.
                let mine: Vec<_> = IDLES.iter().filter(|i| i.mind == mind).collect();
                let any: Vec<_> = IDLES.iter().filter(|i| i.mind.is_empty()).collect();
                let from = if chance(0.45) { mine } else { any };
                if let Some(i) = from.get((js_sys::Math::random() * from.len() as f64) as usize) {
                    if self.inside.get_untracked() {
                        self.tell(t!(i.line));
                    }
                    self.act_out(i.beats, i.prop, || {});
                }
            }
            self.wander();
        });
    }
}

/// Con đang ở nhà, để đặt vào chỗ khác ngoài cảnh chính: trò chơi, trang của nó.
#[component]
fn Me(den: Den, #[prop(into, default = "idle".into())] mood: Signal<&'static str>, #[prop(into)] size: Signal<f64>, #[prop(into, optional)] flip: Signal<bool>) -> impl IntoView {
    let who = den.who;
    view! {
        <Pet sp=sig!(who.pet.sp) stage=calc(move || den.stage()) form=sig!(who.pet.form) wear=sig!(who.pet.wear) mood=mood size=size flip=flip />
    }
}

/// Trang nhà: cảnh, và hàng nút phòng.
#[component]
pub(super) fn Inside(v: Visit) -> impl IntoView {
    let den = Den::new(v);
    on_cleanup(move || den.leave());
    den.wander();

    // Vào lượt làm thì nó ngồi vào bàn, hết lượt thì đứng dậy vươn vai.
    Effect::new(move |was: Option<bool>| {
        let on = den.house.with(|h| h.working);
        if on && was == Some(false) {
            den.go("ban");
        } else if !on && was == Some(true) && den.room.get_untracked() == "ban" {
            den.go("choi");
            den.act_out(&[("ngap", 1400), ("giu-nuoc", 500), ("mung", 1200)], "", || {});
        }
        on
    });
    // Đêm qua đi thì thôi nhớ là nó bị đánh thức.
    Effect::new(move |_| {
        if !den.house.with(|h| h.asleep) {
            den.up.set(false);
        }
    });
    // Mời con khác vào thì bỏ mọi thứ đang dở với con cũ.
    Effect::new(move |was: Option<Id>| {
        let now = den.house.with(|h| h.pet.clone());
        if was.is_some_and(|was| was != now) {
            den.go("choi");
            den.show("mung", 1500, || {});
        }
        now
    });
    // Xong một Task hay ghi một Habit thì nó nhảy mừng.
    let done = v.app.memo(|d, _| progress::xp(d));
    Effect::new(move |was: Option<i64>| {
        let now = done.get();
        if was.is_some_and(|was| now > was) && untrack(|| den.idle()) {
            den.bits(false, 2, None);
            den.show("mung", 1300, || {});
        }
        now
    });

    let key = move |e: ev::KeyboardEvent| {
        let by = match e.key().as_str() {
            "ArrowRight" => 1,
            "ArrowLeft" => ROOMS.len() - 1,
            "Escape" if den.over.get_untracked() != Over::Nothing => {
                e.stop_propagation();
                den.close();
                return;
            }
            _ => return,
        };
        if den.over.get_untracked() == Over::Nothing && !den.house.with_untracked(|h| h.away) {
            e.prevent_default();
            den.step(by);
        }
    };
    let away = Memo::new(move |_| den.house.with(|h| h.away));
    let home = calc(move || !away.get());
    let over = move |what: Over| move || den.over.get() == what;
    let game = calc(move || match den.over.get() {
        Over::Game(code) => code,
        _ => "",
    });
    view! {
        <div role="group" aria-label=move || t!("Nhà của {}", den.who.with(called)) on:keydown=key style="display: flex; flex-direction: column; gap: 8px">
            <div style=format!("position: relative; height: {TALL}px")>
                <Show when=yes!(home)>
                    <Indoors den=den />
                </Show>
                <Show when=yes!(away)>
                    <Gone den=den />
                </Show>
                <Show when=over(Over::Pet)>
                    <book::PetPage den=den />
                </Show>
                <Show when=over(Over::Book)>
                    <book::BookPage den=den />
                </Show>
                <Show when=over(Over::Games)>
                    <games::Arcade den=den />
                </Show>
                <Show when=yes!(game)>
                    <games::Round den=den code=game.get_untracked() />
                </Show>
            </div>
            <Show when=yes!(home)>
                <Doors den=den />
            </Show>
            <Show when=yes!(away)>
                <Invite den=den />
            </Show>
        </div>
    }
}

/// Hàng nút phòng. Vòng bốn nấc quanh mỗi nút là thanh của phòng đó.
#[component]
fn Doors(den: Den) -> impl IntoView {
    let wide = den.v.wide;
    let face = move |hue: &'static str, on: Signal<bool>, press: Box<dyn Fn() + Send + Sync>, say: Signal<String>, inside: AnyView, name: &'static str| {
        let look = calc(move || {
            let (rim, bg, ink) = if on.get() { ("var(--face)", "var(--tint)", "var(--tink)") } else { ("transparent", "transparent", "var(--ink-2)") };
            format!("height: 50px; box-sizing: border-box; padding: 0; border: 2px solid {rim}; border-radius: 14px; background: {bg}; display: flex; align-items: center; justify-content: center; gap: 7px; font: 800 15px/1 Nunito, sans-serif; color: {ink}; white-space: nowrap; cursor: pointer")
        });
        view! {
            <button type="button" data-hue=hue aria-current=move || on.get().then_some("page") aria-label=at!(say) title=at!(say) on:click=move |_| press() style=css!("{}", look)>
                {inside}
                {wide.then(|| view! { <span>{name}</span> })}
            </button>
        }
    };
    let rooms = ROOMS.iter().map(|r| {
        let level = Memo::new(move |_| den.house.with(|h| notch(h.gauges[r.gauge])));
        let on = calc(move || den.room.get() == r.code);
        let say = calc(move || t!("{}. {} {} trên 4", word(r.name), word(r.bar), level.get()));
        // Đêm rồi, hay đang làm, thì không nút nào lắc.
        let nudge = calc(move || {
            let quiet = den.house.with(|h| h.asleep || h.working);
            if level.get() <= 2 && !on.get() && !quiet { "animation: ph-nudge 3.6s ease-in-out infinite" } else { "" }
        });
        let arcs = (0..4).map(|i| {
            let color = calc(move || if i < level.get() { "var(--edge)" } else { "var(--line)" });
            view! { <path d=arc(i) fill="none" stroke=at!(color) stroke-width="4.5" stroke-linecap="round" /> }
        });
        let inside = view! {
            <span style=css!("position: relative; flex: none; width: 38px; height: 38px; display: flex; align-items: center; justify-content: center; {}", nudge)>
                <svg aria-hidden="true" width="38" height="38" viewBox="0 0 38 38" style="position: absolute; left: 0; top: 0; display: block">{arcs.collect_view()}</svg>
                <Icon icon=r.icon size=19.0 fill="var(--face)" stroke="var(--tink)" w=2.2 />
            </span>
        };
        face(r.hue, on, Box::new(move || den.go(r.code)), say, inside.into_any(), word(r.name))
    });
    // Ngoài đảo có chuyện thì nút này lắc.
    let news = Memo::new(move |_| den.v.see(|s| s.back || s.pets.iter().any(|m| m.pet.name.is_empty())));
    let nudge = calc(move || if news.get() { "animation: ph-nudge 3.6s ease-in-out infinite" } else { "" });
    let say = calc(move || if news.get() { t!("Ra đảo, có chuyện mới") } else { t!("Ra đảo") }.to_owned());
    let palm = view! {
        <span style=css!("flex: none; display: flex; {}", nudge)>
            <Icon icon="tree-palm" size=24.0 fill="var(--face)" stroke="var(--tink)" w=2.2 />
        </span>
    };
    let out = face("mint", calc(|| false), Box::new(move || den.v.go(Where::Isle)), say, palm.into_any(), t!("Ra đảo"));
    view! {
        <nav aria-label=t!("Các phòng") style=format!("display: grid; grid-template-columns: repeat(5, minmax(0, 1fr)); gap: {}px", if wide { 6 } else { 8 })>
            {rooms.collect_view()}
            {out}
        </nav>
    }
}

/// Một phần tư vòng tròn quanh nút phòng.
fn arc(i: usize) -> String {
    let turn = |deg: f64| {
        let a = (deg - 90.0).to_radians();
        format!("{:.2} {:.2}", 19.0 + 16.0 * a.cos(), 19.0 + 16.0 * a.sin())
    };
    let from = i as f64 * 90.0;
    format!("M{}A16 16 0 0 1 {}", turn(from + 11.0), turn(from + 79.0))
}

/// Cảnh trong nhà, từ lớp sau tới lớp trước.
#[component]
fn Indoors(den: Den) -> impl IntoView {
    let v = den.v;
    let w = v.w();
    let room = calc(move || den.room.get());
    let night = Memo::new(move |_| den.house.with(|h| h.evening));
    let asleep = Memo::new(move |_| den.asleep());
    let tucked = calc(move || asleep.get() && room.get() == "ngu");
    let at = Memo::new(move |_| den.spot());
    let is = move |code: &'static str| move || room.get() == code && !den.house.with(|h| h.minded);
    let name = calc(move || den.who.with(called));

    // Con thú
    let who = den.who;
    let mood = Memo::new(move |_| {
        let now = den.mood.get();
        if now.is_empty() { den.rest_mood() } else { now }
    });
    let mess = Memo::new(move |_| den.mess());
    let shape = calc(move || {
        let s = at.get();
        let (dx, dy, lean) = den.shift.get();
        let (gx, gy) = den.gaze.get();
        // Đang bị nhấc hay đang chạy theo bóng thì đi sát tay, còn lại thì rơi về chỗ.
        let ease = if den.playing.get() || dy != 0.0 { "none" } else { "transform .2s cubic-bezier(.5,0,.9,.6)" };
        format!("left: {:.0}px; top: {:.0}px; width: {}px; height: {}px; transform: translate({dx:.1}px, {dy:.1}px) rotate({lean}deg); transition: {ease}; --gx: {gx}; --gy: {gy}", s.x, s.y, s.size, s.size)
    });
    let hit = calc(move || {
        let [x, y, w, h] = touchable(&at.get(), room.get());
        let dx = den.shift.get().0;
        format!("left: {:.0}px; top: {y:.0}px; width: {w:.0}px; height: {h:.0}px", x + dx)
    });
    let size = calc(move || at.get().size);
    // Vật nhỏ: của cảnh đang diễn, không thì của trò nó đang nũng.
    let thing = Memo::new(move |_| match den.prop.get() {
        "" if den.mood.get().is_empty() && den.idle() => den.house.with(|h| h.whim.map_or("", |(_, w)| w.prop)),
        prop => prop,
    });
    let thing_at = calc(move || {
        let s = at.get();
        let [_, y, _, h] = touchable(&s, room.get());
        format!("left: {:.0}px; top: {:.0}px", (s.cx + 34.0 * s.k).min(s.w - 72.0), y + h - 74.0)
    });

    // Bóng tối trong phòng ngủ
    let glow = Memo::new(move |_| den.dark.get() && room.get() == "ngu");
    let shade = calc(move || match (glow.get(), tucked.get()) {
        (true, _) => 0.96,
        (_, true) => 0.58,
        _ => 0.0,
    });
    let eyes_at = calc(move || {
        let s = at.get();
        let (gx, gy) = den.gaze.get();
        format!("left: {:.0}px; top: {:.0}px; --gx: {gx}; --gy: {gy}", s.x, s.y)
    });
    let zzz = calc(move || {
        let s = at.get();
        format!("left: {:.0}px; top: {:.0}px", s.cx + 60.0, s.top + 20.0)
    });

    // Bong bóng: nó đang thèm gì. Chỉ hiện khi không có chuyện gì khác.
    let want = Memo::new(move |_| {
        let quiet = den.house.with(|h| h.whim.is_some() || h.evening || h.working);
        if quiet || !den.idle() { None } else { den.house.with(House::want) }
    });

    let minded = Memo::new(move |_| den.house.with(|h| h.minded));
    let zet_line = calc(move || {
        let day = v.app.clock.get().now / DAY_MS;
        t!(MINDED[day.rem_euclid(MINDED.len() as i64) as usize]).to_owned()
    });
    // Trò nũng thì kể khi người dùng ghé chuột vào.
    let greet = move || {
        if !den.inside.get_untracked()
            && untrack(|| den.idle())
            && let Some((_, w)) = den.house.with_untracked(|h| h.whim)
        {
            den.tell(t!(w.line));
        }
        den.inside.set(true);
    };
    let look = move |e: ev::PointerEvent| {
        greet();
        den.look(den.point(e.client_x(), e.client_y()));
    };
    let gone = move |_| {
        den.inside.set(false);
        den.gaze.set((0.0, 0.0));
    };
    let say_touch = calc(move || t!("Vuốt ve {}", name.get()));
    let title = calc(move || den.line.with(|l| l.0.clone()));
    let text = calc(move || den.line.with(|l| l.1.clone()));
    let bits = den.bits;
    let greet_zet = move |_| {
        den.bits(true, 3, None);
        den.stroke();
    };
    view! {
        <div node_ref=den.scene on:pointermove=look on:pointerleave=gone style=format!("position: absolute; inset: 0; overflow: hidden; border-radius: 16px; background: #ffd3bf; color-scheme: light; color: #23284a; user-select: none; -webkit-user-select: none; width: {w}px")>
            <div style="position: absolute; inset: 0">
                <PetRoom room=room w=w night=night />
            </div>
            <Show when=is("choi")>
                <rooms::PlayRoom den=den />
            </Show>
            <div style=css!("position: absolute; z-index: 10; pointer-events: none; transform-origin: 50% 97%; {}", shape)>
                <Pet sp=sig!(who.pet.sp) stage=calc(move || den.stage()) form=sig!(who.pet.form) wear=sig!(who.pet.wear) mood=mood mess=mess size=size />
            </div>
            <button type="button" on:pointerdown=move |e| den.touch(e) on:click=move |e: ev::MouseEvent| if den.pressed(&e) { den.stroke() } aria-label=at!(say_touch)
                style=css!("position: absolute; {}; z-index: 12; padding: 0; border: 0; border-radius: 48%; background: transparent; cursor: grab; touch-action: none", hit) />
            <div style="position: absolute; inset: 0; z-index: 20; pointer-events: none">
                <PetRoom room=room w=w front=true night=night tucked=tucked />
            </div>
            <Show when=yes!(thing)>
                <div aria-hidden="true" style=css!("position: absolute; {}; z-index: 21; pointer-events: none; animation: ph-pop .3s ease both", thing_at)>
                    <ThingArt art=calc(move || thing.get().to_owned()) size=64.0 />
                </div>
            </Show>
            <Show when=is("bep")>
                <rooms::Kitchen den=den />
            </Show>
            <Show when=is("tam")>
                <rooms::Bath den=den />
            </Show>
            <Show when=yes!(want)>
                <Want den=den want=want />
            </Show>
            <Show when=yes!(minded)>
                <button type="button" on:click=greet_zet aria-label=t!("Chào Zét và {}", den.name()) style=format!("position: absolute; left: {}px; bottom: {}px; z-index: 17; padding: 0; border: 0; background: transparent; cursor: pointer", if v.wide { 24 } else { 4 }, if v.wide { 38 } else { 18 })>
                    <Zet size=if v.wide { 108.0 } else { 78.0 } mood="wave" />
                </button>
                <div role="status" style=format!("position: absolute; left: 12px; top: {}px; z-index: 51; max-width: {}px; box-sizing: border-box; padding: 9px 13px; border: 2px solid #e0a800; border-bottom-width: 5px; border-radius: 14px; background: #ffffff; font: 800 15px/1.35 Nunito, sans-serif", if v.wide { 12 } else { 58 }, if v.wide { 250 } else { 258 })>
                    {txt!(zet_line)}
                </div>
            </Show>
            <div aria-hidden="true" style=css!("position: absolute; inset: 0; z-index: 40; pointer-events: none; background: #17113d; opacity: {}; transition: opacity .28s ease", shade) />
            <Show when=yes!(glow)>
                <div aria-hidden="true" style=css!("position: absolute; {}; z-index: 41; pointer-events: none", eyes_at)>
                    <Pet sp=sig!(who.pet.sp) stage=calc(move || den.stage()) dark=true size=size />
                </div>
            </Show>
            <Show when=is("ngu")>
                <rooms::Lamp den=den asleep=asleep />
            </Show>
            <Show when=yes!(tucked)>
                <div aria-hidden="true" style=css!("position: absolute; {}; z-index: 46; pointer-events: none; font: 800 30px/1 'Baloo 2', Nunito, sans-serif; color: #ffffff", zzz)>
                    <span style="position: absolute; left: 0; top: 0; animation: ph-z 3s ease-out infinite">"z"</span>
                    <span style="position: absolute; left: 14px; top: -20px; animation: ph-z 3s ease-out 1s infinite">"z"</span>
                    <span style="position: absolute; left: 30px; top: -44px; animation: ph-z 3s ease-out 2s infinite">"Z"</span>
                </div>
            </Show>
            <Each list=bits key=|_, b| b.id let:b>
                {
                let look = calc(move || b.with(|b| format!("left: {:.0}px; top: {:.0}px; animation: ph-rise .95s ease-out {}s both", b.x, b.y, f64::from(b.id % 4) * 0.09)));
                let (d, fill) = if b.with_untracked(|b| b.heart) { (HEART, "#ff6f9f") } else { (STAR, "#ffd21f") };
                view! {
                <svg aria-hidden="true" width="26" height="26" viewBox="0 0 24 24" style=css!("position: absolute; {}; z-index: 47; pointer-events: none; display: block", look)>
                    <path d=d fill=fill />
                </svg>
                }
                }
            </Each>
            <Tags den=den />
            <Show when=yes!(text)>
                <div role="status" style="position: absolute; left: 10px; right: 10px; top: 60px; z-index: 55; display: flex; justify-content: center; pointer-events: none">
                    <span style="max-width: 360px; padding: 8px 14px; border-radius: 12px; background: #23284a; color: #ffffff; text-align: center; font: 800 15px/1.3 Nunito, sans-serif; animation: ph-in .2s ease both">
                        <Show when=yes!(title)>
                            <span style="display: block; font: 800 17px/1.2 'Baloo 2', Nunito, sans-serif; color: #ffd21f">{txt!(title)}</span>
                        </Show>
                        {txt!(text)}
                    </span>
                </div>
            </Show>
            <rooms::Hand den=den />
        </div>
    }
}

/// Bong bóng nói nó đang thèm gì.
#[component]
fn Want(den: Den, want: Memo<Option<usize>>) -> impl IntoView {
    let room = calc(move || room_of(want.get().unwrap_or_default()));
    let food = Memo::new(move |_| match want.get() {
        Some(FULL) => den.house.with(|h| h.crave.or(h.menu.first().copied())),
        _ => None,
    });
    let art = calc(move || food.get().map_or(String::new(), |f| f.code.to_owned()));
    let icon = calc(move || if food.get().is_none() { room.get().icon.to_owned() } else { String::new() });
    let say = calc(move || match want.get() {
        Some(FULL) => t!("Thèm {}", food.get().map_or("", |f| t!(f.name))),
        Some(FUN) => t!("Muốn chơi").to_owned(),
        Some(REST) => t!("Buồn ngủ").to_owned(),
        _ => t!("Muốn tắm").to_owned(),
    });
    // Trong phòng tắm thì đứng bên trái, chừa chỗ cho vòi sen.
    let left = calc(move || {
        let (cx, far) = (den.v.w() / 2.0, if den.v.wide { 92.0 } else { 74.0 });
        if den.room.get() == "tam" { cx - far - 62.0 } else { cx + far }
    });
    let paint = calc(move || if food.get().is_some() { "border: 2px solid #d9853b; background: #ffc97a" } else { "border: 2px solid #c9cfe6; background: #ffffff" });
    let hue = calc(move || room.get().hue);
    view! {
        <button type="button" on:click=move |_| den.go(room.get_untracked().code) aria-label=at!(say) title=at!(say)
            style=css!("position: absolute; left: {}px; top: 62px; z-index: 34; width: 62px; height: 56px; box-sizing: border-box; padding: 0; {}; border-radius: 20px; display: flex; align-items: center; justify-content: center; cursor: pointer; animation: ph-bob 2.6s ease-in-out infinite", left, paint)>
            <span aria-hidden="true" style=css!("position: absolute; left: 6px; bottom: -11px; width: 12px; height: 12px; box-sizing: border-box; border-radius: 50%; {}", paint) />
            <Show when=yes!(art)>
                <FoodArt art=art size=36.0 />
            </Show>
            <Show when=yes!(icon)>
                <span data-hue=at!(hue) style="display: block">
                    <Icon icon=icon size=30.0 fill="var(--face)" stroke="var(--hink)" w=2.0 />
                </span>
            </Show>
        </button>
    }
}

/// Góc trên: năng lượng trong bếp, nút sổ, và thẻ tên mở trang của con thú.
#[component]
fn Tags(den: Den) -> impl IntoView {
    let energy = Memo::new(move |_| den.v.see(|s| s.energy));
    let kitchen = calc(move || den.room.get() == "bep");
    let name = calc(move || den.who.with(called));
    let meals = Memo::new(move |_| den.who.with(|m| m.meals));
    let growing = calc(move || meals.get() < MEALS_TO_GROW);
    let say = calc(move || match growing.get() {
        true => t!("Trang của {}. Đã ăn {} trên {} món ngon", name.get(), meals.get(), MEALS_TO_GROW),
        false => t!("Trang của {}", name.get()),
    });
    let dot = move |i: usize| {
        let color = calc(move || if i < meals.get() { "#2fb873" } else { "#d5daec" });
        view! { <span style=css!("width: 7px; height: 7px; border-radius: 50%; background: {}", color) /> }
    };
    view! {
        <Show when=yes!(kitchen)>
            <span style="position: absolute; left: 10px; top: 10px; z-index: 50">
                <EnergyTag n=energy />
            </span>
        </Show>
        <div style="position: absolute; right: 10px; top: 10px; z-index: 50; display: flex; align-items: flex-start; gap: 6px">
            <button type="button" on:click=move |_| den.over.set(Over::Book) aria-label=t!("Cuốn sổ") title=t!("Cuốn sổ") data-hue="grape" style=format!("{CARD}; width: 38px; padding: 0; display: flex; align-items: center; justify-content: center")>
                <Icon icon="book-open" size=20.0 fill="var(--face)" stroke="var(--hink)" w=2.2 />
            </button>
            <button type="button" on:click=move |_| den.over.set(Over::Pet) aria-label=at!(say) title=at!(say) style=format!("{CARD}; padding: 4px 12px 5px; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 4px")>
                <span style="font: 800 16px/1.15 'Baloo 2', Nunito, sans-serif">{txt!(name)}</span>
                <Show when=yes!(growing)>
                    <span aria-hidden="true" style="display: flex; gap: 3px">
                        {(0..MEALS_TO_GROW).map(dot).collect_view()}
                    </span>
                </Show>
            </button>
        </div>
    }
}

/// Nó đi thám hiểm: cửa đóng, có tờ giấy ghi lúc nào về.
#[component]
fn Gone(den: Den) -> impl IntoView {
    let v = den.v;
    let note = calc(move || {
        let name = den.who.with(called);
        let clock = v.app.clock.get();
        match v.see(|s| s.trip.as_ref().map(|t| (t.back, s.back))) {
            Some((back, false)) => {
                let minute = (back + i64::from(clock.tz) * MINUTE_MS).rem_euclid(DAY_MS) / MINUTE_MS;
                t!("{} đi Đồng Lá Non. {} về nha!", name, format!("{:02}:{:02}", minute / 60, minute % 60))
            }
            _ => t!("{} về tới cổng rồi, đang đợi bạn!", name),
        }
    });
    view! {
        <div style="position: absolute; inset: 0; overflow: hidden; border-radius: 16px; color-scheme: light">
            <PetRoom room="cua" w=v.w() />
            <div style=format!("position: absolute; left: {}px; top: 128px; width: 118px; box-sizing: border-box; padding: 18px 10px 12px; border-radius: 4px; background: #fffbe8; border-bottom: 4px solid #e6cfa2; transform: rotate(-3deg); text-align: center; font: 400 21px/1.2 'Patrick Hand', Nunito, sans-serif; color: #4a2a10", v.w() / 2.0 - 66.0)>
                <span aria-hidden="true" style="position: absolute; left: 52px; top: -7px; width: 14px; height: 14px; box-sizing: border-box; border-radius: 50%; background: #ff5f6d; border-bottom: 3px solid #c23a4a" />
                {txt!(note)}
            </div>
        </div>
    }
}

/// Dưới cánh cửa đóng: mời con khác vào, hoặc ra đảo.
#[component]
fn Invite(den: Den) -> impl IntoView {
    let v = den.v;
    let next = Memo::new(move |_| {
        v.see(|s| {
            let out: &[Id] = s.trip.as_ref().map_or(&[], |t| &t.crew);
            s.pets.iter().find(|m| !m.pet.name.is_empty() && !out.contains(&m.pet.id)).map(|m| (m.pet.id.clone(), called(m)))
        })
    });
    let back = Memo::new(move |_| v.see(|s| s.back));
    let label = calc(move || next.with(|n| n.as_ref().map(|n| t!("Mời {} vào", n.1)).unwrap_or_default()));
    let out = calc(move || if back.get() { t!("Ra đón nó") } else { t!("Ra đảo") }.to_owned());
    let ask = move |_| {
        if let Some((pet, _)) = next.get_untracked() {
            v.play(Play::Invite { pet }, || {});
        }
    };
    view! {
        <div style="height: 50px; display: flex; align-items: center; justify-content: space-between; gap: 8px">
            <Show when=yes!(next)>
                <Button label=label kind="color" hue="mint" on_press=ask />
            </Show>
            <Button label=out kind="soft" icon="tree-palm" on_press=move |_| v.go(Where::Isle) />
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pet_fits_the_scene_in_every_room_at_every_age() {
        for w in [WIDE, SLIM] {
            for room in ["bep", "choi", "tam", "ngu", "ban"] {
                for (stage, sp) in [("baby", "tho-la"), ("teen", "rua-reu"), ("adult", "cu-den")] {
                    let s = spot(w, room, stage, sp);
                    assert!(s.top > 0.0 && s.top < s.face && s.face < s.mouth && s.mouth < s.foot, "{room} {stage}: {s:?}");
                    let [x, _, wide, tall] = touchable(&s, room);
                    assert!(x >= 0.0 && x + wide <= w && tall >= 60.0, "{room} {stage}");
                }
            }
        }
    }

    #[test]
    fn every_gauge_has_its_own_room() {
        for g in 0..4 {
            assert_eq!(room_of(g).gauge, g);
        }
        assert_eq!(arc(0), "M22.05 3.29A16 16 0 0 1 34.71 15.95");
    }
}
