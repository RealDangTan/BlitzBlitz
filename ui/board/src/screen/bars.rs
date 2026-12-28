//! Những thanh nổi quanh món đang chọn, khung chọn, ô đổi tên board, và lời chào của board trống.

use super::bench::{Bench, HALF, TRAY, focus_when_shown};
use super::keys::Cmd;
use super::menus::Origin;
use super::presets::PresetCard;
use super::state::{Side, Sketch, Tool};
use super::style_card::{self, StyleAbove, StyleCard, beside};
use super::tray::{Options, OptionsPhone};
use crate::dom::{element, on_resize};
use crate::prelude::*;
use crate::preset;

/// Một thanh đứng ở đâu so với món của nó.
#[derive(Clone, Debug, Default, PartialEq)]
struct Stand {
    /// Thanh nằm dưới món.
    up: bool,
    left: f64,
    top: f64,
    tip: f64,
    /// Bề ngang mặt vẽ.
    room: f64,
}

impl Stand {
    fn point(&self) -> &'static str {
        if self.up { "up" } else { "down" }
    }

    /// Bề ngang tính trước chỉ là ước lượng, nên thanh thật rộng hơn thì lùi vào cho khỏi tràn. 0 là chưa đo được.
    fn over(&self, real: f64) -> f64 {
        (self.left + real + 10.0 - self.room).min(self.left - 10.0).max(0.0)
    }

    fn at(&self, real: f64) -> String {
        let flip = if self.up { "" } else { "; transform: translateY(-100%)" };
        format!("left: {}px; top: {}px{flip}", self.left - self.over(real), self.top)
    }

    fn tip(&self, real: f64) -> String {
        format!("left: {}px", self.tip + self.over(real))
    }
}

/// Chiều cao thanh nổi khi xếp một hàng và hai hàng.
const ROW: f64 = 62.0;
const ROWS: f64 = 114.0;

/// `a` là món trên màn hình, `wide` và `high` là cỡ thanh, `w` và `h` là cỡ mặt vẽ. Món nằm sát mép trên thì thanh
/// xuống dưới.
fn stand(a: Rect, (wide, high): (f64, f64), (w, h): (f64, f64), low: f64, lift: f64) -> Stand {
    let up = a.y < high + 26.0 && a.y + a.h < h - high - 158.0;
    let left = near((a.x + a.w + 6.0 - wide).min(w - wide - 10.0).max(10.0));
    let tip = near((a.x + a.w / 2.0 - left - 12.0).min(wide - 38.0).max(14.0));
    let top = near(if up { a.y + a.h + low } else { (a.y - 26.0 - lift).max(high + 10.0) });
    Stand { up, left, top, tip, room: w }
}

#[derive(Clone, Debug, PartialEq)]
struct Outline {
    r: Rect,
    few: bool,
    many: bool,
    grips: bool,
    /// Những cạnh kéo được để đổi một chiều.
    sides: &'static str,
    /// Kéo cạnh là cắt ảnh.
    cuts: bool,
    ports: String,
    radius: f64,
    /// Góc xoay của món, và có chấm để xoay nó không.
    turn: f64,
    turns: bool,
}

