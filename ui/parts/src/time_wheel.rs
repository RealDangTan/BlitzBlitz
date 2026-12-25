//! Chọn giờ và phút bằng hai bánh xe: vuốt, lăn chuột, kéo, bấm vào một hàng hoặc dùng phím mũi tên. Không phải gõ.
use crate::dom;
use crate::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{HtmlElement, ScrollBehavior, ScrollToOptions};

/// Số hàng thấy được. Hàng đang chọn nằm giữa.
const SEEN: usize = 5;
/// Bánh xe đứng yên chừng này thì coi như đã chọn xong.
const STILL_MS: u64 = 120;

#[component]
pub fn TimeWheel(
    #[prop(into)] value: Signal<Minute>,
    /// Tên của giờ này, như "Giờ bắt đầu".
    #[prop(into)]
    label: Signal<String>,
    /// Mới là gợi ý, chưa phải giờ đã chọn: dải giữa màu xám.
    #[prop(into, optional)]
    quiet: Signal<bool>,
    /// Giờ kết thúc phải sau giờ này. Những hàng không chọn được thì mờ, và có thêm 24:00.
    #[prop(into, optional)]
    after: Signal<Option<Minute>>,
    #[prop(into, optional)] phone: Signal<bool>,
    /// Đặt con trỏ vào bánh xe giờ khi vừa hiện ra, để dùng phím mũi tên được ngay.
    #[prop(optional)]
    focus: bool,
    #[prop(into, optional)] on_pick: On<Minute>,
) -> impl IntoView {
    let row = calc(move || if phone.get() { 44.0 } else { 40.0 });
    let tall = calc(move || row.get() * SEEN as f64);
    let (hour, minute) = (calc(move || value.get() / 60), calc(move || value.get() % 60));
    let hours = Memo::new(move |_| (0..=if after.with(Option::is_some) { 24 } else { 23 }).collect::<Vec<u16>>());
    let minutes = (0..60).collect::<Vec<u16>>();
    // Hàng đầu và hàng cuối còn chọn được ở mỗi bánh xe.
    let hour_ends = calc(move || (after.get().map_or(0, |a| (a + 1) / 60), 24));
    let minute_ends = calc(move || match hour.get() {
        24 => (0, 0),
        h => (after.get().filter(|a| a / 60 == h).map_or(0, |a| a % 60 + 1), 59),
    });
    let give = move |t: Minute| on_pick.call(allowed(t, after.get_untracked()));
    let on_hour = On::from(move |h: u16| give(h * 60 + minute.get_untracked()));
    let on_minute = On::from(move |m: u16| give(hour.get_untracked() * 60 + m));
    let band = calc(move || if quiet.get() { "border-color: var(--line-2); background: var(--dock)" } else { "border-color: #4cc3ff; background: var(--sky)" });
    let name = move |part: &'static str| calc(move || format!("{}, {part}", label.get()));
    // Vòng focus thường bị lớp mờ hai đầu cắt mất, nên bánh xe đang nhận phím thì hàng giữa của nó đậm hơn.
    view! {
        <div>
            <style>"[data-wheel]{outline:0}[data-wheel]:focus-visible{background:linear-gradient(transparent calc(50% - 17px),rgba(37,96,240,.2) 0 calc(50% + 14px),transparent 0)}"</style>
            <div role="group" aria-label=at!(label) style=css!("position: relative; height: {}px; border: 2px solid var(--line); border-radius: 16px; background: var(--page); display: grid; grid-template-columns: minmax(0, 1fr) 12px minmax(0, 1fr); padding: 0 8px", tall)>
                <span aria-hidden="true" style=css!("position: absolute; left: 6px; right: 6px; top: calc(50% - {}px / 2); height: {}px; box-sizing: border-box; border-style: solid; border-width: 2px 2px 4px; border-radius: 12px; {}", row, row, band) />
                <Wheel rows=hours value=hour label=name(t!("giờ")) ends=hour_ends row=row focus=focus quiet=quiet on_pick=on_hour />
                <span aria-hidden="true" style="position: relative; align-self: center; text-align: center; margin-top: -5px; font: 800 24px/1 Nunito, sans-serif; color: var(--sky-ink)">":"</span>
                <Wheel rows=minutes value=minute label=name(t!("phút")) ends=minute_ends row=row two=true quiet=quiet on_pick=on_minute />
            </div>
        </div>
    }
}

