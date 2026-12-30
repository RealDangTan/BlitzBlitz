//! Bảng "Kiểu": nền, viền, phông, cỡ chữ, nét và hai đầu mũi tên. Nó đổi món đang chọn, hoặc đổi kiểu cho những món mà
//! công cụ đang cầm sắp đặt xuống.

use super::bench::Bench;
use super::state::Tool;
use crate::prelude::*;
use blitz_core::shape;

/// Bề ngang của bảng.
pub const WIDE: f64 = 346.0;
/// Bảng đứng cách món chừng này, để chừa các chấm nối ở hai bên.
const APART: f64 = 54.0;
/// Khay và thanh nằm dưới bảng chiếm nhiều nhất chừng này.
const BELOW: f64 = 262.0;

/// Bảng kiểu đứng cạnh món `a`: bên phải nếu còn chỗ, không thì bên trái, rồi mới tới sát mép phải. Bảng cao `tall`, còn
/// `w` và `h` là cỡ mặt vẽ.
pub fn beside(a: Rect, tall: f64, (w, h): (f64, f64)) -> Spot {
    let (right, left, edge) = (a.r() + APART, a.x - APART - WIDE, w - WIDE - 12.0);
    let x = if right <= edge { right } else if left >= 12.0 { left } else { edge.max(12.0) };
    Spot { x: near(x), y: near(a.y.min(h - 116.0 - tall).max(12.0)) }
}

/// Kiểu đang sửa: loại món, và bản ghi đang mang kiểu đó.
fn subject(b: Bench) -> Option<(What, BoardItem)> {
    let tool = b.tool.get();
    let thing = if tool == Tool::Select {
        (*b.see(&b.sel()?)?).clone()
    } else {
        Thing { item: b.options.with(|o| o.sample(tool).cloned())?, task: None }
    };
    let what = thing.what();
    (what.has_style() && thing.look != "frame").then_some((what, thing.item))
}

/// Có gì để sửa trong bảng kiểu lúc này không.
pub fn can_style(b: Bench) -> bool {
    subject(b).is_some()
}

/// Bảng "Kiểu" khi nó đang mở, đứng ngay trên thanh của công cụ hay của món đang chọn. Dài quá
/// phần còn trống phía trên thanh thì nó cuộn bên trong.
#[component]
pub fn StyleAbove() -> impl IntoView {
    let b = Bench::here();
    let open = calc(move || b.styling.get() && can_style(b));
    view! {
        <Show when=yes!(open)>
            <div data-ui="" style=move || format!("width: {WIDE}px; max-width: calc(100vw - 20px); max-height: {}px; margin-bottom: 14px; pointer-events: auto; animation: bz-rise .16s ease", (b.size.get().h - BELOW).max(150.0))>
                <StyleCard />
            </div>
        </Show>
    }
}

/// Một nhóm nút, có tên ở trên.
fn group(label: &'static str, body: impl IntoView + 'static) -> impl IntoView {
    view! {
        <div role="group" aria-label=label>
            <div style="margin: 0 0 1px 4px; font-size: 13px; font-weight: 800; color: var(--ink-3)">{label}</div>
            <div style="display: flex; flex-wrap: wrap; align-items: center">{body}</div>
        </div>
    }
}

/// Khung vẽ của một nút: 26 × 26, nét theo màu của nút.
fn icon(body: impl IntoView + 'static) -> impl IntoView {
    view! { <svg aria-hidden="true" width="26" height="26" viewBox="0 0 26 26" style="display: block; overflow: visible; fill: none; stroke: currentColor; stroke-width: 2.6; stroke-linecap: round; stroke-linejoin: round">{body}</svg> }
}

fn letter(size: f64) -> impl IntoView {
    view! { <span aria-hidden="true" style=format!("font-size: {size}px; font-weight: 800; line-height: 1")>"A"</span> }
}

/// Bảy nút vẫn nằm gọn một hàng.
const SLIM: &str = "41px";

