//! Thứ nép vào mép màn hình: khi nào chỉ ló cái tai, khi nào trượt hẳn ra. Phép tính chỗ đứng ở `place.rs`.

use super::place::{self, Nook, Spot, Stage, line_up};
use super::pomo::Host;
use super::state::{Carry, State, Thing, active, widget};
use crate::prelude::*;
use blitz_core::wire::{Local, WidgetKind};

type Point = (f64, f64);

/// Lướt chuột ngang qua cái tai thì chưa mở, dừng lại chừng này mili giây mới mở.
const PAUSE: u64 = 140;
/// Chuột rời khối đang trượt ra chừng này mili giây thì cất nó vào.
const LEAVE: u64 = 400;
/// Vừa thả vào mép thì chuột còn nằm ngay trên cái tai: đợi chừng này rồi mới nghe nó.
const SHY: u64 = 700;

/// Một thứ đang ghim hiện ra thế nào lúc này.
#[derive(Clone, Debug, PartialEq)]
pub struct Seat {
    /// Khung ngoài. Nó không bao giờ trượt, vì vùng nhận chuột tính theo nó.
    pub frame: String,
    /// Phần bên trong: trượt ra vào, hoặc mờ đi khi sắp nép.
    pub body: &'static str,
    /// Mép để giấu phần bên trong ra sau, khi nó đang khuất.
    pub hide: &'static str,
    /// Khối đang ở ngoài và bấm được.
    pub live: bool,
    /// Đang trượt ra từ mép.
    pub out: bool,
    pub tab: Option<Tab>,
    /// Khối được cao tới đâu.
    pub room: f64,
    /// Góc trên trái của khối.
    pub corner: Point,
}

/// Cái tai ló ra ở mép.
#[derive(Clone, Debug, PartialEq)]
pub struct Tab {
    pub edge: &'static str,
    pub frame: String,
    pub body: String,
    /// Đang kéo tới đây: thả ra là nép vào.
    pub lit: bool,
    pub live: bool,
}

/// Mọi thứ đang nép ở cửa sổ này, đã dạt ra cho khỏi đè nhau. Tính cả thứ nằm ở lớp kia của cùng màn hình, để hai lớp
/// xếp giống nhau.
pub fn row(app: App, stage: RwSignal<Stage>, carry: RwSignal<Option<Carry>>) -> Memo<Vec<(Thing, Nook)>> {
    Memo::new(move |_| {
        let stage = stage.get();
        let mut found = app.local.with(|l| tucked(l, &stage));
        found.retain(|(thing, _)| match thing {
            Thing::Note(id) => app.with(|d| d.stickies.get(id).is_some_and(|n| n.trashed.is_none())),
            Thing::Widget(_) => true,
        });
        if let Some(c) = carry.get().filter(|c| !c.inside()) {
            found.retain(|(thing, _)| *thing != c.thing);
            found.extend(c.nook.map(|nook| (c.thing, nook)));
        }
        let (things, mut nooks): (Vec<Thing>, Vec<Nook>) = found.into_iter().unzip();
        line_up(&mut nooks);
        things.into_iter().zip(nooks).collect()
    })
}

fn tucked(local: &Local, stage: &Stage) -> Vec<(Thing, Nook)> {
    let widgets = local.widgets.iter().filter(|w| w.on && w.desk).filter_map(|w| Some((Thing::Widget(w.kind), w.edge?, w.at?)));
    let has_notes = widget(local, WidgetKind::Note).on;
    let notes = local.pins.iter().filter(|_| has_notes).filter_map(|(id, at)| Some((Thing::Note(id.clone()), *local.edges.get(id)?, *at)));
    let here = widgets.chain(notes).filter(|(_, _, at)| stage.owns(Some(*at)));
    here.map(|(thing, edge, at)| (thing, stage.nook_of(edge, at))).collect()
}