/// Chọn phải hàng mờ thì lấy giờ sớm nhất còn được, để đổi giờ trước hay phút trước đều xong.
fn allowed(t: Minute, after: Option<Minute>) -> Minute {
    after.map_or(t, |a| t.max(a + 1)).min(1440)
}

/// Chỗ đứng của một bánh xe, và ai đang làm nó lăn.
#[derive(Clone, Copy)]
struct Roll {
    wheel: NodeRef<html::Div>,
    rows: Signal<Vec<u16>>,
    value: Signal<u16>,
    row: Signal<f64>,
    quiet: Signal<bool>,
    on_pick: On<u16>,
    /// Hàng đang ở giữa, đổi theo lúc còn đang lăn.
    mid: RwSignal<usize>,
    /// Đang tự lăn tới hàng nào. Trống là đang theo ngón tay.
    aim: StoredValue<Option<usize>>,
    /// Người dùng đang xoay, tính tới lúc bánh xe đứng hẳn. Giờ vừa chọn phải cất xong mới về lại `value`, nên trong
    /// lúc này `value` có thể còn cũ: cứ theo tay người dùng.
    own: StoredValue<bool>,
    /// Đang giữ chuột kéo.
    held: StoredValue<bool>,
    still: StoredValue<Option<TimeoutHandle>>,
}

impl Roll {
    fn at(self, v: u16) -> usize {
        self.rows.with_untracked(|r| r.iter().position(|x| *x == v).unwrap_or(0))
    }

    fn now(self) -> usize {
        self.at(self.value.get_untracked())
    }

    fn last(self) -> usize {
        self.rows.with_untracked(Vec::len).saturating_sub(1)
    }

    fn slide(self, i: usize, smooth: bool) {
        let Some(el) = self.wheel.try_get_untracked().flatten() else { return };
        self.aim.set_value(Some(i));
        let to = ScrollToOptions::new();
        to.set_top(i as f64 * self.row.get_untracked());
        to.set_behavior(if smooth && !calm_motion() { ScrollBehavior::Smooth } else { ScrollBehavior::Instant });
        el.scroll_to_with_scroll_to_options(&to);
    }

    fn pick(self, i: usize) {
        let Some(v) = self.rows.with_untracked(|r| r.get(i).copied()) else { return };
        if v != self.value.get_untracked() || self.quiet.get_untracked() {
            self.on_pick.call(v);
        }
    }

    /// Người dùng chọn hàng này: lăn tới đó.
    fn go(self, i: usize) {
        self.own.set_value(true);
        self.slide(i, true);
        self.pick(i);
        self.rest();
    }

    /// Đi `n` hàng, tính từ hàng đang nhắm tới, nên lăn nhanh mấy cũng không mất nấc nào.
    fn by(self, n: i32) {
        let from = if self.own.get_value() { self.aim.get_value().unwrap_or(self.mid.get_untracked()) } else { self.now() };
        self.go((from as i32 + n).clamp(0, self.last() as i32) as usize);
    }

    fn rest(self) {
        self.stop();
        self.still.set_value(set_timeout_with_handle(move || self.settle(), std::time::Duration::from_millis(STILL_MS)).ok());
    }

    fn stop(self) {
        self.still.update_value(|t| t.take().iter().for_each(TimeoutHandle::clear));
    }

    /// Bánh xe đã đứng: hàng ở giữa là hàng được chọn. Lần đứng sau đó mà giờ được cất vẫn khác thì lăn về giờ ấy.
    fn settle(self) {
        if self.held.try_get_value() != Some(false) {
            return;
        }
        let i = self.mid.get_untracked();
        // Máy chậm khựng lại giữa đường thì đi nốt, không nhầm là người dùng đã chọn hàng này.
        if let Some(to) = self.aim.get_value().filter(|to| *to != i) {
            self.slide(to, false);
            self.mid.set(to);
            return self.rest();
        }
        self.aim.set_value(None);
        let own = self.own.get_value();
        self.own.set_value(false);
        if i == self.now() {
            return;
        }
        if own {
            self.pick(i);
            self.rest();
        } else {
            self.slide(self.now(), true);
        }
    }
}