#[component]
pub fn StyleCard() -> impl IntoView {
    let b = Bench::here();
    let now = Memo::new(move |_| subject(b));
    let what = Memo::new(move |_| now.with(|n| n.as_ref().map(|(what, _)| *what)));
    move || {
        let rows = match what.get()? {
            What::Box => view! { {form(b, now)}{paper(b, now)}{border(b, now)}{fonts(b, now)}{letters(b, now, &LETTERS)}{aligns(b, now)} }.into_any(),
            What::Text => view! { {inks(b, now, t!("Màu chữ"))}{fonts(b, now)}{letters(b, now, &HEADINGS)}{aligns(b, now)} }.into_any(),
            What::Link => view! { {inks(b, now, t!("Màu"))}{route(b, now)}{ends(b, now)} }.into_any(),
            _ => view! { {fonts(b, now)}{aligns(b, now)} }.into_any(),
        };
        Some(view! {
            <div role="dialog" aria-label=t!("Kiểu") style="box-sizing: border-box; width: 100%; max-height: inherit; overflow: hidden auto; overscroll-behavior: contain; scrollbar-width: thin; background: var(--paper); border: 2px solid var(--line-2); border-bottom-width: 6px; border-radius: 20px; padding: 10px 10px 8px; box-shadow: 0 14px 34px rgba(35, 40, 74, .18); display: flex; flex-direction: column; gap: 8px">
                {rows}
            </div>
        })
    }
}

type Now = Memo<Option<(What, BoardItem)>>;

/// Đọc một điều từ kiểu đang sửa.
fn is(now: Now, f: impl Fn(&BoardItem) -> bool + Send + Sync + 'static) -> Signal<bool> {
    calc(move || now.with(|n| n.as_ref().is_some_and(|(_, i)| f(i))))
}

fn ink_of(now: Now) -> Signal<String> {
    calc(move || now.with(|n| n.as_ref().map(|(_, i)| i.ink.clone()).unwrap_or_default()))
}

// ---- Hình

const FORMS: [(bool, &str); 2] = [(false, vi!("Nổi khối")), (true, vi!("Hình trơn"))];

/// Hình kiểu của app, có đáy dày và góc bo, hay hình trơn. Icon chỉ có nét nên không có gì để chọn ở đây.
fn form(b: Bench, now: Now) -> impl IntoView {
    let solid = is(now, |i| shape::icon(&i.look).is_none());
    let one = move |(raw, label): (bool, &'static str)| {
        view! {
            <div style="width: 50%">
                <PickBox label=t!(label) on=is(now, move |i| i.raw == raw) wide="100%" on_press=move |_| b.restyle(|i| i.raw = raw)>
                    <span style="display: flex; align-items: center; gap: 8px; font-size: 15px; font-weight: 800">{form_art(raw)}{t!(label)}</span>
                </PickBox>
            </div>
        }
    };
    view! {
        <Show when=yes!(solid)>
            {group(t!("Dáng hình"), FORMS.map(one).collect_view())}
        </Show>
    }
}

fn form_art(raw: bool) -> AnyView {
    if raw {
        return icon(view! { <path d="M3.5 5.5H22.5V20.5H3.5Z" style="stroke-linejoin: miter"></path> }).into_any();
    }
    let block = "M8.5 4H17.5A5 5 0 0 1 22.5 9V14A5 5 0 0 1 17.5 19H8.5A5 5 0 0 1 3.5 14V9A5 5 0 0 1 8.5 4Z";
    icon(view! { <path d=block transform="translate(0 3)" style="fill: currentColor"></path><path d=block style="fill: var(--paper)"></path> }).into_any()
}

fn paper(b: Bench, now: Now) -> impl IntoView {
    let worn = Memo::new(move |_| now.with(|n| n.as_ref().filter(|(_, i)| !i.hollow && i.hue.is_some()).map(|(_, i)| washed(i)).unwrap_or_default()));
    let (hue, own) = (calc(move || worn.get().0), calc(move || worn.get().1));
    // Không nền thì màu đã chọn vẫn còn, để viền và chữ giữ màu đó.
    let none = move |_| b.restyle(|i| i.hollow = !i.hollow);
    let paint = move |hue: Option<Hue>| {
        b.restyle(|i| {
            i.hollow = false;
            wash(i, hue);
        })
    };
    let on_own = move |code: String| {
        b.repaint(|i| {
            i.hollow = false;
            wash_own(i, &code);
        })
    };
    group(
        t!("Nền"),
        view! {
            <PickBox label=t!("Không nền") on=is(now, |i| i.hollow) wide="36px" on_press=none>
                {icon(view! { <circle cx="13" cy="13" r="9.5"></circle><path d="M6.500 19.500L19.500 6.500"></path> })}
            </PickBox>
            <InkDot ink="#ffffff" on=is(now, |i| !i.hollow && i.hue.is_none()) on_press=move |_| paint(None) />
            <span style="padding-left: 5px"><ColorPick hue=hue on_pick=move |word: &'static str| paint(Hue::parse(word)) own=own on_own=on_own /></span>
        },
    )
}