/// Icon và màu của Task folder.
type Look = (String, &'static str);

/// Thanh của một món đang chọn.
#[derive(Clone, Debug, PartialEq)]
struct OneBar {
    id: Id,
    /// Món còn nằm trong phần nhìn thấy.
    seen: bool,
    /// Chỗ món chiếm trên màn hình.
    area: Rect,
    color: bool,
    inks: bool,
    /// Có bảng "Kiểu".
    styles: bool,
    /// Cắt được, vì là ảnh thật.
    crops: bool,
    hue: &'static str,
    /// Màu tự chọn đang dùng. Khi đó `hue` là `own`.
    own: String,
    ink: String,
    task: &'static str,
    place: String,
    look: Look,
    stand: Stand,
}

#[derive(Clone, Debug, PartialEq)]
struct ManyLook {
    count: f64,
    notes: f64,
    place: String,
    look: Look,
    stand: Stand,
}

#[derive(Clone, Debug, Default, PartialEq)]
struct Around {
    one: Option<OneBar>,
    many: Option<ManyLook>,
    outline: Option<Outline>,
    /// Đuôi và mũi của mũi tên đang chọn, trên màn hình.
    ends: Option<(Spot, Spot)>,
}

fn around(b: Bench) -> Around {
    // Bảng Task đang mở ngay trên thẻ, nên thẻ không cần thanh và khung chọn nữa.
    let card = !b.phone && b.side.with(|s| s.as_ref().is_some_and(Side::is_task));
    if card || b.sketch.with(|s| *s != Sketch::None) || b.tool.get() != Tool::Select {
        return Around::default();
    }
    let picked = b.picked.get();
    let (cam, size) = (b.camera.get(), b.size.get());
    let (z, view) = (cam.zoom / 100.0, (size.w, size.h));
    let dest = b.dest();
    let look_of = |d: &Data, folder: Option<&str>| {
        let (icon, hue) = d.folder_look(folder);
        (icon.to_owned(), hue.as_str())
    };
    let dest_look = || b.now.with(|now| b.app.with(|d| look_of(d, now.as_ref().and_then(|n| d.folder_for(n)).map(|f| f.id.as_str()))));
    let letters = |s: &str| width_of(s) * 8.0;
    let [id] = &picked[..] else {
        let list: Vec<_> = picked.iter().filter_map(|id| b.see(id)).collect();
        let Some(r) = bound(list.iter().filter_map(|t| b.area(t))).filter(|_| list.len() > 1) else { return Around::default() };
        let a = r.seen(&cam);
        let notes = list.iter().filter(|t| t.kind == ItemKind::Note && !t.text.trim().is_empty()).count();
        let bar = if b.tight(MANY_WIDE) { (392.0, ROWS) } else { (410.0 + if notes > 0 { 215.0 + letters(&dest) } else { 0.0 }, ROW) };
        return Around {
            one: None,
            many: Some(ManyLook { count: list.len() as f64, notes: notes as f64, place: dest, look: dest_look(), stand: stand(a, bar, view, 28.0, 0.0) }),
            outline: Some(Outline { r: grown(a, 14.0, 0.0), few: false, many: true, grips: false, sides: "", cuts: false, ports: String::new(), radius: 18.0, turn: 0.0, turns: false }),
            ends: None,
        };
    };
    let Some(t) = b.see(id) else { return Around::default() };
    let what = t.what();
    let wire = if what == What::Link { b.wire(&t) } else { None };
    let r = match &wire {
        Some(w) => w.span,
        None if what == What::Link => return Around::default(),
        _ if b.write.with(|w| w == id) => t.typing_rect(),
        _ => t.rect(),
    };
    let (a, turn) = (r.seen(&cam), t.turn());
    // Khung chọn xoay theo món, còn thanh thì đứng thẳng, cách chỗ món thật sự chiếm.
    let area = spun(&r, turn).seen(&cam);
    let is = |list: &[What]| list.contains(&what);
    let color = is(&[What::Note, What::Box, What::Frame, What::Dot]);
    let inks = is(&[What::Path, What::Link, What::Text]);
    let task = match &t.task {
        Some(_) => "open",
        None if what == What::Note => "make",
        None => "none",
    };
    let place = t.task.as_ref().map_or(dest, |t| t.place.clone());
    let look = match &t.task {
        Some(t) => b.app.with(|d| look_of(d, d.tasks.get(&t.id).and_then(|t| d.folder_of(t)))),
        None => dest_look(),
    };
    let wide = 60.0
        + if !color { 0.0 } else if b.picking.get() { 260.0 } else { 60.0 }
        + if inks { 252.0 } else { 0.0 }
        + if what.has_style() { 48.0 } else { 0.0 }
        + if t.is_photo() { 130.0 } else { 0.0 }
        + match task {
            "make" => 238.0 + letters(&place),
            "open" => 142.0,
            _ => 0.0,
        };
    let boxed = is(&[What::Note, What::Box, What::Card, What::Pic]);
    let frame = what == What::Frame;
    let still = b.write.with(String::is_empty);
    let cropping = b.in_crop().is_some();
    let cuts = t.is_photo() && (cropping || b.ctrl.get());
    let ports = if boxed && still && !cropping {
        let all = b.all();
        free_sides(id, &all.iter().map(|t| &**t).collect::<Vec<_>>())
    } else {
        String::new()
    };
    let few = b.touch && !cropping && (a.w < 110.0 || a.h < 100.0);
    let outline = (what != What::Link).then(|| Outline {
        r: grown(a, 7.0, if frame { near(22.0 * z) } else { 0.0 }),
        few,
        sides: match what {
            _ if !still => "",
            What::Text if few => "e",
            What::Text => "ew",
            What::Note | What::Box | What::Frame if !few => "nesw",
            _ if cuts => "nesw",
            _ => "",
        },
        cuts,
        many: false,
        grips: is(&[What::Note, What::Box, What::Frame, What::Pic, What::Text, What::Stamp]) && still,
        turn,
        turns: t.turns() && still && !cropping,
        ports,
        radius: match what {
            What::Dot => 30.0,
            What::Note => 8.0,
            _ => 16.0,
        },
    });
    let (hue, own) = washed(&t);
    let high = if b.tight(ONE_WIDE) && task != "none" { ROWS } else { ROW };
    // Thanh chừa chỗ cho chấm xoay ở trên, và cho chấm nối ở dưới. Món đã xoay thì chấm xoay có thể ở phía nào cũng được.
    let lift = if frame { 20.0 * z } else if t.turns() { 22.0 } else { 0.0 };
    let stand = stand(area, (wide, high), view, if boxed || turn != 0.0 { 56.0 } else { 28.0 }, lift);
    let one = OneBar { id: id.clone(), seen: area.y + area.h > 0.0 && area.y < size.h - 104.0, area, color, inks, styles: what.has_style(), crops: t.is_photo(), hue, own, ink: t.ink_or(WIRE_INK), task, place, look, stand };
    let seen = |p: Spot| Spot { x: cam.pan.x + p.x * z, y: cam.pan.y + p.y * z };
    Around { one: Some(one), many: None, outline, ends: wire.map(|w| (seen(w.tail), seen(w.tip))) }
}

/// Nới ra mọi phía, thêm `tab` ở trên cho nhãn của khung mood.
fn grown(r: Rect, by: f64, tab: f64) -> Rect {
    Rect { x: r.x - by, y: r.y - by - tab, w: r.w + 2.0 * by, h: r.h + 2.0 * by + tab }
}

fn at(r: Rect, more: &str) -> String {
    format!("position: absolute; left: {}px; top: {}px; width: {}px; height: {}px; {more}", r.x, r.y, r.w, r.h)
}

/// Mặt vẽ hẹp hơn chừng này thì thanh của nhiều món, của một món, xếp thành hai hàng như trên điện thoại.
const MANY_WIDE: f64 = 780.0;
const ONE_WIDE: f64 = 560.0;

const RISE: &str = "animation: bz-rise .16s ease";

/// Đọc một phần của thanh đang hiện. Thanh sắp biến mất thì giữ giá trị trống trong khoảnh khắc đó.
fn part<B: Clone + PartialEq + Send + Sync + 'static, T: Default + Send + Sync + 'static>(bar: Memo<Option<B>>, f: impl Fn(&B) -> T + Send + Sync + 'static) -> Signal<T> {
    calc(move || bar.with(|b| b.as_ref().map(&f).unwrap_or_default()))
}

/// Mọi thứ nổi trên mặt vẽ, dùng chung cho hai cỡ màn.
#[component]
pub fn Bars() -> impl IntoView {
    let b = Bench::here();
    let all = Memo::new(move |_| around(b));
    let (one, many) = (Memo::new(move |_| all.with(|a| a.one.clone())), Memo::new(move |_| all.with(|a| a.many.clone())));
    let outline = Memo::new(move |_| all.with(|a| a.outline.clone()));
    let ends = Memo::new(move |_| all.with(|a| a.ends));
    let tied = calc(move || ends.with(Option::is_some));
    let sweep = move || match b.sketch.get() {
        Sketch::Sweep(r) => Some(view! { <div style=at(r.seen(&b.camera.get()), "z-index: 4; box-sizing: border-box; border: 2px solid var(--blue); border-radius: 6px; background: rgba(37, 96, 240, .1); pointer-events: none")></div> }),
        _ => None,
    };
    let naming = calc(move || b.naming.with(Option::is_some));
    let tall = Memo::new(move |_| b.phone || b.tight(720.0));
    let empty = calc(move || b.sketch.with(|s| *s == Sketch::None) && b.wet.with(Vec::is_empty) && b.now.with(Option::is_some) && b.all().is_empty() && !(b.phone && naming.get() && free_height(b) < 164.0));
    let framed = calc(move || outline.with(Option::is_some));
    let rect = part(outline, |o| at(o.r, &format!("z-index: 2; pointer-events: none; transform: rotate({}deg)", o.turn)));
    let (has_one, has_many) = (calc(move || !b.phone && one.with(|o| o.as_ref().is_some_and(|o| o.seen))), calc(move || !b.phone && many.with(Option::is_some)));
    let options = calc(move || !b.phone && has_options(b));
    let (one_ref, many_ref, one_wide, many_wide) = (NodeRef::new(), NodeRef::new(), RwSignal::new(0.0), RwSignal::new(0.0));
    on_resize(one_ref, move |w, _| one_wide.set(w));
    on_resize(many_ref, move |w, _| many_wide.set(w));
    provide_context(Kit { one, many, one_wide, many_wide });
    let styled = calc(move || has_one.get() && b.styling.get() && style_card::can_style(b));
    let area = part(one, |o| o.area);
    let (card, card_tall) = (NodeRef::new(), RwSignal::new(0.0));
    on_resize(card, move |_, h| card_tall.set(h));
    let card_place = move || {
        let s = b.size.get();
        let p = beside(area.get(), card_tall.get(), (s.w, s.h));
        format!("position: absolute; left: {}px; top: {}px; z-index: 5; width: {}px; max-height: {}px; animation: bz-rise .16s ease", p.x, p.y, style_card::WIDE, (s.h - 128.0).max(150.0))
    };
    view! {
        <Show when=yes!(naming)>
            <div data-ui="" style=move || format!("position: absolute; {}; top: 12px; z-index: 6; display: flex; flex-direction: column; gap: 8px; animation: bz-drop .18s ease", if tall.get() { "left: 10px; right: 10px" } else { "left: 16px; max-width: calc(100% - 32px)" })>
                {b.phone.then(|| back_closes(move |()| b.end_naming()))}
                <NameField />
                {move || view! { <PlaceBar tall=tall.get() /> }}
            </div>
        </Show>
        <Show when=yes!(empty)>
            <Hello />
        </Show>
        {sweep}
        <Show when=yes!(framed)>
            <div data-ui="" style=move || rect.get()>
                <SelectFrame w="100%" h="100%" phone=b.touch few=part(outline, |o| o.few) many=part(outline, |o| o.many) grips=part(outline, |o| o.grips) sides=part(outline, |o| o.sides) cuts=part(outline, |o| o.cuts) ports=part(outline, |o| o.ports.clone()) radius=part(outline, |o| o.radius) turns=part(outline, |o| o.turns) on_grip=move |e| b.grip(e) {..} style="width: 100%; height: 100%" />
            </div>
        </Show>
        <Show when=yes!(tied)>
            <div data-ui="" on:pointerdown=move |e| b.grip(e) style="position: absolute; left: 0; top: 0; z-index: 2">
                <WireGrip key="a" at=calc(move || ends.get().unwrap_or_default().0) />
                <WireGrip key="b" at=calc(move || ends.get().unwrap_or_default().1) />
            </div>
        </Show>
        <Show when=yes!(has_many)>
            <div data-ui="" style=move || format!("position: absolute; {}; z-index: 4", many.with(|m| m.as_ref().map(|m| m.stand.at(many_wide.get())).unwrap_or_default()))>
                <div node_ref=many_ref style=RISE>
                    <Many />
                </div>
            </div>
        </Show>
        <Show when=yes!(has_one)>
            <div data-ui="" style=move || format!("position: absolute; {}; z-index: 4", one.with(|o| o.as_ref().map(|o| o.stand.at(one_wide.get())).unwrap_or_default()))>
                <div node_ref=one_ref style=RISE>
                    <One />
                </div>
            </div>
        </Show>
        <Show when=yes!(styled)>
            <div node_ref=card data-ui="" style=card_place>
                <StyleCard />
            </div>
        </Show>
        <Show when=yes!(options)>
            <Options />
        </Show>
    }
}

/// Chấm ở một đầu của mũi tên đang chọn: kéo để nối sang chỗ khác. `key` là `a` cho đuôi, `b` cho mũi.
#[component]
fn WireGrip(key: &'static str, at: Signal<Spot>) -> impl IntoView {
    let size = if Bench::here().touch { 44.0 } else { 28.0 };
    let place = move || {
        let p = at.get();
        format!("position: absolute; left: {}px; top: {}px; width: {size}px; height: {size}px; display: flex; align-items: center; justify-content: center; cursor: grab; touch-action: none", p.x - size / 2.0, p.y - size / 2.0)
    };
    view! {
        <span data-grip=key title=t!("Kéo để nối sang chỗ khác") style=place>
            <span style="width: 16px; height: 16px; box-sizing: border-box; background: var(--paper); border: 3px solid var(--blue); border-radius: 50%" />
        </span>
    }
}

#[derive(Clone, Copy)]
struct Kit {
    one: Memo<Option<OneBar>>,
    many: Memo<Option<ManyLook>>,
    /// Bề ngang thật của hai thanh trên máy tính.
    one_wide: RwSignal<f64>,
    many_wide: RwSignal<f64>,
}

pub fn has_options(b: Bench) -> bool {
    b.tool.get().has_options() && b.write.with(String::is_empty) && b.naming.with(Option::is_none) && b.side.with(Option::is_none)
}

#[component]
fn Many() -> impl IntoView {
    let b = Bench::here();
    let Kit { many, many_wide, .. } = expect_context();
    let phone = calc(move || b.phone || b.tight(MANY_WIDE));
    // Điện thoại đang chọn thêm mà mới có một món thì vẫn hiện thanh này.
    let count = calc(move || many.with(|m| m.as_ref().map_or(1.0, |m| m.count)));
    let point = part(many, |m| m.stand.point());
    view! {
        <ManyBar count=count notes=part(many, |m| m.notes) place=part(many, |m| m.place.clone()) place_icon=part(many, |m| m.look.0.clone()) place_hue=part(many, |m| m.look.1) point=point tip=part(many, move |m| m.stand.tip(many_wide.get())) phone=phone wide=calc(move || b.size.get().w - 20.0)
            on_make=move |_| b.make(&b.picked.get_untracked()) on_gather=move |_| b.gather() on_tidy=move |_| b.tidy() on_copy=move |_| b.double() on_remove=move |_| b.remove(b.picked.get_untracked()) />
    }
}

#[component]
fn One() -> impl IntoView {
    let b = Bench::here();
    let Kit { one, one_wide, .. } = expect_context();
    let phone = calc(move || b.phone || b.tight(ONE_WIDE));
    let id = move || one.with_untracked(|o| o.as_ref().map(|o| o.id.clone()).unwrap_or_default());
    let hue = move |word: &'static str| {
        b.alter(&[id()], |i| {
            let hue = Hue::parse(word).or(i.hue);
            wash(i, hue);
        });
        b.picking.set(false);
    };
    let own = move |code: String| b.repaint(|i| wash_own(i, &code));
    let ink = move |ink: String| b.repaint(|i| (i.ink, i.hue) = (ink.clone(), None));
    let more = move |e: ev::MouseEvent| {
        if let Some(button) = element(e.target()).and_then(|t| t.closest("button").ok().flatten()) {
            b.item_menu(&id(), Origin::Under(button));
        }
    };
    view! {
        <NoteBar hue=part(one, |o| o.hue) own=part(one, |o| o.own.clone()) on_own=own color=part(one, |o| o.color) inks=part(one, |o| o.inks) ink=part(one, |o| o.ink.clone()) picking=b.picking task=part(one, |o| o.task) place=part(one, |o| o.place.clone())
            place_icon=part(one, |o| o.look.0.clone()) place_hue=part(one, |o| o.look.1)
            point=part(one, |o| o.stand.point()) tip=part(one, move |o| o.stand.tip(one_wide.get())) phone=phone wide=calc(move || b.size.get().w - 20.0)
            crops=part(one, |o| o.crops) cropping=calc(move || b.in_crop().is_some()) on_crop=move |_| { if b.is_cropping() { b.end_crop() } else { b.start_crop(&id()) } }
            styles=part(one, |o| o.styles) styling=b.styling on_style=move |_| b.styling.update(|s| *s = !*s)
            on_ink=ink on_color=move |_| b.picking.set(true) on_hue=hue on_make=move |_| b.make(&[id()]) on_open=move |_| b.open_task(&id()) on_remove=move |_| b.remove(vec![id()]) on_more=more />
    }
}

