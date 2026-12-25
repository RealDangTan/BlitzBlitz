//! Từ MarkdownView.dc.html của bản vẽ. Markdown chỉ để đọc, dùng trên giấy ghi chú và trong nhật ký habit.
use super::icons;
use crate::prelude::*;
use blitz_core::note::{Line, LineKind, Look, Run, parse, runs};
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use web_sys::{Element, HtmlElement, ResizeObserver};

/// Dòng trống vẫn phải cao bằng một dòng chữ.
const BLANK: &str = "\u{200b}";

/// Cỡ chữ, màu chữ và độ đậm lấy từ thẻ ngoài. Nền không trắng thì thẻ ngoài đổi màu cho hợp bằng `--md-link`,
/// `--md-code`, `--md-quote`, và làm chữ đậm dày thêm bằng `--md-bold` khi chữ thường vốn đã đậm.
#[component]
pub fn MarkdownText(
    #[prop(into)] text: Signal<String>,
    /// Cao tối đa bao nhiêu px. Chữ thừa được cắt ở dòng cuối còn lọt, kèm dấu ba chấm. Để trống là hiện hết.
    #[prop(into, optional)]
    room: Signal<Option<f64>>,
    /// Chữ nằm trên thứ kéo và bấm được: link chỉ mở khi giữ Ctrl, như trong mô tả của Task.
    #[prop(optional)]
    quiet: bool,
) -> impl IntoView {
    let page = NodeRef::<html::Div>::new();
    // Đợi tới lúc sắp vẽ để đo trên chữ mới. Khối có thể đã biến mất trong lúc đợi.
    let fit_soon = move || {
        request_animation_frame(move || {
            if let Some((page, room)) = page.try_get_untracked().flatten().zip(room.try_get_untracked()) {
                fit(&page, room);
            }
        });
    };
    let tight = Memo::new(move |_| room.with(Option::is_some));
    Effect::new(move |was: Option<bool>| {
        text.track();
        room.track();
        if tight.get() || was == Some(true) {
            fit_soon();
        }
        tight.get()
    });
    // Bề ngang hay font đổi thì chữ xuống dòng khác đi.
    Effect::new(move |_| {
        let Some(page) = page.get().filter(|_| tight.get()) else { return };
        let run = Closure::<dyn FnMut()>::new(fit_soon);
        let Ok(watch) = ResizeObserver::new(run.as_ref().unchecked_ref()) else { return };
        watch.observe(&page);
        let live = StoredValue::new_local((watch, run));
        on_cleanup(move || {
            live.try_with_value(|(watch, _)| watch.disconnect());
        });
    });
    let rows = move || {
        let lines = text.with(|t| parse(t.trim_end()));
        let quote = |i: usize| lines.get(i).is_some_and(|l| l.kind == LineKind::Quote);
        (0..lines.len()).map(|i| row(&lines[i], i > 0, (i > 0 && quote(i - 1), quote(i + 1)), quiet)).collect_view()
    };
    view! {
        <div>
            <div node_ref=page style="position: relative; white-space: pre-wrap; overflow-wrap: anywhere">{rows}</div>
        </div>
    }
}

/// Một dòng. `joined` cho biết dòng trên và dòng dưới có cùng khối trích dẫn không.
fn row(l: &Line, below: bool, joined: (bool, bool), quiet: bool) -> impl IntoView + use<> {
    let mut look = String::new();
    // Dấu đầu dòng và bề ngang của nó. Chữ xuống dòng thì thẳng hàng với chữ, không chui xuống dưới dấu.
    let mut mark = None;
    let mut body = l.body.clone();
    match &l.kind {
        LineKind::Text => {}
        LineKind::Head(n) => {
            let size = [1.45, 1.25, 1.12][(*n as usize).clamp(1, 3) - 1];
            let top = if below { ".2em" } else { "0" };
            look = format!("padding-top: {top}; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.25; font-size: {size}em");
        }
        LineKind::Dot => mark = Some((1.0, "•".into_any())),
        LineKind::Num(n) => {
            let n = format!("{n}.");
            mark = Some((n.len() as f64 * 0.55 + 0.35, n.into_any()));
        }
        LineKind::Todo { done, .. } => {
            mark = Some((1.5, tick_box(*done).into_any()));
            if *done {
                look = "text-decoration: line-through; opacity: .7".into();
            }
        }
        LineKind::Quote => {
            let (top, end) = joined;
            let (up, down) = (if top { ("0", "0") } else { (".3em", ".6em") }, if end { ("0", "0") } else { (".3em", ".6em") });
            look = format!("padding: {} .7em {}; border-radius: {} {} {} {}; background: var(--md-quote, var(--sun))", up.0, down.0, up.1, up.1, down.1, down.1);
        }
        LineKind::Image { .. } => mark = Some((1.5, sign("image").into_any())),
        LineKind::File { .. } => mark = Some((1.5, sign("paperclip").into_any())),
    }
    if body.trim().is_empty() {
        body = match l.kind {
            LineKind::Image { .. } => t!("Ảnh"),
            LineKind::File { .. } => "File",
            _ => BLANK,
        }
        .into();
    }
    if let Some((pad, _)) = &mark {
        look += &format!("; padding-left: {}em", l.deep as f64 * 1.2 + pad);
    }
    let mark = mark.map(|(pad, sign)| view! { <span style=format!("display: inline-block; width: {pad}em; margin-left: -{pad}em")>{sign}</span> });
    let words = match l.can_type() {
        true => runs(&body).into_iter().map(|r| word(r, quiet)).collect_view().into_any(),
        false => body.into_any(),
    };
    view! { <div style=look>{mark}{words}</div> }
}

