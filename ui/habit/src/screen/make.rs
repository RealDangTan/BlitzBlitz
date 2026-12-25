//! Form tạo habit: nổi cạnh bong bóng ma trên máy tính, là tấm trượt trên điện thoại. Các bước ở [`HabitForm`].

use super::camera::FLY;
use crate::plan::GHOST;
use crate::prelude::*;
use blitz_core::Habit;
use blitz_core::habits::{can_follow, follow_times};

pub const FORM_WIDE: f64 = 392.0;
/// Khoảng hở giữa form với bong bóng ma, và với mép màn.
pub const FORM_GAP: f64 = 20.0;

fn set(s: State, f: impl FnOnce(&mut Form)) {
    s.form.update(|form| {
        if let Some(form) = form {
            f(form);
        }
    });
}

fn part<T: Clone + Default + PartialEq + Send + Sync + 'static>(s: State, f: impl Fn(&Form) -> T + Send + Sync + 'static) -> Memo<T> {
    Memo::new(move |old: Option<&T>| s.form.with(|x| x.as_ref().map(&f)).or_else(|| old.cloned()).unwrap_or_default())
}

/// Giờ im lặng ban đêm, để nói trước giờ nhắc nào sẽ không kêu.
pub fn hush(s: State) -> Memo<Option<(u8, u8)>> {
    s.app.memo(|d, _| d.prefs().hush)
}

/// Habit khác, để lấy làm Cue. `but` là chính habit đang mở: bỏ nó, và bỏ những habit đang đứng sau nó.
pub fn others(s: State, but: Signal<Option<Id>>) -> Memo<Vec<Other>> {
    s.app.memo(move |d, _| {
        let but = but.get();
        let other = |h: &&Habit| but.as_ref().is_none_or(|id| can_follow(d, id, h));
        d.live_habits().into_iter().filter(other).map(|h| Other { id: h.id.clone(), name: h.name.clone(), icon: h.icon.clone(), hue: h.hue.as_str() }).collect()
    })
}

#[component]
fn Make(#[prop(optional)] box_ref: NodeRef<html::Form>) -> impl IntoView {
    let s = State::here();
    let all = others(s, calc(|| None));
    let view = Memo::new(move |old: Option<&FormView>| {
        let Some(f) = s.form.get() else { return old.cloned().unwrap_or_default() };
        let sections = s.scene.with(|x| x.groups.iter().map(|g| Choice { id: g.id.clone(), label: named(&g.name), hue: g.hue.as_str(), on: g.id == f.group }).collect());
        let when = all.with(|all| f.cue.phrase(all));
        let sched = Sched::from_goal(f.goal, f.daily).on_days(&f.weekdays);
        FormView { step: f.step, title: f.title, when, who: f.who, icon: f.icon, hue: f.hue.as_str(), sched, sections, least: f.least, full: f.full, journal: f.journal }
    });
    let group = move |id: Id| {
        let Some(hue) = s.group(&id).map(|g| g.hue) else { return };
        s.last_sec.set(id.clone());
        set(s, |f| {
            f.hue = if f.own { f.hue } else { hue };
            f.group = id;
            f.at = None;
        });
    };
    let cue = ViewFn::from(move || view! { <When others=all /> });
    view! {
        <HabitForm d=view phone=s.phone goal=true box_ref=box_ref name_ref=s.name_in cue=cue
            on_title=On::from(move |t| set(s, |f| f.title = t)) on_who=On::from(move |t| set(s, |f| f.who = t))
            on_group=On::from(group) on_sched=On::from(move |v: Sched| set(s, |f| (f.goal, f.weekdays, f.daily) = (v.goal(), v.weekdays(), v.daily)))
            on_icon=On::from(move |i| set(s, |f| f.icon = i)) on_hue=On::from(move |h| set(s, |f| (f.hue, f.own) = (to_hue(h), true)))
            on_least=On::from(move |t| set(s, |f| f.least = t)) on_full=On::from(move |t| set(s, |f| f.full = t)) on_journal=On::from(move |_| set(s, |f| f.journal = !f.journal))
            on_step=On::from(move |to| s.to_step(to)) on_next=On::from(move |()| s.next_step()) on_cancel=On::from(move |_| s.form.set(None)) />
    }
}

/// Bước "khi nào" của form.
#[component]
fn When(others: Memo<Vec<Other>>) -> impl IntoView {
    let s = State::here();
    let cue = part(s, |f| f.cue.clone());
    let hue = part(s, |f| f.hue.as_str());
    let change = On::from(move |new: CueDraft| {
        set(s, |f| {
            f.daily = follow_times(f.daily, f.cue.cue().as_ref(), new.cue().as_ref());
            f.cue = new;
        });
    });
    view! { <CuePick cue=cue others=others hue=hue hush=hush(s) ideas=true phone=s.phone on_change=change /> }
}

/// Section đang được đặt tên thì chưa có chữ nào.
pub fn named(name: &str) -> String {
    if name.trim().is_empty() { t!("Section mới").into() } else { name.into() }
}

#[component]
pub fn DeskForm() -> impl IntoView {
    let s = State::here();
    let on = calc(move || !s.phone && s.form.with(Option::is_some));
    // Đứng bên phải bong bóng ma, hết chỗ thì sang trái, và luôn nằm trọn trong khung. Không phóng theo canvas.
    let look = move || {
        let (w, h, tall, c) = (s.w.get(), s.h.get(), s.form_h.get(), s.camera.get());
        // Form đứng trong cả màn, còn bong bóng ma tính theo canvas nằm dưới thanh trên.
        let bar = h - s.room.get().1;
        let ghost = s.plan.with(|p| p.ball(GHOST)).unwrap_or_default().seen(&c);
        let (right, left) = (ghost.r() + FORM_GAP, ghost.x - FORM_GAP - FORM_WIDE);
        let x = if right + FORM_WIDE + FORM_GAP <= w || left < FORM_GAP { right } else { left };
        let x = x.min(w - FORM_WIDE - FORM_GAP).max(FORM_GAP);
        let y = (bar + ghost.cy() - tall / 2.0).min(h - 112.0 - tall).max(bar + 10.0);
        let slide = if s.fly.get() { format!("transition: left {FLY}, top {FLY}") } else { String::new() };
        format!("position: absolute; z-index: 4; left: {x}px; top: {y}px; width: {FORM_WIDE}px; animation: bz-rise .24s ease; {slide}")
    };
    let card = NodeRef::<html::Form>::new();
    Effect::new(move |_| {
        let Some(el) = card.get() else { return };
        let (seen, node) = (el.clone(), web_sys::Element::from(el));
        on_resize(&node, move || {
            let h = f64::from(seen.offset_height());
            if h > 0.0 && (h - s.form_h.get_untracked()).abs() > 1.0 {
                s.form_h.set(h);
            }
        });
    });
    view! {
        <Show when=yes!(on)>
            <div data-keep class="habit-form" style=look>
                <Make box_ref=card />
            </div>
        </Show>
    }
}

#[component]
pub fn PhoneForm() -> impl IntoView {
    let s = State::here();
    let on = calc(move || s.phone && s.form.with(Option::is_some));
    view! {
        <Show when=yes!(on)>
            <Sheet title=t!("Habit mới") pad="0 16px" on_close=On::from(move |_| s.form.set(None))>
                <Make />
            </Sheet>
        </Show>
    }
}