/// Điện thoại: các thanh xếp chồng ngay trên khay.
#[component]
pub fn PhoneBars() -> impl IntoView {
    let b = Bench::here();
    let Kit { one, many, .. } = expect_context();
    let busy = calc(move || !b.write.with(String::is_empty) || b.naming.with(Option::is_some) || b.side.with(Option::is_some));
    let more = calc(move || b.adding.get() && one.with(|o| o.as_ref().is_some_and(|o| o.seen)));
    let has_many = calc(move || !busy.get() && (many.with(Option::is_some) || more.get()));
    let has_one = calc(move || !busy.get() && !more.get() && one.with(|o| o.as_ref().is_some_and(|o| o.seen)));
    let options = calc(move || has_options(b));
    // Bảng "Kiểu" cao gần hết mặt vẽ, nên các nút phóng to nhường chỗ.
    let view_tools = calc(move || !busy.get() && !b.styling.get());
    let styles = calc(move || has_one.get() || options.get());
    let shell = "pointer-events: auto; animation: bz-rise .16s ease";
    view! {
        <div style="position: absolute; left: 10px; right: 10px; bottom: 94px; z-index: 5; display: flex; flex-direction: column; align-items: center; gap: 10px; pointer-events: none">
            <Show when=yes!(view_tools)>
                <div data-ui="" style="align-self: flex-end; display: flex; gap: 8px; pointer-events: auto; animation: bz-fade .16s ease">
                    <ViewTools />
                </div>
            </Show>
            <Show when=yes!(styles)>
                <StyleAbove />
            </Show>
            <Show when=yes!(has_many)>
                <div data-ui="" style=shell>
                    <Many />
                </div>
            </Show>
            <Show when=yes!(has_one)>
                <div data-ui="" style=shell>
                    <One />
                </div>
            </Show>
            <Show when=yes!(options)>
                <div data-ui="" style=shell>
                    <OptionsPhone />
                </div>
            </Show>
        </div>
    }
}