fn word(r: Run, quiet: bool) -> AnyView {
    let look = match r.look {
        Look::Plain => return view! { <span>{r.text}</span> }.into_any(),
        Look::Link => return link(r, quiet).into_any(),
        Look::Bold => "font-weight: 800; -webkit-text-stroke: var(--md-bold, 0)",
        Look::Italic => "font-style: italic",
        Look::Strike => "text-decoration: line-through",
        Look::Code => "padding: 0 .35em; border-radius: .35em; background: var(--md-code, var(--soft)); font-family: ui-monospace, Consolas, monospace; font-size: .92em; line-height: 1; box-decoration-break: clone; -webkit-box-decoration-break: clone",
    };
    view! { <span style=look>{r.text}</span> }.into_any()
}

fn link(r: Run, quiet: bool) -> impl IntoView {
    // Người dùng gõ gì vào chỗ địa chỉ cũng được, nên chỉ mở những địa chỉ chắc là trang web hay thư.
    let href = ["https://", "http://", "mailto:"].iter().any(|s| r.href.starts_with(s)).then_some(r.href);
    let to = href.clone();
    let follow = move |e: ev::MouseEvent| {
        // Để trình duyệt tự đi thì cả app bị thay bằng trang đó.
        e.prevent_default();
        if let Some(to) = to.as_ref().filter(|_| !quiet || e.ctrl_key() || e.meta_key()) {
            e.stop_propagation();
            open(to);
        }
    };
    view! {
        <a href=(!quiet).then(|| href.clone()).flatten() data-href=href title=quiet.then_some(t!("Ctrl + bấm để mở")) draggable="false" on:click=follow style="color: var(--md-link, var(--blue)); text-decoration: underline">
            {r.text}
        </a>
    }
}

fn open(address: &str) {
    let _ = window().open_with_url_and_target(address, "_blank");
}

/// Mở link nằm dưới con trỏ, kể cả khi có ô nhập trong suốt phủ lên trên.
pub(super) fn open_under(e: &ev::MouseEvent) -> bool {
    let hit = document().elements_from_point(e.client_x() as f32, e.client_y() as f32);
    let href = hit.iter().find_map(|el| el.dyn_into::<Element>().ok()?.get_attribute("data-href"));
    href.inspect(|to| open(to)).is_some()
}

/// Ô việc chỉ để nhìn, màu theo chữ.
fn tick_box(done: bool) -> impl IntoView {
    view! {
        <svg aria-label=if done { t!("Đã xong") } else { t!("Chưa xong") } role="img" viewBox="0 0 24 24" style="width: 1.05em; height: 1.05em; vertical-align: -.17em; fill: none; stroke: currentColor; stroke-width: 3; stroke-linecap: round; stroke-linejoin: round">
            <path d={"M7 2.5h10a4.5 4.5 0 0 1 4.5 4.5v10a4.5 4.5 0 0 1-4.5 4.5h-10a4.5 4.5 0 0 1-4.5-4.5v-10a4.5 4.5 0 0 1 4.5-4.5z"} />
            {done.then(|| view! { <path d={"m16.5 8.8-6 6.4L7.5 12"} /> })}
        </svg>
    }
}

fn sign(name: &str) -> impl IntoView + use<> {
    let shapes = icons::paths(name).iter().map(|(d, _)| view! { <path d=*d /> }).collect_view();
    view! {
        <svg aria-hidden="true" viewBox="0 0 24 24" style="width: 1.05em; height: 1.05em; vertical-align: -.17em; fill: none; stroke: currentColor; stroke-width: 2.6; stroke-linecap: round; stroke-linejoin: round">{shapes}</svg>
    }
}

/// Cắt chữ cho vừa `room` px. Mỗi khối có cỡ chữ riêng nên phải đo xem lọt mấy dòng, rồi trình duyệt lo dấu ba chấm.
fn fit(page: &HtmlElement, room: Option<f64>) {
    let look = HtmlElement::style(page);
    for name in ["display", "-webkit-box-orient", "-webkit-line-clamp", "overflow", "visibility"] {
        let _ = look.remove_property(name);
    }
    let Some(room) = room else { return };
    // Số dòng còn lọt, và số dòng tính tới dòng có chữ cuối cùng: dấu ba chấm không đứng một mình ở dòng trống.
    let (mut lines, mut solid) = (0.0, 0.0);
    let mut next = page.first_element_child().and_then(|el| el.dyn_into::<HtmlElement>().ok());
    let cut = loop {
        let Some(el) = next else { break false };
        let Ok(Some(css)) = window().get_computed_style(&el) else { return };
        let px = |name: &str| css.get_property_value(name).ok().and_then(|v| v.trim_end_matches("px").parse::<f64>().ok()).unwrap_or_default();
        let (line, top, end) = (px("line-height").max(1.0), px("padding-top"), px("padding-bottom"));
        let all = ((el.offset_height() as f64 - top - end) / line).round();
        let fits = ((room - el.offset_top() as f64 - top + 0.5) / line).floor().clamp(0.0, all);
        lines += fits;
        if fits > 0.0 && el.text_content().is_some_and(|t| t != BLANK) {
            solid = lines;
        }
        if fits < all {
            break true;
        }
        next = el.next_element_sibling().and_then(|el| el.dyn_into().ok());
    };
    if !cut {
        return;
    }
    if solid == 0.0 {
        let _ = look.set_property("visibility", "hidden");
        return;
    }
    for (name, value) in [("display", "-webkit-box"), ("-webkit-box-orient", "vertical"), ("-webkit-line-clamp", &solid.to_string()), ("overflow", "hidden")] {
        let _ = look.set_property(name, value);
    }
}