/// Một bánh xe. Khung cuộn thật của trình duyệt, nên ngón tay vuốt được và nó tự dừng đúng hàng.
#[component]
fn Wheel(
    #[prop(into)] rows: Signal<Vec<u16>>,
    #[prop(into)] value: Signal<u16>,
    #[prop(into)] label: Signal<String>,
    /// Hàng đầu và hàng cuối còn chọn được. Ngoài khoảng này thì mờ.
    ends: Signal<(u16, u16)>,
    /// Chiều cao một hàng.
    row: Signal<f64>,
    /// Luôn viết đủ hai chữ số.
    #[prop(optional)]
    two: bool,
    #[prop(optional)] focus: bool,
    quiet: Signal<bool>,
    on_pick: On<u16>,
) -> impl IntoView {
    let wheel = NodeRef::<html::Div>::new();
    let mid = RwSignal::new(0);
    let roll = Roll { wheel, rows, value, row, quiet, on_pick, mid, aim: StoredValue::new(None), own: StoredValue::new(false), held: StoredValue::new(false), still: StoredValue::new(None) };
    mid.set(roll.now());
    let moved = StoredValue::new(false);
    let spare = StoredValue::new(0.0);
    let words = move |v: u16| if two { format!("{v:02}") } else { v.to_string() };

    Effect::new(move |was: Option<bool>| {
        let i = roll.at(value.get());
        let Some(el) = wheel.get() else { return false };
        if was != Some(true) {
            // Trang xếp hình xong mới cuộn được.
            request_animation_frame(move || {
                roll.slide(i, false);
                if focus {
                    dom::focus(&el);
                }
            });
        } else if !roll.own.get_value() && mid.get_untracked() != i {
            roll.slide(i, true);
        }
        true
    });
    on_cleanup(move || roll.stop());
    let on_scroll = move |_: ev::Event| {
        let Some(el) = wheel.get_untracked() else { return };
        // Không tự lăn tới đâu cả mà vẫn cuộn, tức là ngón tay đang vuốt.
        if roll.aim.get_value().is_none() {
            roll.own.set_value(true);
        }
        let i = ((el.scroll_top() as f64 / row.get_untracked()).round().max(0.0) as usize).min(roll.last());
        mid.maybe_update(|m| std::mem::replace(m, i) != i);
        roll.rest();
    };
    // Lăn một nấc chuột là một hàng. Bàn di thì cộng dồn cho đủ một hàng.
    let on_wheel = move |e: ev::WheelEvent| {
        e.prevent_default();
        let d = e.delta_y();
        if e.delta_mode() != 0 || d.abs() >= 60.0 {
            spare.set_value(0.0);
            roll.by(d.signum() as i32);
            return;
        }
        let all = spare.get_value() + d;
        let n = (all / row.get_untracked()).trunc();
        spare.set_value(all - n * row.get_untracked());
        if n != 0.0 {
            roll.by(n as i32);
        }
    };
    // Ngón tay thì trình duyệt tự cuộn; chuột thì kéo ở đây.
    let on_down = move |e: ev::PointerEvent| {
        roll.aim.set_value(None);
        moved.set_value(false);
        let Some(el) = wheel.get_untracked().filter(|_| e.pointer_type() == "mouse" && e.button() == 0) else { return };
        let (from, first, last) = (e.client_y() as f64, mid.get_untracked() as f64, roll.last() as f64);
        let zoom = Some(el.get_bounding_client_rect().height() / el.offset_height() as f64).filter(|z| z.is_finite() && *z > 0.0).unwrap_or(1.0);
        Drag::start(
            move |e| {
                let pulled = (e.client_y() as f64 - from) / zoom;
                if moved.try_get_value() == Some(false) && pulled.abs() > 6.0 {
                    moved.set_value(true);
                    roll.held.set_value(true);
                    roll.own.set_value(true);
                }
                // Kéo được nửa hàng thì sang hàng kế. Thả tay mới tính là chọn.
                if roll.held.try_get_value() == Some(true) {
                    let to = (first - pulled / row.get_untracked()).round().clamp(0.0, last) as usize;
                    if roll.aim.get_value() != Some(to) {
                        roll.slide(to, true);
                    }
                }
            },
            move |_| {
                if roll.held.try_get_value() == Some(true) {
                    roll.held.set_value(false);
                    roll.go(roll.aim.get_value().unwrap_or(mid.get_untracked()));
                }
            },
        );
    };
    let on_key = move |e: ev::KeyboardEvent| {
        match e.key().as_str() {
            "ArrowDown" => roll.by(1),
            "ArrowUp" => roll.by(-1),
            "PageDown" => roll.by(5),
            "PageUp" => roll.by(-5),
            "Home" => roll.go(0),
            "End" => roll.go(roll.last()),
            key @ ("ArrowLeft" | "ArrowRight") => beside(&e, key == "ArrowRight"),
            _ => return,
        }
        e.prevent_default();
        e.stop_propagation();
    };
    let (last, now) = (calc(move || rows.with(|r| r.last().copied().unwrap_or(0))), calc(move || words(value.get())));
    view! {
        <div node_ref=wheel data-wheel role="spinbutton" tabindex="0" aria-label=at!(label) aria-valuemin="0" aria-valuemax=at!(last) aria-valuenow=at!(value) aria-valuetext=at!(now)
            on:scroll=on_scroll on:wheel=on_wheel on:pointerdown=on_down on:keydown=on_key
            style=css!("position: relative; height: 100%; box-sizing: border-box; padding: calc({}px * 2) 0; overflow: hidden auto; overscroll-behavior: contain; scroll-snap-type: y mandatory; scrollbar-width: none; touch-action: pan-y; border-radius: 12px; user-select: none; -webkit-user-select: none; cursor: grab; -webkit-mask-image: linear-gradient(transparent, #000 34%, #000 66%, transparent); mask-image: linear-gradient(transparent, #000 34%, #000 66%, transparent)", row)>
            <Each list=rows key=|_, v| *v let:v>
                {
                    let i = move || rows.with(|r| r.iter().position(|x| *x == v.get()).unwrap_or(0));
                    let look = calc(move || {
                        let ink = match mid.get().abs_diff(i()) {
                            0 => "font-size: 24px; color: var(--sky-ink)",
                            1 => "font-size: 18px; color: var(--ink-2)",
                            _ => "font-size: 16px; color: var(--ink-3)",
                        };
                        let (first, last) = ends.get();
                        if v.get() < first || v.get() > last { format!("{ink}; opacity: .35") } else { ink.to_owned() }
                    });
                    let press = move |_: ev::MouseEvent| {
                        if !moved.get_value() {
                            roll.go(roll.at(v.get_untracked()));
                        }
                    };
                    view! {
                        <div aria-hidden="true" on:click=press style=css!("height: {}px; box-sizing: border-box; padding-bottom: 2px; scroll-snap-align: center; display: flex; align-items: center; justify-content: center; font-family: Nunito, sans-serif; font-weight: 800; line-height: 1; {}", row, look)>
                            <span>{move || words(v.get())}</span>
                        </div>
                    }
                }
            </Each>
        </div>
    }
}

/// Phím trái phải: sang bánh xe bên cạnh.
fn beside(e: &ev::KeyboardEvent, right: bool) {
    let Some(me) = e.current_target().and_then(|t| t.dyn_into::<HtmlElement>().ok()) else { return };
    let Some(all) = me.closest("[data-wheels]").ok().flatten() else { return };
    let wheels = dom::all(&all, "[data-wheel]");
    let Some(i) = wheels.iter().position(|w| *w == me) else { return };
    let to = if right { i + 1 } else { i.wrapping_sub(1) };
    if let Some(el) = wheels.get(to) {
        dom::focus(el);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_end_is_at_least_a_minute_after_the_start() {
        let two = 14 * 60;
        assert_eq!([two - 60, two, two + 1, two + 45].map(|t| allowed(t, Some(two))), [two + 1, two + 1, two + 1, two + 45]);
        assert_eq!(allowed(0, Some(23 * 60 + 59)), 1440);
    }

    #[test]
    fn nothing_goes_past_midnight() {
        assert_eq!(allowed(24 * 60 + 30, Some(9 * 60)), 1440);
        assert_eq!(allowed(23 * 60 + 59, None), 23 * 60 + 59);
    }
}