/// Nút kéo mặt vẽ, nút xem toàn bộ nội dung và cụm phóng to. Thanh hẹp thì bỏ nút kéo trước: giữ phím cách vẫn kéo được.
/// Hẹp nữa thì xem toàn bộ nội dung nằm trong menu của nút phóng to. Máy dùng ngón tay có thêm nút "Chỉ vẽ bằng bút".
#[component]
pub fn ViewTools() -> impl IntoView {
    let b = Bench::here();
    let zoom = calc(move || b.camera.get().zoom.round());
    let pen_only = calc(move || b.app.local.with(|l| l.pen_only == Some(true)));
    view! {
        <Show when=move || b.touch>
            <IconButton icon="pen-tool" label=t!("Chỉ vẽ bằng bút") kind="box" on=pen_only size=44.0 glyph=20.0 on_press=move |_| b.set_pen_only(!pen_only.get_untracked()) />
        </Show>
        <Show when=move || !b.cramped(595.0)>
            <IconButton icon="hand" label=t!("Kéo mặt vẽ") kind="box" on=b.hand size=44.0 glyph=20.0 on_press=move |_| b.hand.update(|h| *h = !*h) {..} data-keys=Cmd::Hand.keys() />
        </Show>
        <Show when=move || !b.cramped(540.0)>
            <IconButton icon="maximize-2" label=t!("Xem toàn bộ nội dung") kind="box" size=44.0 glyph=20.0 on_press=move |_| b.fit_all() {..} data-keys=Cmd::Whole.keys() />
        </Show>
        <ZoomControl zoom=zoom on_in=move |_| b.zoom_step(true) on_out=move |_| b.zoom_step(false) on_zoom=move |e| b.zoom_menu(&e) keys=[Cmd::Out, Cmd::Real, Cmd::In].map(Cmd::keys) />
    }
}