fn border(b: Bench, now: Now) -> impl IntoView {
    let line = move |(key, label): (&'static str, &'static str)| {
        view! {
            <PickBox label=t!(label) on=is(now, move |i| i.line == key) wide=SLIM on_press=move |_| b.restyle(|i| i.line = key.into())>
                {line_art(key)}
            </PickBox>
        }
    };
    let rim = move |(size, label): (f64, &'static str)| {
        view! {
            <PickBox label=t!(label) on=is(now, move |i| i.line != "none" && thick_or(i.rim, RIMS[1]) == size) wide=SLIM on_press=move |_| b.restyle(|i| {
                i.rim = size;
                // Đang bỏ viền mà chọn độ dày tức là muốn có viền lại.
                if i.line == "none" {
                    i.line.clear();
                }
            })>
                {thick_art(size)}
            </PickBox>
        }
    };
    // Bấm lại màu có sẵn đang chọn thì viền về theo màu của hình.
    let pick = move |ink: String| {
        let ready = INKS.iter().any(|(c, _)| *c == ink);
        b.repaint(|i| i.ink = if ready && i.ink == ink { String::new() } else { ink.clone() });
    };
    group(
        t!("Viền"),
        view! {
            {LINES.map(line).collect_view()}
            {RIMS.into_iter().zip(WIDTHS).map(rim).collect_view()}
            <div style="width: 100%"><InkRow ink=ink_of(now) on_pick=pick /></div>
        },
    )
}

const WIDTHS: [&str; 3] = [vi!("Nét mảnh"), vi!("Nét vừa"), vi!("Nét đậm")];

fn thick_or(v: f64, other: f64) -> f64 {
    if v > 0.0 { v } else { other }
}

fn line_art(key: &'static str) -> AnyView {
    match key {
        "none" => icon(view! { <path d="M6 6L20 20M20 6L6 20"></path> }).into_any(),
        _ => icon(view! { <path d="M2.500 13H23.500" style=format!("stroke-width: 3; stroke-dasharray: {}", dashes(key, 2.4))></path> }).into_any(),
    }
}

fn thick_art(size: f64) -> impl IntoView {
    icon(view! { <path d="M4 13H22" style=format!("stroke-width: {}", size * 1.3)></path> })
}

// ---- Chữ

fn inks(b: Bench, now: Now, label: &'static str) -> impl IntoView {
    let pick = move |ink: String| b.repaint(|i| (i.ink, i.hue) = (ink.clone(), None));
    group(label, view! { <div style="width: 100%"><InkRow phone=true ink=ink_of(now) on_pick=pick /></div> })
}

fn fonts(b: Bench, now: Now) -> impl IntoView {
    let one = move |f: &'static Font| {
        view! {
            <div style="width: 50%">
                <PickBox label=f.name on=is(now, move |i| Font::of(i).key == f.key) wide="100%" on_press=move |_| b.restyle(|i| Font::wear(f.key, i))>
                    <span style=f.look(17.0)>{f.name}</span>
                </PickBox>
            </div>
        }
    };
    group(t!("Phông chữ"), FONTS.iter().map(one).collect_view())
}

fn letters(b: Bench, now: Now, sizes: &'static [(f64, &'static str); 4]) -> impl IntoView {
    let base = sizes[1].0;
    let one = move |(n, (size, label)): (usize, &'static (f64, &'static str))| {
        view! {
            <PickBox label=t!(*label) on=is(now, move |i| thick_or(i.size, base) == *size) wide="50px" on_press=move |_| b.restyle(|i| i.size = *size)>
                {letter([13.0, 18.0, 24.0, 31.0][n])}
            </PickBox>
        }
    };
    group(t!("Cỡ chữ"), sizes.iter().enumerate().map(one).collect_view())
}

