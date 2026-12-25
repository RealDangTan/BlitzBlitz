//! Chọn giờ và phút bằng hai bánh xe quay vòng: hết 23 lại tới 0, hết 59 lại tới 00. Vuốt, lăn chuột, kéo, bấm vào một
//! hàng hoặc dùng phím mũi tên. Không bắt gõ; ai muốn gõ thì bấm đúp vào bánh xe giờ hay phút.
use crate::dom;
use crate::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{HtmlElement, ScrollBehavior, ScrollToOptions};

/// Số hàng thấy được. Hàng đang chọn nằm giữa.
const SEEN: usize = 5;
/// Bánh xe đứng yên chừng này thì coi như đã chọn xong.
const STILL_MS: u64 = 120;
/// Hai lần bấm cách nhau dưới chừng này là bấm đúp. Tự đếm, vì trên điện thoại trình duyệt không báo.
const TWICE_MS: f64 = 450.0;
/// Từ lượt giữa ra mỗi đầu còn ít nhất chừng này hàng, để vuốt mạnh cũng khó chạm đầu.
const SPARE: usize = 60;

/// Vòng focus thường bị lớp mờ hai đầu cắt mất, nên bánh xe đang nhận phím thì hàng giữa của nó đậm hơn. Cỡ và màu của mỗi
/// hàng đi theo chỗ đứng so với hàng giữa, viết ở đây để từng hàng không phải tự tính.
const STYLE: &str = "[data-wheel]{outline:0}[data-wheel]:focus-visible{background:linear-gradient(transparent calc(50% - 17px),rgba(37,96,240,.2) 0 calc(50% + 14px),transparent 0)}\
[data-wheel]>div{height:var(--row);box-sizing:border-box;padding-bottom:2px;scroll-snap-align:center;display:flex;align-items:center;justify-content:center;font:800 16px/1 Nunito,sans-serif;color:var(--ink-3)}\
[data-wheel]>[data-mid]+div,[data-wheel]>div:has(+[data-mid]){font-size:18px;color:var(--ink-2)}\
[data-wheel]>[data-mid]{font-size:24px;color:var(--sky-ink)}\
[data-wheel]>[data-off]{opacity:.35}";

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
    let hours = Memo::new(move |_| if after.with(Option::is_some) { 25 } else { 24 });
    // Số đầu và số cuối còn chọn được ở mỗi bánh xe.
    let hour_ends = Memo::new(move |_| (after.get().map_or(0, |a| (a + 1) / 60), 24));
    let minute_ends = Memo::new(move |_| match hour.get() {
        24 => (0, 0),
        h => (after.get().filter(|a| a / 60 == h).map_or(0, |a| a % 60 + 1), 59),
    });
    let give = move |t: Minute| on_pick.call(allowed(t, after.get_untracked()));
    let on_hour = On::from(move |h: u16| give(h * 60 + minute.get_untracked()));
    let on_minute = On::from(move |m: u16| give(hour.get_untracked() * 60 + m));
    let band = calc(move || if quiet.get() { "border-color: var(--line-2); background: var(--dock)" } else { "border-color: #4cc3ff; background: var(--sky)" });
    let name = move |part: &'static str| calc(move || format!("{}, {part}", label.get()));
    view! {
        <div>
            <style>{STYLE}</style>
            <div role="group" aria-label=at!(label) style=css!("position: relative; height: {}px; border: 2px solid var(--line); border-radius: 16px; background: var(--page); display: grid; grid-template: 100% / minmax(0, 1fr) 12px minmax(0, 1fr); padding: 0 8px", tall)>
                <span aria-hidden="true" style=css!("position: absolute; left: 6px; right: 6px; top: calc(50% - {}px / 2); height: {}px; box-sizing: border-box; border-style: solid; border-width: 2px 2px 4px; border-radius: 12px; {}", row, row, band) />
                {move || view! { <Wheel count=hours.get() value=hour label=name(t!("giờ")) ends=hour_ends row=row focus=focus quiet=quiet on_pick=on_hour /> }}
                <span aria-hidden="true" style="position: relative; align-self: center; text-align: center; margin-top: -5px; font: 800 24px/1 Nunito, sans-serif; color: var(--sky-ink)">":"</span>
                <Wheel count=60 value=minute label=name(t!("phút")) ends=minute_ends row=row two=true quiet=quiet on_pick=on_minute />
            </div>
        </div>
    }
}