/// Ô gõ tên board, mở ra ngay dưới tên ở thanh trên.
#[component]
fn NameField() -> impl IntoView {
    let b = Bench::here();
    let input = NodeRef::<html::Input>::new();
    focus_when_shown(input);
    let key = move |e: ev::KeyboardEvent| {
        if e.key() == "Enter" && !e.is_composing() {
            b.end_naming();
        }
    };
    view! { <input aria-label=t!("Tên board") placeholder=t!("Tên board") node_ref=input prop:value=move || b.naming.get().unwrap_or_default() on:input=move |e| b.named(event_target_value(&e)) on:keydown=key style="width: 100%; height: 58px; box-sizing: border-box; padding: 0 14px 2px; border: 3px solid var(--blue); border-radius: 18px; outline: 0; background: var(--paper); color: var(--ink); font-size: 28px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.15" /> }
}

/// Board này nằm ở thư mục nào, gắn với Project nào, và Task tạo ở đây sẽ vào đâu. `tall` là xếp nhiều hàng, khi mặt
/// vẽ không đủ rộng cho một hàng.
#[component]
fn PlaceBar(tall: bool) -> impl IntoView {
    let b = Bench::here();
    let folder = Memo::new(move |_| {
        b.now.with(|now| b.app.with(|d| now.as_ref().and_then(|n| d.board_folders.get(&n.folder)).map(|f| (f.name.clone(), f.icon().to_owned(), super::boards::hue_of(f))))).unwrap_or_default()
    });
    let project = Memo::new(move |_| b.now.with(|now| b.app.with(|d| now.as_ref().and_then(|n| n.project.as_ref()).and_then(|p| d.projects.get(p)).map(|p| p.name.clone()))));
    let dest = calc(move || b.dest());
    let folder_chip = move || view! { <Chip label=calc(move || folder.get().0) icon=calc(move || folder.get().1) hue=calc(move || folder.get().2) on=true on_press=move |e| b.folder_pick(&e) /> };
    let project_chip = move || view! { <Chip label=calc(move || project.get().unwrap_or_else(|| t!("Chưa gắn").into())) icon="link" hue="grape" on=calc(move || project.with(Option::is_some)) on_press=move |e| b.project_pick(&e) /> };
    let strong = "font-weight: 800; color: var(--ink)";
    if tall {
        let pair = "display: flex; align-items: center; gap: 8px; color: var(--ink-3)";
        return view! {
            <FloatBar label=t!("Board này nằm ở đâu") phone=true wide=calc(move || b.size.get().w - 20.0)>
                <div style="padding: 4px 5px; display: flex; flex-wrap: wrap; align-items: center; gap: 8px 14px; font-size: 14px">
                    <span style=pair>{t!("Thư mục")}{folder_chip()}</span>
                    <span style=pair>"Project"{project_chip()}</span>
                    <span style="padding: 2px 0 4px; color: var(--ink-2); white-space: nowrap">{t!("Task sẽ vào ")}<b style=strong><span>{txt!(dest)}</span></b></span>
                </div>
            </FloatBar>
        }
        .into_any();
    }
    view! {
        <FloatBar label=t!("Board này nằm ở đâu")>
            <span style="padding: 0 4px 0 8px; font-size: 14px; color: var(--ink-3)">{t!("Thư mục")}</span>
            {folder_chip()}
            <span style="padding: 0 4px 0 12px; font-size: 14px; color: var(--ink-3)">"Project"</span>
            {project_chip()}
            <span style="padding: 0 10px 0 12px; font-size: 14px; color: var(--ink-2); white-space: nowrap">{t!("Task sẽ vào ")}<b style=strong><span>{txt!(dest)}</span></b></span>
        </FloatBar>
    }
    .into_any()
}

