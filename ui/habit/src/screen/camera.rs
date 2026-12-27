//! Camera của canvas: người dùng dời và thu phóng, hoặc màn tự bay tới thứ cần thấy rồi trở về chỗ cũ.

use crate::plan::{GHOST, LEAST, Window, Xy};
use crate::prelude::*;
use blitz_core::Spot;
use kit::geo::{Camera, Rect, bound};

const FLY_MS: u64 = 450;
/// Nhịp trượt trong lúc bay.
pub const FLY: &str = ".45s cubic-bezier(.3,.9,.3,1)";
/// Trên màn cảm ứng, chữ đang gõ và tên các bong bóng lúc mở màn không được nhỏ hơn mức này.
const LEGIBLE: f64 = 90.0;

/// Thứ camera đang phải cho thấy.
#[derive(Clone, Debug, PartialEq)]
pub enum Aim {
    /// Habit đang mở bảng chi tiết: đứng giữa phần canvas còn lại, to lên một chút.
    Habit(Id),
    /// Bong bóng ma của form đang mở.
    Ghost,
    /// Ghi chú, ảnh hay tên section đang gõ.
    Typing(Id),
}

impl State {
    /// Khung nhìn, trừ phần bị khay công cụ che. Đang gõ trên điện thoại thì khay đã cất.
    pub(crate) fn window(self) -> Window {
        let (w, h) = self.room.get();
        let foot = if !self.phone {
            104.0
        } else if self.writing() {
            0.0
        } else {
            84.0
        };
        Window { w, h, foot }
    }

    fn sheet(self) -> Xy {
        self.plan.with_untracked(|p| p.size)
    }

    // ---- Người dùng tự dời

    /// Từ giờ camera theo người dùng, không tự trở về nữa.
    pub(crate) fn steer(self) {
        self.own.set_value(true);
        self.back.set_value(None);
        // Đang bay dở thì dừng ở đúng chỗ đang thấy.
        if self.fly.get_untracked() {
            if let (Some(world), Some(view)) = (self.world.get_untracked(), self.view.get_untracked()) {
                let (r, v, k) = (world.get_bounding_client_rect(), view.get_bounding_client_rect(), self.scale());
                let zoom = r.width() / k / f64::from(world.offset_width()) * 100.0;
                self.camera.set(Camera { zoom, pan: Spot { x: (r.left() - v.left()) / k, y: (r.top() - v.top()) / k } });
            }
            self.fly.set(false);
        }
    }

    pub(crate) fn look(self, to: Camera) {
        let to = untrack(|| self.window()).held(to, self.sheet());
        if self.camera.get_untracked() != to {
            self.camera.set(to);
        }
    }

    pub(crate) fn pan_by(self, dx: f64, dy: f64) {
        self.steer();
        let c = self.camera.get_untracked();
        self.look(Camera { pan: Spot { x: c.pan.x + dx, y: c.pan.y + dy }, ..c });
    }

    /// Thu phóng quanh một điểm trên khung nhìn.
    pub(crate) fn zoom_at(self, zoom: f64, at: Spot) {
        self.steer();
        self.look(self.zoomed(zoom, at));
    }

    /// Bấm nút thu phóng: quanh giữa phần đang thấy, và trượt tới.
    pub(crate) fn zoom_to(self, zoom: f64) {
        self.steer();
        self.soar();
        self.look(self.zoomed(zoom, untrack(|| self.window()).middle()));
    }

    fn zoomed(self, zoom: f64, at: Spot) -> Camera {
        let least = untrack(|| self.window()).least(self.sheet());
        self.camera.get_untracked().zoomed(zoom.clamp(least, 200.0), at)
    }

    /// Bay về thấy trọn mọi thứ trên canvas.
    pub(crate) fn fit_all(self) {
        self.steer();
        // Điện thoại: lần bày lại sau không được tự phóng về cỡ lúc mở màn.
        self.own.set_value(self.phone);
        self.soar();
        self.camera.set(self.whole(LEAST));
    }

    // ---- Tự bay

    /// Cho lần đổi camera sắp tới trượt đi.
    fn soar(self) {
        if self.glide.get_untracked() && !calm_motion() {
            self.fly.set(true);
            self.later("fly", FLY_MS, move || self.fly.set(false));
        }
    }

    /// Lúc mở màn. Điện thoại xếp các section vừa bề ngang rồi, nên giữ cỡ đọc được và thấy phần đầu.
    fn first(self) -> Camera {
        self.whole(if self.phone { LEGIBLE } else { LEAST })
    }