impl State {
    /// Chỗ nép của thứ này ở cửa sổ này.
    pub(super) fn nook(self, thing: &Thing) -> Option<Nook> {
        self.nooks.with(|l| l.iter().find(|(t, _)| t == thing).map(|(_, nook)| *nook))
    }

    pub(super) fn is_out(self, thing: &Thing) -> bool {
        self.out.with(|o| o.as_ref() == Some(thing))
    }

    /// Đang được kéo. Đang ở trên thanh thì khối này ẩn đi: chạy theo chuột lúc đó là cái thẻ con, xem [`super::order`].
    pub(super) fn carried(self, thing: &Thing) -> Option<Seat> {
        let c = self.carry.get().filter(|c| c.thing == *thing && !c.inside())?;
        let h = self.stage.get().h();
        // Kéo cái tai dọc theo mép thì chỉ có cái tai chạy theo chuột, kéo ra xa mới thấy cả khối. Đã sang màn hình khác
        // thì bên đó vẽ.
        let gone = c.slot.is_some() || (c.tab && c.nook.is_some()) || self.away.with(Option::is_some);
        let tab = self.nook(thing).filter(|_| c.nook.is_some()).map(|nook| Tab {
            edge: nook.edge.as_str(),
            frame: format!("position: absolute; {}; z-index: 71; transition: top .16s ease, left .16s ease", nook.tab_css()),
            body: "animation: bz-pop .16s ease".into(),
            lit: true,
            live: false,
        });
        Some(Seat {
            frame: format!("position: absolute; {}; z-index: 70; width: {}px", Spot::Left(c.at.0, c.at.1).css(), self.wide(thing)),
            body: match (gone, c.nook.is_some()) {
                (true, _) => "visibility: hidden",
                (_, true) => "opacity: .4; transition: opacity .14s ease",
                _ => "transition: opacity .14s ease",
            },
            hide: "none",
            live: !gone,
            out: false,
            tab,
            room: h - c.at.1,
            corner: c.at,
        })
    }

    /// Đang nép: ló cái tai, hoặc đang trượt ra. `tall` là khối cao bao nhiêu.
    pub(super) fn tucked(self, thing: &Thing, nook: Nook, tall: f64) -> Seat {
        let (wide, out) = (self.wide(thing), self.is_out(thing));
        let (z, ghost) = if out { (25, "") } else { (13, "; pointer-events: none") };
        let slide = match out {
            true => format!("transform: {}; visibility: hidden; transition: transform .16s ease-in, visibility 0s .16s", nook.duck_css()),
            false => "transition: transform .22s cubic-bezier(.2,.9,.3,1)".into(),
        };
        Seat {
            frame: format!("position: absolute; box-sizing: content-box; {}; z-index: {z}{ghost}", nook.out_css(wide)),
            body: match out {
                true => "transition: transform .28s cubic-bezier(.2,.9,.3,1)",
                false => "visibility: hidden; transition: transform .2s ease-in, visibility 0s .2s",
            },
            hide: if out { "none" } else { nook.hide_css() },
            live: out,
            out,
            tab: Some(Tab {
                edge: nook.edge.as_str(),
                frame: format!("position: absolute; {}; z-index: 14; transition: top .18s ease, left .18s ease", nook.tab_css()),
                body: slide,
                lit: false,
                live: !out,
            }),
            room: nook.room(),
            corner: nook.corner((wide, tall)),
        }
    }

    /// Đứng tự do trên màn hình.
    pub(super) fn free_at(self, thing: &Thing, spot: Spot) -> Seat {
        let ((w, h), wide) = (self.stage.with(|s| (s.w(), s.h())), self.wide(thing));
        let left = match spot {
            Spot::Left(x, _) => x,
            Spot::Right(r, _) => w - r - wide,
        };
        Seat {
            frame: format!("position: absolute; {}; z-index: {}; width: {wide}px", spot.css(), self.z(thing)),
            body: "",
            hide: "none",
            live: true,
            out: false,
            tab: None,
            room: h - spot.top(),
            corner: (left, spot.top()),
        }
    }