/// Mép trên của lời chào trên điện thoại: sát mép mặt vẽ, hoặc dưới ô gõ tên.
fn hello_top(b: Bench) -> f64 {
    if b.naming.with(Option::is_none) {
        return 16.0;
    }
    if b.size.get().w < 390.0 || b.now.with(|n| n.as_ref().is_some_and(|n| n.project.is_some())) { 228.0 } else { 196.0 }
}

fn free_height(b: Bench) -> f64 {
    b.size.get().h - TRAY - 8.0 - hello_top(b)
}

/// Lời chào đứng ở đâu, và ngoài các thẻ mẫu còn vừa những gì.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Greet {
    top: f64,
    low: f64,
    /// Nút mở thư viện mẫu.
    more: bool,
    /// Zét và câu hỏi.
    talks: bool,
}

/// `head` là mép trên cao nhất mà lời chào được chạm tới, `h` là bề cao mặt vẽ.
fn greet(phone: bool, naming: bool, head: f64, h: f64) -> Greet {
    // Bề cao của hàng thẻ, của nút và của câu hỏi, hai thứ sau kèm khoảng cách.
    let (tile, more, talk) = if phone { (150.0, 60.0, 100.0) } else { (228.0, 66.0, 114.0) };
    let low = match (phone, naming) {
        (true, true) => TRAY + 8.0,
        (true, false) => TRAY + 60.0,
        _ => 112.0,
    };
    // Cửa sổ thấp thì bớt khoảng trống ở trên trước, rồi mới tới câu hỏi và nút.
    let top = if phone { head } else { (h - low - tile - more - talk).min(168.0).max(head) };
    let free = h - top - low;
    Greet { top, low, more: free >= tile + more, talks: free >= tile + more + talk }
}