/// Chọn phải hàng mờ thì lấy giờ sớm nhất còn được, để đổi giờ trước hay phút trước đều xong.
fn allowed(t: Minute, after: Option<Minute>) -> Minute {
    after.map_or(t, |a| t.max(a + 1)).min(1440)
}

/// Các số từ 0 tới `count - 1`, viết lặp lại nhiều lượt nối nhau nên cuộn hết số cuối là gặp lại số đầu. Bánh xe đứng ở
/// lượt giữa; lăn sang lượt khác rồi dừng thì lặng lẽ về lại lượt giữa.
#[derive(Clone, Copy)]
struct Ring {
    count: usize,
}

impl Ring {
    fn turns(self) -> usize {
        SPARE.div_ceil(self.count) * 2 + 1
    }

    fn last(self) -> usize {
        self.turns() * self.count - 1
    }

    fn value(self, i: usize) -> u16 {
        (i % self.count) as u16
    }

    /// Vẫn số của hàng `i`, ở lượt giữa.
    fn home(self, i: usize) -> usize {
        self.turns() / 2 * self.count + i % self.count
    }

    /// Hàng mang số `v` gần hàng `i` nhất. Từ 59 tới 0 là một hàng, không phải lăn ngược cả vòng.
    fn near(self, i: usize, v: u16) -> usize {
        let ahead = (v as usize % self.count + self.count - i % self.count) % self.count;
        let back = self.count - ahead;
        if (ahead <= back && i + ahead <= self.last()) || back > i { i + ahead } else { i - back }
    }
}

/// Chỗ đứng của một bánh xe, và ai đang làm nó lăn.
#[derive(Clone, Copy)]
struct Roll {
    wheel: NodeRef<html::Div>,
    ring: Ring,
    value: Signal<u16>,
    row: Signal<f64>,
    quiet: Signal<bool>,
    on_pick: On<u16>,
    /// Hàng đang ở giữa, đổi theo lúc còn đang lăn.
    mid: RwSignal<usize>,
    /// Đang tự lăn tới hàng nào. Trống là đang đứng, hoặc đang theo ngón tay.
    aim: StoredValue<Option<usize>>,
    /// Người dùng vừa xoay mà chưa chọn. Đợi yên một nhịp rồi mới chọn, nên lăn từ 22 qua 23 tới 1 không ghi lại giờ nào ở
    /// giữa đường.
    own: StoredValue<bool>,
    /// Đang giữ chuột kéo.
    held: StoredValue<bool>,
    still: StoredValue<Option<TimeoutHandle>>,
}

impl Roll {
    /// Hàng đang nhắm tới, hoặc hàng đang ở giữa khi không tự lăn đi đâu.
    fn target(self) -> usize {
        self.aim.get_value().unwrap_or(self.mid.get_untracked())
    }

    fn slide(self, i: usize, smooth: bool) {
        let Some(el) = self.wheel.try_get_untracked().flatten() else { return };
        self.aim.set_value(Some(i));
        scroll(&el, i as f64 * self.row.get_untracked(), smooth);
    }

    /// Về lượt giữa để phía nào cũng còn chỗ lăn tiếp. Nhảy trọn vòng nên mắt không thấy gì đổi.
    fn center(self) {
        let i = self.mid.get_untracked();
        let by = self.ring.home(i) as isize - i as isize;
        let Some(el) = self.wheel.try_get_untracked().flatten().filter(|_| by != 0) else { return };
        let shift = |i: usize| i.saturating_add_signed(by).min(self.ring.last());
        self.mid.set(shift(i));
        self.aim.update_value(|a| *a = a.map(shift));
        scroll(&el, el.scroll_top() as f64 + by as f64 * self.row.get_untracked(), false);
    }

    fn pick(self, i: usize) {
        let v = self.ring.value(i);
        if v != self.value.get_untracked() || self.quiet.get_untracked() {
            self.on_pick.call(v);
        }
    }