    /// Thấy trọn mọi thứ, nhưng không nhỏ hơn `low`.
    fn whole(self, low: f64) -> Camera {
        let win = untrack(|| self.window());
        self.plan.with_untracked(|p| match p.bounds() {
            Some(r) => win.fit(&r, low, p.size),
            None => win.center(&Rect { x: 0.0, y: 0.0, w: p.size.0, h: p.size.1 }, 100.0, p.size),
        })
    }

    fn aimed(self) -> Option<(Aim, Rect)> {
        let (item, sec, sel) = (self.edit_item.get(), self.edit_sec.get(), self.sel.get());
        let making = self.form.with(Option::is_some);
        self.plan.with(|p| match (item, sec, sel) {
            (Some(id), ..) => p.items.get(&id).and_then(|r| {
                let paper = Rect { x: r.x - 20.0, y: r.y - 20.0, w: r.w + 40.0, h: r.h + 54.0 };
                let paints = self.scene.with(|s| s.thing(&id).is_some_and(|t| t.note)).then(|| p.paints(r));
                Some((Aim::Typing(id), bound([paper].into_iter().chain(paints))?))
            }),
            // Dưới tên là bảng màu.
            (_, Some(id), _) => p.pills.get(&id).map(|r| (Aim::Typing(id), Rect { x: r.cx() - 172.0, y: r.y, w: 344.0, h: 120.0 })),
            _ if self.phone => None,
            _ if making => p.ball(GHOST).map(|r| (Aim::Ghost, r)),
            (.., Some(id)) => p.ball(&id).map(|r| (Aim::Habit(id), r)),
            _ => None,
        })
    }

    fn toward(self, aim: &Aim, r: &Rect, base: Camera) -> Camera {
        let (win, size) = (untrack(|| self.window()), self.sheet());
        match aim {
            Aim::Habit(_) => win.center(r, base.zoom.max((base.zoom * 1.25).min(150.0)), size),
            Aim::Ghost => win.show_beside(base, r, super::make::FORM_WIDE + 2.0 * super::make::FORM_GAP, size),
            Aim::Typing(_) => {
                let zoom = if self.phone || self.touch { base.zoom.max(LEGIBLE) } else { base.zoom };
                win.show(base.zoomed(zoom, win.middle()), r, size)
            }
        }
    }

    /// Giữ camera đúng chỗ mỗi khi cửa sổ đổi cỡ, nội dung đổi, hay có thứ mới cần thấy.
    pub(crate) fn guide(self) {
        let aim = Memo::new(move |_| self.aimed());
        let all = Memo::new(move |_| self.plan.with(|p| (p.bounds(), p.size)));
        Effect::new(move |last: Option<Window>| {
            all.track();
            let (aim, win) = (aim.get(), self.window());
            if win.w == 0.0 || win.h == 0.0 {
                return win;
            }
            let which = aim.as_ref().map(|(a, _)| a.clone());
            let new = self.aim.with_value(|a| *a != which);
            self.aim.set_value(which);
            let now = self.camera.get_untracked();
            let to = match aim {
                None => {
                    let (now, own) = self.back.try_update_value(Option::take).flatten().unwrap_or((now, self.own.get_value()));
                    self.own.set_value(own);
                    if own { win.held(now, self.sheet()) } else { self.first() }
                }
                // Người dùng đã tự dời trong lúc đang nhìn vào thứ này: để yên.
                Some(_) if !new && self.back.with_value(Option::is_none) => win.held(now, self.sheet()),
                Some((aim, r)) => {
                    let base = self.back.try_update_value(|b| b.get_or_insert((now, self.own.get_value())).0).unwrap_or(now);
                    self.toward(&aim, &r, base)
                }
            };
            // Cửa sổ đang đổi cỡ thì canvas theo ngay; còn lại thì trượt, cả form đứng cạnh bong bóng ma.
            if (new || last == Some(win)) && (to != now || self.form.with_untracked(Option::is_some)) {
                self.soar();
            }
            if to != now {
                self.camera.set(to);
            }
            win
        });
    }

    /// Bay tới cho thấy một habit, vừa tạo hoặc mở từ màn khác.
    pub(crate) fn show_habit(self, id: Id) {
        self.later("show", 80, move || {
            if self.aim.with_value(Option::is_some) {
                return;
            }
            let (win, now) = (untrack(|| self.window()), self.camera.get_untracked());
            let Some(to) = self.plan.with_untracked(|p| p.ball(&id).map(|r| win.show(now, &r, p.size))) else { return };
            if to != now && win.w > 0.0 {
                self.own.set_value(true);
                self.soar();
                self.camera.set(to);
            }
        });
    }
}