/// Board trống: Zét hỏi bắt đầu từ đâu, và mời vài mẫu hay dùng.
#[component]
fn Hello() -> impl IntoView {
    let b = Bench::here();
    let phone = b.phone;
    let place = Memo::new(move |_| {
        let naming = b.naming.with(Option::is_some);
        let head = if phone { hello_top(b) } else if naming { 164.0 } else { 40.0 };
        greet(phone, naming, head, b.size.get().h)
    });
    let look = move || {
        let (Greet { top, low, .. }, side, gap) = (place.get(), if phone { 10 } else { 0 }, if phone { 16 } else { 22 });
        format!("position: absolute; left: {side}px; right: {side}px; top: {top}px; bottom: {low}px; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: {gap}px; pointer-events: none")
    };
    let (talks, more) = (calc(move || place.get().talks), calc(move || place.get().more));
    // Mặt vẽ hẹp thì bớt một mẫu, rồi các thẻ chia đều bề ngang thay vì tràn ra hai bên.
    let small = calc(move || phone || b.tight(720.0));
    let count = Memo::new(move |_| if phone || b.tight(940.0) { 3 } else { 4 });
    let list = calc(move || preset::often().into_iter().take(count.get()).collect::<Vec<_>>());
    let (big, zet) = if phone { (22, 84.0) } else { (26, 92.0) };
    // Đang cầm công cụ thì cú chạm đi xuyên qua thẻ và nút, để vẽ hay dán được ngay trên chỗ đó.
    let touch = move || if b.tool.get() == Tool::Select { "auto" } else { "none" };
    let row = move || {
        let (most, gap, pad) = match (phone, small.get()) {
            (true, _) => ("1fr", 8, 0),
            (_, true) => ("208px", 12, 20),
            _ => ("208px", 18, 20),
        };
        format!("width: 100%; box-sizing: border-box; padding: 0 {pad}px; display: grid; grid-template-columns: repeat({}, minmax(0, {most})); justify-content: center; gap: {gap}px; pointer-events: {}", count.get(), touch())
    };
    let all = preset::all().len();
    view! {
        <div style=look>
            <Show when=yes!(talks)>
                <div style="display: flex; align-items: center; gap: 16px">
                    <Zet size=zet mood="wave" />
                    <div style="padding: 4px 12px; margin-left: -12px; border-radius: 14px; background: var(--page)">
                        <div style=format!("font-size: {big}px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.2")>{t!("Mình bắt đầu từ đâu?")}</div>
                        <div style="margin-top: 2px; font-size: 16px; color: var(--ink-2)">{t!("Chọn một mẫu, hoặc lấy đồ ở khay bên dưới")}</div>
                    </div>
                </div>
            </Show>
            <div data-ui="" style=row>
                <Each list=list key=|_, p| p.id let:p>
                    <PresetCard preset=p.get_untracked() small=small bare=phone />
                </Each>
            </div>
            <Show when=yes!(more)>
                <div data-ui="" style=move || format!("pointer-events: {}", touch())>
                    <Button label=t!("Xem cả {all} mẫu", all) kind="soft" icon="layout-dashboard" on_press=move |_| b.open_presets() />
                </div>
            </Show>
        </div>
    }
}

