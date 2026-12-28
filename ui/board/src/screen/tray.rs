//! Khay công cụ ở đáy, và thanh tùy chọn của công cụ đang cầm.

use super::bench::Bench;
use super::keys::Cmd;
use super::stamps::{StampWheel, wheel_wide};
use super::state::{Options as Chosen, Side, Tool as Which};
use super::style_card::{StyleAbove, WAYS};
use crate::prelude::*;

/// Số món trên khay.
const COUNT: usize = Which::ALL.len();
/// Đệm mỗi bên khay trên máy tính.
const PAD: f64 = 18.0;
/// Mặt vẽ máy tính hẹp hơn chừng này thì các món không chia đều được nữa.
const NARROW: f64 = 460.0;

/// Một nút trong thanh tùy chọn.
#[derive(Clone, Copy, PartialEq)]
enum Choice {
    Pen(&'static str),
    Thick(f64),
    Shape(&'static str),
    /// Mở thư viện hình.
    More,
    Size(f64),
    Line(&'static str),
    /// Mở bảng "Kiểu".
    Style,
}

type Row = (&'static str, &'static str, Choice);

impl Choice {
    fn on(self, b: Bench) -> bool {
        b.options.with(|o| match self {
            Choice::Pen(v) => o.pen == v,
            Choice::Thick(v) => o.thick == v,
            Choice::Shape(v) => o.shape.look == v,
            // Đang cầm một hình lấy từ thư viện, không có nút riêng trên thanh.
            Choice::More => !SHAPES.iter().any(|(look, ..)| *look == o.shape.look),
            Choice::Size(v) => o.text.size == v,
            Choice::Line(v) => o.arrow.look == v,
            Choice::Style => b.styling.get(),
        })
    }

    /// Phím tắt của nút, trống khi không có.
    fn keys(self) -> &'static str {
        match self {
            Choice::Shape(look) => Cmd::Shape(look).keys(),
            _ => "",
        }
    }

    fn choose(self, b: Bench) {
        match self {
            Choice::More => b.open_side(Side::Shapes),
            Choice::Style => b.styling.update(|s| *s = !*s),
            _ => b.options.update(|o| match self {
                Choice::Pen(v) => o.pen = v,
                Choice::Thick(v) => o.thick = v,
                Choice::Shape(v) => o.shape.look = v.into(),
                Choice::Size(v) => o.text.size = v,
                Choice::Line(v) => o.arrow.look = v.into(),
                Choice::More | Choice::Style => {}
            }),
        }
    }
}

const PENS: &[Row] = &[("pen", vi!("Bút"), Choice::Pen("pen")), ("marker", vi!("Bút dạ"), Choice::Pen("marker")), ("eraser", vi!("Tẩy"), Choice::Pen("eraser"))];
const THICKS: &[Row] = &[("thin", vi!("Nét mảnh"), Choice::Thick(2.5)), ("mid", vi!("Nét vừa"), Choice::Thick(3.5)), ("thick", vi!("Nét đậm"), Choice::Thick(6.0))];
const SHAPES: &[Row] = &[
    ("round", vi!("Ô bo góc"), Choice::Shape("round")),
    ("rect", vi!("Chữ nhật"), Choice::Shape("rect")),
    ("oval", vi!("Tròn"), Choice::Shape("oval")),
    ("diamond", vi!("Hình thoi, để hỏi"), Choice::Shape("diamond")),
    ("frame", vi!("Khung gom đồ"), Choice::Shape("frame")),
];
const MORE: &[Row] = &[("more", vi!("Thư viện hình"), Choice::More)];
const SIZES: &[Row] = &[("small", vi!("Chữ nhỏ"), Choice::Size(18.0)), ("medium", vi!("Chữ vừa"), Choice::Size(26.0)), ("large", vi!("Chữ to"), Choice::Size(42.0))];
const ROUTES: &[Row] = &[(WAYS[0].0, WAYS[0].1, Choice::Line(WAYS[0].0)), (WAYS[1].0, WAYS[1].1, Choice::Line(WAYS[1].0)), (WAYS[2].0, WAYS[2].1, Choice::Line(WAYS[2].0))];
const STYLE: &[Row] = &[("style", vi!("Kiểu"), Choice::Style)];

/// Thanh tùy chọn gồm những gì. Đổi khi đổi công cụ, hoặc khi cầm tẩy và khung thì bớt đi vài thứ.
#[derive(Clone, Copy, PartialEq)]
struct Kit {
    tool: Which,
    label: &'static str,
    kinds: &'static [Row],
    /// Nút mở thư viện, đứng liền sau `kinds`.
    more: &'static [Row],
    sizes: &'static [Row],
    inks: bool,
    hues: bool,
    white: bool,
    wide: f64,
    wide_phone: f64,
}

fn kit(b: Bench) -> Kit {
    let tool = b.tool.get();
    let (rubber, frame) = b.options.with(|o| (o.pen == "eraser", o.shape.look == "frame"));
    let none = Kit { tool, label: "", kinds: &[], more: &[], sizes: &[], inks: false, hues: false, white: false, wide: 230.0, wide_phone: 284.0 };
    match tool {
        Which::Pen if rubber => Kit { label: t!("Tùy chọn bút"), kinds: PENS, wide: 158.0, wide_phone: 158.0, ..none },
        Which::Pen => Kit { label: t!("Tùy chọn bút"), kinds: PENS, sizes: THICKS, inks: true, wide: 574.0, wide_phone: 300.0, ..none },
        Which::Note => Kit { label: t!("Màu ghi chú"), hues: true, wide: 265.0, ..none },
        Which::Shape => Kit { label: t!("Tùy chọn hình"), kinds: SHAPES, more: MORE, sizes: if frame { &[] } else { STYLE }, hues: true, white: !frame, wide: if frame { 553.0 } else { 667.0 }, wide_phone: 340.0, ..none },
        Which::Text => Kit { label: t!("Tùy chọn chữ"), kinds: SIZES, sizes: STYLE, inks: true, wide: 474.0, ..none },
        Which::Arrow => Kit { label: t!("Tùy chọn mũi tên"), kinds: ROUTES, sizes: STYLE, inks: true, wide: 478.0, ..none },
        Which::Stamp => {
            let wide = wheel_wide(b.wheel.get());
            Kit { wide, wide_phone: wide, ..none }
        }
        Which::Select | Which::Image | Which::Task => none,
    }
}

/// Bề ngang của khay khi mặt vẽ rộng `room`.
pub fn tray_wide(room: f64, phone: bool) -> f64 {
    if phone { room } else { (room - 20.0).min(700.0) }
}

/// Bề ngang của một món trên khay. Khay máy tính mà hẹp thì ba món tên dài giữ đủ chỗ cho chữ, các món kia chia nhau
/// phần còn lại.
fn tool_wide(room: f64, phone: bool, art: &str) -> f64 {
    if phone {
        return tool_column(room, COUNT);
    }
    let space = tray_wide(room, false) - 2.0 * PAD;
    if room >= NARROW {
        return (space / COUNT as f64).floor().min(78.0);
    }
    if matches!(art, "note" | "arrow" | "stamp") { 50.0 } else { ((space - 150.0) / (COUNT - 3) as f64).floor() }
}

/// Mặt vẽ trên máy tính không đủ rộng cho thanh tùy chọn một hàng.
fn slim(b: Bench, k: Kit) -> bool {
    b.tight(k.wide + 20.0)
}

/// Thanh tùy chọn rộng `wide` của món thứ `n`: mép trái của thanh so với giữa mặt vẽ, và chỗ mũi nhọn chỉ xuống món đó.
/// `slide` là khay điện thoại đã cuộn bao xa. Thanh của điện thoại đứng giữa, chỉ dời khi mũi nhọn không với tới món ở sát
/// mép; món cuộn khuất rồi thì mũi nhọn dừng ở mép thanh phía đó.
fn stand(n: usize, room: f64, wide: f64, phone: bool, slide: f64) -> (f64, f64) {
    if phone {
        let mid = 8.0 + tool_column(room, COUNT) * (n as f64 + 0.5) - slide;
        let home = (room - wide) / 2.0;
        let left = home.min(mid - 26.0).max(mid + 26.0 - wide).min(room - wide - 8.0).max(8.0);
        return (near(left - home), near((mid - left - 12.0).min(wide - 38.0).max(14.0)));
    }
    let tray = tray_wide(room, false);
    let each = Which::ALL.map(|(_, art, _)| tool_wide(room, false, art));
    let gap = (tray - 2.0 * PAD - each.iter().sum::<f64>()) / (COUNT - 1) as f64;
    let mid = (room - tray) / 2.0 + PAD + each[..n].iter().map(|x| x + gap).sum::<f64>() + each[n] / 2.0;
    let left = (mid - wide / 2.0).min(room - wide - 10.0).max(10.0);
    (near(left - room / 2.0), near(mid - left - 12.0))
}

fn stand_of(b: Bench, k: Kit) -> (f64, f64) {
    let n = Which::ALL.iter().position(|(t, ..)| *t == k.tool).unwrap_or(0);
    stand(n, b.size.get().w, if b.phone || slim(b, k) { phone_wide(b, k) } else { k.wide }, b.phone, b.slide.get())
}

/// Bề ngang của thanh nhiều hàng. Máy quá hẹp thì nút xuống dòng, chứ thanh không tràn ra ngoài.
fn phone_wide(b: Bench, k: Kit) -> f64 {
    k.wide_phone.min(b.size.get().w - 16.0)
}

fn buttons(b: Bench, rows: &'static [Row]) -> impl IntoView {
    rows.iter()
        .map(|&(art, label, choice)| view! { <OptButton art=art label=t!(label) on=calc(move || choice.on(b)) on_press=move |_| choice.choose(b) {..} data-keys=choice.keys() /> })
        .collect_view()
}

/// Màu mực và màu giấy đang chọn của công cụ này.
fn ink(b: Bench, tool: Which) -> (Signal<String>, On<String>) {
    let now = calc(move || b.options.with(|o| o.sample(tool).map_or_else(|| o.pen_ink.clone(), |i| i.ink.clone())));
    let pick = move |ink: String| {
        b.options.update(|o| match o.sample_mut(tool) {
            Some(i) => i.ink = ink,
            None => o.pen_ink = ink,
        })
    };
    (now, On::from(pick))
}

fn hue(b: Bench, tool: Which) -> (Signal<&'static str>, On<&'static str>) {
    let read = move |o: &Chosen| match tool {
        Which::Note if !o.note_own.is_empty() => "own",
        Which::Note => o.note,
        _ if o.shape.hollow || o.shape.hue.is_none() => "",
        _ => washed(&o.shape).0,
    };
    let pick = move |to: &'static str| {
        b.options.update(|o| {
            // Bấm lại màu đang chọn là bỏ chọn.
            let to = if read(o) == to { "" } else { to };
            if tool == Which::Note {
                o.note = to;
                o.note_own.clear();
            } else {
                o.shape.hollow = false;
                wash(&mut o.shape, Hue::parse(to));
            }
        })
    };
    (calc(move || b.options.with(read)), On::from(pick))
}

/// Màu giấy tự chọn của công cụ này.
fn own(b: Bench, tool: Which) -> (Signal<String>, On<String>) {
    let now = calc(move || {
        b.options.with(|o| match tool {
            Which::Note => o.note_own.clone(),
            _ if o.shape.hollow => String::new(),
            _ => o.shape.paint.clone(),
        })
    });
    let pick = move |code: String| {
        b.options.update(|o| {
            if tool == Which::Note {
                o.note_own = code;
            } else {
                o.shape.hollow = false;
                wash_own(&mut o.shape, &code);
            }
        })
    };
    (now, On::from(pick))
}

/// Nút nền trắng của hình.
fn white(b: Bench, phone: bool) -> impl IntoView {
    let on = calc(move || b.options.with(|o| o.shape.hue.is_none() && !o.shape.hollow));
    let press = move |_| {
        b.options.update(|o| {
            o.shape.hollow = false;
            wash(&mut o.shape, None);
        })
    };
    view! { <InkDot phone=phone ink="#ffffff" on=on on_press=press /> }
}

#[component]
pub fn Options() -> impl IntoView {
    let b = Bench::here();
    let kit = Memo::new(move |_| kit(b));
    let place = move || {
        let left = stand_of(b, kit.get()).0;
        format!("position: absolute; left: calc(50% + {left}px); bottom: 120px; z-index: 5")
    };
    let tip = calc(move || format!("left: {}px", stand_of(b, kit.get()).1));
    let bar = move || {
        let k = kit.get();
        let ((ink, on_ink), (hue, on_hue), (own, on_own)) = (ink(b, k.tool), hue(b, k.tool), own(b, k.tool));
        view! {
            <div style="animation: bz-rise .16s ease">
                <FloatBar label=k.label point="down" tip=tip>
                    {buttons(b, k.kinds)}
                    {buttons(b, k.more)}
                    {(!k.sizes.is_empty()).then(|| view! { <BarLine />{buttons(b, k.sizes)} })}
                    {(!k.kinds.is_empty() && (k.inks || k.hues)).then(|| view! { <BarLine /> })}
                    {k.inks.then(|| view! { <InkRow ink=ink on_pick=on_ink /> })}
                    {k.white.then(|| white(b, false))}
                    {k.hues.then(|| view! { <span style="padding: 0 5px"><ColorPick hue=hue on_pick=on_hue own=own on_own=on_own /></span> })}
                </FloatBar>
            </div>
        }
    };
    // `None` là vòng sticker. Vòng đó tự đổi dáng, nên không được dựng lại khi bề ngang của nó đổi.
    let stacked = Memo::new(move |_| (b.tool.get() != Which::Stamp).then(|| slim(b, kit.get())));
    view! {
        <div data-ui="" style=place>
            <StyleAbove />
            {move || match stacked.get() {
                Some(false) => bar().into_any(),
                _ => view! { <OptionsPhone /> }.into_any(),
            }}
        </div>
    }
}

#[component]
pub fn OptionsPhone() -> impl IntoView {
    let b = Bench::here();
    let kit = Memo::new(move |_| kit(b));
    let tip = calc(move || format!("left: {}px", stand_of(b, kit.get()).1));
    let place = move || format!("position: relative; left: {}px", if b.phone { stand_of(b, kit.get()).0 } else { 0.0 });
    let bar = move || {
        let k = kit.get();
        let ((ink, on_ink), (hue, on_hue), (own, on_own)) = (ink(b, k.tool), hue(b, k.tool), own(b, k.tool));
        view! {
            <FloatBar label=k.label phone=true wide=calc(move || phone_wide(b, k)) point="down" tip=tip>
                {(!k.kinds.is_empty()).then(|| view! {
                    <div style="display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between">
                        {buttons(b, k.kinds)}
                        {buttons(b, k.more)}
                        {(!k.sizes.is_empty()).then(|| view! { <BarLine />{buttons(b, k.sizes)} })}
                    </div>
                })}
                {k.inks.then(|| view! { <InkRow phone=true ink=ink on_pick=on_ink /> })}
                {k.hues.then(|| view! {
                    <div style="min-height: 44px; display: flex; align-items: center; justify-content: space-around">
                        {k.white.then(|| white(b, true))}
                        <span style="flex: 1; max-width: 258px"><ColorPick phone=true hue=hue on_pick=on_hue own=own on_own=on_own /></span>
                    </div>
                })}
            </FloatBar>
        }
    };
    let stamps = Memo::new(move |_| b.tool.get() == Which::Stamp);
    view! { <div style=place>{move || if stamps.get() { view! { <StampWheel /> }.into_any() } else { bar().into_any() }}</div> }
}

#[component]
pub fn Tray() -> impl IntoView {
    let b = Bench::here();
    // Trên Android, đang gõ thì khay nhường chỗ cho bàn phím.
    let shown = calc(move || !b.touch || b.write.with(String::is_empty));
    let wide = calc(move || tray_wide(b.size.get().w, b.phone));
    let place = move || {
        let (w, half) = (wide.get(), wide.get() / 2.0);
        format!("position: absolute; left: calc(50% - {}px); bottom: 0; z-index: 3; width: {w}px", if b.phone { half } else { near(half) })
    };
    // Mặt vẽ hẹp thì hình trên khay nhỏ lại, để không đè lên nhau.
    let small = calc(move || b.phone || b.tight(560.0));
    let scale = calc(move || match b.size.get().w {
        _ if b.phone => 0.7,
        w if b.tight(NARROW) => (tool_wide(w, false, "") / 66.0).min(0.7),
        _ => 0.8,
    });
    let held = Memo::new(move |_| match b.side.get() {
        Some(Side::Image) => Which::Image,
        Some(Side::Shapes) => Which::Shape,
        Some(Side::Task) => Which::Task,
        _ => b.tool.get(),
    });
    let nth = calc(move || Which::ALL.iter().position(|(tool, ..)| *tool == held.get()));
    let tools = move || {
        Which::ALL.map(|(tool, art, label)| {
            let on = calc(move || held.get() == tool);
            // Vừa kéo ra rồi quay lại khay thì không phải là bấm.
            let press = move |_| {
                if !b.moved.get_value() {
                    b.take_tool(tool);
                }
            };
            // Món đang ở trên tay thì chỗ của nó trên khay mờ đi. Khay điện thoại còn phải cuộn ngang được.
            let gone = Memo::new(move |_| b.lifted.with(|l| l.is_some_and(|l| l.tool == tool)));
            let slot = move || format!("opacity: {}; transition: opacity .12s ease{}", if gone.get() { 0.3 } else { 1.0 }, if b.phone { "" } else { "; touch-action: none; --keys-top: -4px" });
            view! {
                <div data-keys=Cmd::Take(tool).keys() on:pointerdown=move |e| b.lift(&e, tool) style=slot>
                    <Tool label=t!(label) art=art width=calc(move || tool_wide(b.size.get().w, b.phone, art)) phone=small scale=scale on=on pull=true on_press=press />
                </div>
            }
        }).collect_view()
    };
    view! {
        <Show when=yes!(shown)>
            <div data-ui="" style=place>
                <ToolTray label=t!("Công cụ vẽ") phone=b.phone width=wide held=nth slide=b.slide>
                    {tools()}
                </ToolTray>
            </div>
        </Show>
    }
}

/// Hình của món vừa nhấc khỏi khay, đi theo con trỏ tới khi ra mặt vẽ và thành món thật.
#[component]
pub fn Ghost() -> impl IntoView {
    let b = Bench::here();
    let art = Memo::new(move |_| b.lifted.get().filter(|l| l.art).and_then(|l| Which::ALL.into_iter().find(|(tool, ..)| *tool == l.tool)).map(|(_, art, _)| art));
    let shown = calc(move || art.with(Option::is_some));
    let place = move || {
        let at = b.lifted.get().map(|l| l.at).unwrap_or_default();
        format!("position: absolute; left: {}px; top: {}px; z-index: 7; pointer-events: none; transform: translate(-50%, -60%) rotate(-5deg) scale(1.12); filter: drop-shadow(0 10px 5px rgba(35, 40, 74, .2))", at.x, at.y)
    };
    view! {
        <Show when=yes!(shown)>
            <div aria-hidden="true" style=place>
                <ToolArt art=calc(move || art.get().unwrap_or("note")) />
            </div>
        </Show>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bar_points_at_its_tool() {
        // Mặt vẽ rộng 1092: khay 700 đứng giữa, tám món dàn đều.
        let mid = |n: f64| 196.0 + 18.0 + 39.0 + n * 586.0 / 7.0;
        for (n, wide) in [(0, 540.0), (1, 230.0), (4, 444.0), (5, 240.0)] {
            let (left, tip) = stand(n, 1092.0, wide, false, 0.0);
            assert!((546.0 + left + tip + 12.0 - mid(n as f64)).abs() <= 1.0, "{n}: {left} {tip}");
        }
        // Thanh rộng hơn chỗ còn lại thì tựa vào mép, mũi nhọn vẫn chỉ đúng món.
        assert_eq!(stand(0, 640.0, 540.0, false, 0.0), (-310.0, 43.0));
    }

    #[test]
    fn on_a_phone_the_tip_follows_the_tray_as_it_slides() {
        let one = tool_column(360.0, COUNT);
        let tip = |n: usize, slide: f64| stand(n, 360.0, 284.0, true, slide).1;
        assert_eq!(tip(2, 0.0), near(8.0 + 2.5 * one - 38.0 - 12.0));
        assert_eq!(tip(2, 40.0), tip(2, 0.0) - 40.0);
        assert_eq!((tip(0, 90.0), tip(7, 0.0)), (14.0, 246.0));
        // Bút ở sát mép trái: thanh dời sang trái cho mũi nhọn chỉ đúng giữa nó.
        let (left, tip) = stand(0, 360.0, 284.0, true, 0.0);
        assert_eq!((left, 38.0 + left + tip + 12.0), (-24.0, 8.0 + one / 2.0));
    }

    #[test]
    fn every_tool_fits_a_narrow_window() {
        for room in [372.0, 420.0, 560.0, 640.0, 1092.0] {
            let each = Which::ALL.map(|(_, art, _)| tool_wide(room, false, art));
            assert!(each.iter().sum::<f64>() + 2.0 * PAD <= tray_wide(room, false), "{room}");
            assert!(each.iter().all(|one| *one >= 33.0), "{room}");
        }
    }
}