    /// Người dùng muốn hàng này: lăn tới đó, yên một nhịp thì chọn.
    fn go(self, i: usize) {
        self.own.set_value(true);
        self.slide(i, true);
        self.rest();
    }

    /// Đi `n` hàng, tính từ hàng đang nhắm tới, nên lăn nhanh mấy cũng không mất nấc nào.
    fn by(self, n: isize) {
        self.center();
        self.go(self.target().saturating_add_signed(n).min(self.ring.last()));
    }

    fn rest(self) {
        self.stop();
        self.still.set_value(set_timeout_with_handle(move || self.settle(), std::time::Duration::from_millis(STILL_MS)).ok());
    }

    fn stop(self) {
        self.still.update_value(|t| t.take().iter().for_each(TimeoutHandle::clear));
    }

    /// Đã yên một nhịp. Nhịp đầu thì chọn hàng người dùng muốn. Nhịp sau, khi bánh xe đứng hẳn, thì khớp nó với giờ được
    /// cất, có thể khác vì chọn phải hàng mờ.
    fn settle(self) {
        if self.held.try_get_value() != Some(false) {
            return;
        }
        if self.own.get_value() {
            self.own.set_value(false);
            self.pick(self.target());
            return self.rest();
        }
        let i = self.mid.get_untracked();
        // Máy chậm khựng lại giữa đường thì đi nốt.
        if let Some(to) = self.aim.get_value().filter(|to| *to != i) {
            self.slide(to, false);
            self.mid.set(to);
            return self.rest();
        }
        self.aim.set_value(None);
        let now = self.value.get_untracked();
        if self.ring.value(i) == now {
            self.center();
        } else {
            self.slide(self.ring.near(i, now), true);
        }
    }

    /// Bánh xe sắp biến mất, như khi bấm ra ngoài để đóng bảng: hàng vừa xoay tới mà chưa kịp chọn thì chọn luôn.
    fn end(self) {
        self.stop();
        if self.own.get_value() && !self.held.get_value() {
            self.pick(self.target());
        }
    }
}

fn scroll(el: &HtmlElement, top: f64, smooth: bool) {
    let to = ScrollToOptions::new();
    to.set_top(top);
    to.set_behavior(if smooth && !calm_motion() { ScrollBehavior::Smooth } else { ScrollBehavior::Instant });
    el.scroll_to_with_scroll_to_options(&to);
}

/// Giao diện phóng to thu nhỏ được, nên khoảng cách của con trỏ phải chia cho số này mới ra px của bánh xe.
fn zoom(el: &HtmlElement) -> f64 {
    Some(el.get_bounding_client_rect().height() / el.offset_height() as f64).filter(|z| z.is_finite() && *z > 0.0).unwrap_or(1.0)
}