    // ---- Mở và cất

    /// Chuột đang ở trên một cái tai.
    pub fn hover_tab(self, thing: &Thing) {
        if self.held.get_untracked() || self.waiting("shy") || self.waiting("hover") {
            return;
        }
        let thing = thing.clone();
        self.later("hover", PAUSE, move || self.slide_out(thing));
    }

    pub fn press_tab(self, thing: &Thing) {
        if !self.moved.get_value() {
            self.slide_out(thing.clone());
            // Cái tai vừa bấm sắp ẩn đi. Đưa con trỏ về lớp nổi để phím Esc còn cất lại được.
            if let Some(root) = self.root.get_untracked() {
                super::focus(&root);
            }
        }
    }

    fn slide_out(self, thing: Thing) {
        self.stop("hover");
        self.stop("tuck");
        self.out.set(Some(thing));
    }

    /// Cất khối đang trượt ra vào sau mép.
    pub fn slide_in(self) {
        self.stop("tuck");
        if self.out.with_untracked(Option::is_none) {
            return;
        }
        if let Some(el) = active().filter(|a| a.closest("[data-out]").ok().flatten().is_some()) {
            let _ = el.blur();
        }
        if self.out.with_untracked(|o| *o == Some(Thing::Widget(WidgetKind::Pomo))) {
            self.close_panel(Host::Pin);
        }
        self.out.set(None);
    }

    /// Chuột đang ở `p`: rời khỏi khối đang trượt ra thì một lát sau cất nó.
    pub(super) fn follow_out(self, p: Point) {
        if self.out.with_untracked(Option::is_none) {
            return;
        }
        let under = document().element_from_point(p.0 as f32, p.1 as f32);
        if under.is_some_and(|e| e.closest("[data-out]").ok().flatten().is_some()) {
            self.stop("tuck");
        } else if !self.waiting("tuck") {
            self.wait_in();
        }
    }

    fn wait_in(self) {
        self.later("tuck", LEAVE, move || if self.held.get_untracked() || self.in_use() { self.wait_in() } else { self.slide_in() });
    }

    /// Đang mở bảng chọn, đang sửa ghi chú hay đang gõ trong khối đó thì chưa cất.
    fn in_use(self) -> bool {
        // Người dùng đã sang app khác thì con trỏ còn nằm trong ô cũng không phải là đang gõ.
        if !document().has_focus().unwrap_or(true) {
            return false;
        }
        let busy = self.out.with_untracked(|o| match o {
            Some(Thing::Widget(WidgetKind::Pomo)) => self.panel.with_untracked(|p| p.is_some_and(|(host, _)| host == Host::Pin)),
            Some(Thing::Note(id)) => self.picked.with_untracked(|p| p.as_ref() == Some(id)),
            _ => false,
        });
        let typing = |a: web_sys::HtmlElement| {
            matches!(a.tag_name().as_str(), "INPUT" | "TEXTAREA") && a.closest("[data-out]").ok().flatten().is_some()
        };
        busy || active().is_some_and(typing)
    }

    /// Vừa thả vào mép.
    pub(super) fn just_tucked(self) {
        self.later("shy", SHY, || {});
    }

    /// Khung và phần bên trong của một widget ghim, xem [`Seat`]. `tall` là widget cao bao nhiêu.
    pub(super) fn seat(self, thing: &Thing, home: Point, at: Option<place::Real>, tall: f64) -> Seat {
        match self.nook(thing) {
            Some(nook) => self.tucked(thing, nook, tall),
            None => {
                let stage = self.stage.get();
                let spot = stage.spot(at, home, self.wide(thing));
                // Bảng chọn mở ra ở sát đáy màn thì cả khối nhích lên.
                self.free_at(thing, spot.at_most(stage.h() - tall - 6.0))
            }
        }
    }
}