fn aligns(b: Bench, now: Now) -> impl IntoView {
    let one = move |(key, label): (&'static str, &'static str)| {
        view! {
            <PickBox label=t!(label) on=is(now, move |i| aligned(i) == key) wide="50px" on_press=move |_| b.restyle(|i| i.align = key.into())>
                {align_art(key)}
            </PickBox>
        }
    };
    group(t!("Canh chữ"), ALIGNS.map(one).collect_view())
}

/// Ba dòng chữ dài ngắn khác nhau, đứng về phía của `key`.
fn align_art(key: &str) -> impl IntoView + use<> {
    let to = lean(key);
    let rows = [(6.5, 18.0), (13.0, 10.0), (19.5, 14.0)].map(|(y, long)| format!("M{} {y}h{long}", 4.0 + (18.0 - long) * to));
    icon(view! { <path d=rows.concat()></path> })
}

// ---- Mũi tên

fn route(b: Bench, now: Now) -> impl IntoView {
    let way = move |(key, label): (&'static str, &'static str)| {
        let on = calc(move || now.with(|n| n.as_ref().is_some_and(|(_, i)| i.look == key || (i.look.is_empty() && key == "curve"))));
        view! { <OptButton art=key label=t!(label) on=on on_press=move |_| b.restyle(|i| i.look = key.into()) /> }
    };
    let thick = move |(size, label): (f64, &'static str)| {
        view! {
            <PickBox label=t!(label) on=is(now, move |i| thick_or(i.size, THICKS[1]) == size) on_press=move |_| b.restyle(|i| i.size = size)>
                {thick_art(size)}
            </PickBox>
        }
    };
    let line = move |(key, label): (&'static str, &'static str)| {
        view! {
            <PickBox label=t!(label) on=is(now, move |i| i.line == key) on_press=move |_| b.restyle(|i| i.line = key.into())>
                {line_art(key)}
            </PickBox>
        }
    };
    view! {
        {group(t!("Đường đi"), WAYS.map(way).collect_view())}
        {group(t!("Nét"), view! { {LINES.into_iter().take(3).map(line).collect_view()}<BarLine />{THICKS.into_iter().zip(WIDTHS).map(thick).collect_view()} })}
    }
}

/// Các đường đi của mũi tên.
pub const WAYS: [(&str, &str); 3] = [("curve", vi!("Đường cong")), ("straight", vi!("Đường thẳng")), ("elbow", vi!("Gấp khúc"))];

fn ends(b: Bench, now: Now) -> impl IntoView {
    let row = move |tail: bool| {
        Cap::ALL
            .map(|(cap, word, label)| {
                let on = is(now, move |i| {
                    let (start, end) = Cap::both(i);
                    cap == if tail { start } else { end }
                });
                let press = move |_| b.restyle(|i| *(if tail { &mut i.start } else { &mut i.end }) = word.to_owned());
                view! {
                    <PickBox label=t!(label) on=on on_press=press>
                        {cap_art(cap, tail)}
                    </PickBox>
                }
            })
            .collect_view()
    };
    view! {
        {group(t!("Đuôi"), row(true))}
        {group(t!("Mũi"), row(false))}
    }
}

/// Đầu mũi tên chỉ sang phải, còn của đuôi thì chỉ sang trái.
fn cap_art(cap: Cap, tail: bool) -> impl IntoView {
    let (d, solid, stop) = cap.sample(Spot { x: 23.0, y: 13.0 });
    let look = if solid { "fill: currentColor; stroke-width: 1" } else { "" };
    let flip = if tail { "translate(26 0) scale(-1 1)" } else { "" };
    icon(view! { <g transform=flip><path d=format!("M3 13H{stop}")></path><path d=d style=look></path></g> })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_card_stands_beside_its_item() {
        let view = (1092.0, 838.0);
        let at = |x: f64, y: f64| beside(Rect { x, y, w: 150.0, h: 64.0 }, 380.0, view);
        assert_eq!(at(200.0, 100.0), Spot { x: 404.0, y: 100.0 });
        // Hết chỗ bên phải thì sang trái, và không chìm xuống dưới khay.
        assert_eq!(at(800.0, 700.0), Spot { x: 400.0, y: 342.0 });
        // Món to choán cả mặt vẽ thì bảng nằm ở mép phải.
        assert_eq!(beside(Rect { x: 40.0, y: -50.0, w: 1000.0, h: 900.0 }, 380.0, view), Spot { x: 734.0, y: 12.0 });
    }
}