/// Một bánh xe. Khung cuộn thật của trình duyệt, nên ngón tay vuốt được và nó tự dừng đúng hàng.
#[component]
fn Wheel(
    /// Bao nhiêu số trong một vòng, đếm từ 0.
    count: usize,
    #[prop(into)] value: Signal<u16>,
    #[prop(into)] label: Signal<String>,
    /// Số đầu và số cuối còn chọn được. Ngoài khoảng này thì mờ.
    ends: Memo<(u16, u16)>,
    /// Chiều cao một hàng.
    row: Signal<f64>,
    /// Luôn viết đủ hai chữ số.
    #[prop(optional)]
    two: bool,
    #[prop(optional)] focus: bool,
    quiet: Signal<bool>,
    on_pick: On<u16>,
) -> impl IntoView {
    let ring = Ring { count };
    let most = count as u16 - 1;
    let wheel = NodeRef::<html::Div>::new();
    let mid = RwSignal::new(ring.home(value.get_untracked().into()));
    let roll = Roll { wheel, ring, value, row, quiet, on_pick, mid, aim: StoredValue::new(None), own: StoredValue::new(false), held: StoredValue::new(false), still: StoredValue::new(None) };
    let moved = StoredValue::new(false);
    let spare = StoredValue::new(0.0);
    let words = move |v: u16| if two { format!("{v:02}") } else { v.to_string() };

    Effect::new(move |was: Option<bool>| {
        let v = value.get();
        let Some(el) = wheel.get() else { return false };
        if was != Some(true) {
            // Trang xếp hình xong mới cuộn được.
            request_animation_frame(move || {
                roll.slide(ring.home(v.into()), false);
                if focus {
                    dom::focus(&el);
                }
            });
        } else if !roll.own.get_value() && ring.value(roll.target()) != v {
            roll.slide(ring.near(roll.target(), v), true);
        }
        true
    });
    on_cleanup(move || roll.end());
    let on_scroll = move |_: ev::Event| {
        let Some(el) = wheel.get_untracked() else { return };
        let i = ((el.scroll_top() as f64 / row.get_untracked()).round().max(0.0) as usize).min(ring.last());
        let turned = mid.get_untracked() != i;
        if turned {
            mid.set(i);
        }
        // Không tự lăn tới đâu cả mà hàng giữa vẫn đổi, tức là ngón tay đang vuốt.
        let hand = roll.aim.get_value().is_none();
        if hand && turned {
            roll.own.set_value(true);
        }
        // Lăn từng nấc thì nhịp chờ tính từ nấc cuối, không đợi bánh xe lăn hết đường.
        if hand || !roll.own.get_value() {
            roll.rest();
        }
    };
    // Lăn một nấc chuột là một hàng. Bàn di thì cộng dồn cho đủ một hàng.
    let on_wheel = move |e: ev::WheelEvent| {
        e.prevent_default();
        let d = e.delta_y();
        if e.delta_mode() != 0 || d.abs() >= 60.0 {
            spare.set_value(0.0);
            roll.by(d.signum() as isize);
            return;
        }
        let all = spare.get_value() + d;
        let n = (all / row.get_untracked()).trunc();
        spare.set_value(all - n * row.get_untracked());
        if n != 0.0 {
            roll.by(n as isize);
        }
    };
    // Ngón tay thì trình duyệt tự cuộn; chuột thì kéo ở đây.
    let on_down = move |e: ev::PointerEvent| {
        moved.set_value(false);
        let mouse = e.pointer_type() == "mouse";
        if !mouse {
            roll.aim.set_value(None);
        }
        let Some(el) = wheel.get_untracked().filter(|_| mouse && e.button() == 0) else { return };
        let (from, first, last) = (e.client_y() as f64, mid.get_untracked() as f64, ring.last() as f64);
        let zoom = zoom(&el);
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
                    roll.go(roll.target());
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
            "Home" => roll.go(ring.near(roll.target(), 0)),
            "End" => roll.go(ring.near(roll.target(), most)),
            key @ ("ArrowLeft" | "ArrowRight") => beside(&e, key == "ArrowRight"),
            _ => return,
        }
        e.prevent_default();
        e.stop_propagation();
    };

    // ---- Bấm một lần thì chọn hàng đó, bấm đúp thì gõ.
    let typing = RwSignal::new(false);
    let field = NodeRef::<html::Input>::new();
    let pressed = StoredValue::new(f64::NEG_INFINITY);
    let on_press = move |e: ev::MouseEvent| {
        let Some(el) = wheel.get_untracked().filter(|_| !moved.get_value()) else { return };
        let before = pressed.get_value();
        pressed.set_value(e.time_stamp());
        if e.time_stamp() - before < TWICE_MS {
            typing.set(true);
            return;
        }
        let area = el.get_bounding_client_rect();
        let off = (e.client_y() as f64 - area.top() - area.height() / 2.0) / zoom(&el);
        roll.go(((el.scroll_top() as f64 + off) / row.get_untracked()).round().clamp(0.0, ring.last() as f64) as usize);
    };
    Effect::new(move |_| {
        if let Some(el) = field.get() {
            dom::focus(&el);
            el.select();
        }
    });
    // Số quá lớn thì lấy số lớn nhất, để trống thì thôi. Ô vừa đóng còn báo rời ô thêm một lần, lúc đó không làm gì nữa.
    let shut = move |save: bool| {
        if typing.try_get_untracked() != Some(true) {
            return;
        }
        typing.set(false);
        let typed = field.get_untracked().map(|el| el.value()).unwrap_or_default();
        let digits: String = typed.chars().filter(char::is_ascii_digit).collect();
        if let Some(v) = digits.parse::<u16>().ok().filter(|_| save) {
            roll.go(ring.near(roll.target(), v.min(most)));
        }
    };
    let on_type_key = move |e: ev::KeyboardEvent| {
        let save = match e.key().as_str() {
            "Enter" => true,
            "Escape" => false,
            _ => return,
        };
        // Esc ở đây chỉ bỏ số đang gõ, không đóng cả trang.
        e.prevent_default();
        e.stop_propagation();
        shut(save);
        if let Some(el) = wheel.get_untracked() {
            dom::focus(&el);
        }
    };

    let now = calc(move || words(value.get()));
    let is_mid = Selector::new(move || mid.get());
    let rows = (0..=ring.last())
        .map(|i| {
            let (v, is_mid) = (ring.value(i), is_mid.clone());
            let off = move || {
                let (first, last) = ends.get();
                v < first || v > last
            };
            view! {
                <div aria-hidden="true" data-mid=move || is_mid.selected(&i) data-off=off>
                    <span>{words(v)}</span>
                </div>
            }
        })
        .collect_view();
    view! {
        <div style="position: relative; min-width: 0; height: 100%">
            <div node_ref=wheel data-wheel role="spinbutton" tabindex="0" aria-label=at!(label) aria-valuemin="0" aria-valuemax=most aria-valuenow=at!(value) aria-valuetext=at!(now)
                on:scroll=on_scroll on:wheel=on_wheel on:pointerdown=on_down on:click=on_press on:keydown=on_key
                style=css!("--row: {}px; position: relative; height: 100%; box-sizing: border-box; padding: calc(var(--row) * 2) 0; overflow: hidden auto; overscroll-behavior: contain; scroll-snap-type: y mandatory; scrollbar-width: none; touch-action: pan-y; border-radius: 12px; user-select: none; -webkit-user-select: none; cursor: grab; -webkit-mask-image: linear-gradient(transparent, #000 34%, #000 66%, transparent); mask-image: linear-gradient(transparent, #000 34%, #000 66%, transparent)", row)>
                {rows}
            </div>
            {move || {
                typing.get().then(|| {
                    view! {
                        <input node_ref=field aria-label=at!(label) inputmode="numeric" maxlength="2" autocomplete="off" value=words(ring.value(roll.target())) on:keydown=on_type_key on:focusout=move |_| shut(true)
                            style=css!("position: absolute; left: 4px; width: calc(100% - 8px); top: calc(50% - {}px / 2 + 3px); height: calc({}px - 8px); box-sizing: border-box; padding: 0; border: 2px solid var(--blue); border-radius: 9px; outline: 0; background: var(--paper); color: var(--ink); text-align: center; font: 800 22px/1 Nunito, sans-serif", row, row) />
                    }
                })
            }}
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

    #[test]
    fn the_wheel_turns_around() {
        let (hours, minutes) = (Ring { count: 24 }, Ring { count: 60 });
        assert_eq!((hours.value(hours.home(23) + 1), hours.value(hours.home(0) - 1)), (0, 23));
        assert_eq!((minutes.value(minutes.home(59) + 1), minutes.value(minutes.home(0) - 1)), (0, 59));
        // Đi đường ngắn hơn: 59 tới 0 là một hàng xuống, 0 tới 59 là một hàng lên, 7 tới 40 thì lùi 27 hàng.
        let from = |a: usize, b: u16| minutes.near(minutes.home(a), b) as isize - minutes.home(a) as isize;
        assert_eq!([from(59, 0), from(0, 59), from(7, 40), from(7, 30), from(7, 7)], [1, -1, -27, 23, 0]);
    }

    #[test]
    fn every_row_can_reach_every_number() {
        for count in [24, 25, 60] {
            let ring = Ring { count };
            assert!(ring.home(0) >= SPARE && ring.last() - ring.home(count - 1) >= SPARE);
            for i in 0..=ring.last() {
                assert_eq!(ring.value(ring.home(i)), ring.value(i));
                for v in 0..count as u16 {
                    let to = ring.near(i, v);
                    assert!(to <= ring.last() && ring.value(to) == v, "{count}: {i} tới {v}");
                }
            }
        }
    }
}