/// Bề cao của bảng kéo lên từ đáy điện thoại.
pub fn sheet_height() -> String {
    format!("min({}%, calc(100% - var(--kb, 0px) - 44px))", HALF * 100.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_greeting_drops_what_does_not_fit() {
        let desk = |h: f64| greet(false, false, 40.0, h);
        assert_eq!(desk(838.0), Greet { top: 168.0, low: 112.0, more: true, talks: true });
        // Thấp dần thì mất khoảng trống ở trên, rồi câu hỏi, rồi nút.
        assert_eq!(desk(640.0), Greet { top: 120.0, low: 112.0, more: true, talks: true });
        assert_eq!((desk(550.0).talks, desk(550.0).more), (false, true));
        assert!(!desk(440.0).more);
        let phone = |naming, head, h| greet(true, naming, head, h);
        assert!(phone(false, 16.0, 718.0).talks);
        assert_eq!((phone(true, 196.0, 500.0).talks, phone(true, 196.0, 440.0).more), (false, false));
    }

    #[test]
    fn a_bar_stays_on_screen_and_points_at_its_item() {
        let on = |x: f64, y: f64| stand(Rect { x, y, w: 146.0, h: 140.0 }, (372.0, ROW), (1092.0, 838.0), 56.0, 0.0);
        let middle = on(600.0, 400.0);
        assert_eq!((middle.point(), middle.at(0.0).as_str()), ("down", "left: 380px; top: 374px; transform: translateY(-100%)"));
        assert_eq!(on(0.0, 400.0).tip(0.0), "left: 51px");
        // Món sát mép trên: thanh xuống dưới nó.
        assert_eq!((on(600.0, 40.0).point(), on(600.0, 40.0).at(0.0).as_str()), ("up", "left: 380px; top: 236px"));
        // Thanh hai hàng cần nhiều chỗ hơn ở trên. Không còn chỗ nào thì nó nằm ngay dưới mép trên, không bị cắt.
        let two = |h: f64| stand(Rect { x: 10.0, y: 100.0, w: 480.0, h }, (392.0, ROWS), (652.0, 558.0), 28.0, 0.0);
        assert_eq!((two(120.0).point(), two(120.0).at(0.0).as_str()), ("up", "left: 104px; top: 248px"));
        assert_eq!((two(300.0).point(), two(300.0).at(0.0).as_str()), ("down", "left: 104px; top: 124px; transform: translateY(-100%)"));
        // Tên thư mục dài làm thanh rộng hơn đã tính: lùi vào, và mũi nhọn vẫn chỉ đúng món.
        let wide = on(900.0, 400.0);
        assert_eq!((wide.at(500.0).as_str(), wide.tip(500.0).as_str()), ("left: 582px; top: 374px; transform: translateY(-100%)", "left: 379px"));
    }
}
