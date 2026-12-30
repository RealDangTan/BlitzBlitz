//! Đọc từng món đang vẽ trên trang ra SVG: hỏi trình duyệt chỗ đứng, màu và chỗ xuống dòng của từng phần, thay vì tính lại
//! từ bản ghi. Nhờ vậy file giống hệt màn hình, và component nào đổi hình thì file tự đổi theo.

use super::ink::{self, Color, Corners, Letter, corner, cross, escape, inset, n, paint, px, rounded, shrink};
use crate::prelude::*;
use std::collections::BTreeSet;
use std::ops::Deref;
use wasm_bindgen::JsCast;
use web_sys::{CanvasRenderingContext2d, CssStyleDeclaration, DomRect, Element, HtmlCanvasElement, HtmlElement, Node, Range};

/// Một trang đã đọc xong, còn đợi ảnh và phông.
#[derive(Default)]
pub struct Page {
    pub body: String,
    /// Các khuôn cắt và bóng mà `body` nhắc tới.
    pub defs: String,
    /// Khung quanh mọi món. `None` khi trang trống.
    pub span: Option<Rect>,
    /// Ảnh chưa nhúng. Trong `body`, chỗ của ảnh thứ mấy thì có số đó nằm giữa hai dấu [`SLOT`].
    pub shots: Vec<Shot>,
    /// Phông và độ đậm đã dùng, cùng mọi ký tự có mặt, để chỉ nhúng phần phông cần thiết.
    pub fonts: BTreeSet<(String, String)>,
    pub letters: BTreeSet<char>,
}

/// Một tấm ảnh: các địa chỉ thử lần lượt, và cỡ của nó trên board.
pub struct Shot {
    pub urls: Vec<String>,
    pub w: f64,
    pub h: f64,
}

/// Dấu giữ chỗ của ảnh, đứng trước và sau số thứ tự của nó. Chữ của người dùng không bao giờ có ký tự này, vì `escape` đã
/// bỏ nó.
pub const SLOT: char = '\u{1}';

/// Chỗ đặt bản sao của từng món để đo, ở đúng cỡ thật dù mặt vẽ đang thu nhỏ hay phóng to. Không ai kịp nhìn thấy nó: đặt
/// vào rồi gỡ ra ngay trong một lượt.
pub struct Stage {
    el: HtmlElement,
    corner: (f64, f64),
    /// Khung app đang bị phóng to bao nhiêu.
    k: f64,
    range: Range,
    pen: CanvasRenderingContext2d,
}

impl Stage {
    pub fn new(home: &HtmlElement) -> Option<Stage> {
        let el: HtmlElement = document().create_element("div").ok()?.dyn_into().ok()?;
        // Lớp này tắt mọi hiệu ứng ở bên trong, và motion.js cũng không đụng tới nó.
        el.set_class_name("bz-leave");
        el.set_attribute("style", "position: absolute; left: 0; top: 0; z-index: -1; width: 1000px; height: 1000px; opacity: 0; pointer-events: none").ok()?;
        let canvas: HtmlCanvasElement = document().create_element("canvas").ok()?.dyn_into().ok()?;
        let pen = canvas.get_context("2d").ok()??.dyn_into().ok()?;
        let range = document().create_range().ok()?;
        home.append_child(&el).ok()?;
        let r = el.get_bounding_client_rect();
        let k = r.width() / 1000.0;
        Some(Stage { el, corner: (r.x(), r.y()), k: if k > 0.0 { k } else { 1.0 }, range, pen })
    }

    /// Một khung trên màn hình nằm ở đâu trên board.
    fn at(&self, r: &DomRect) -> Rect {
        Rect { x: (r.x() - self.corner.0) / self.k, y: (r.y() - self.corner.1) / self.k, w: r.width() / self.k, h: r.height() / self.k }
    }

    /// Màu thật của một màu viết trong CSS, như `var(--ink)`, theo bản sáng hay tối đang hiện.
    pub fn color(&self, css: &str) -> Option<Color> {
        HtmlElement::style(&self.el).set_property("color", css).ok()?;
        ink::color(&window().get_computed_style(&self.el).ok()??.get_property_value("color").ok()?)
    }
}

impl Drop for Stage {
    fn drop(&mut self) {
        self.el.remove();
    }
}

/// Đọc các món này thành một trang, từ lớp dưới lên lớp trên. `wire` là đường của một mũi tên, `area` là khung của một món.
pub fn draw<T: Deref<Target = Thing>>(stage: &Stage, world: &HtmlElement, things: &[T], wire: impl Fn(&Thing) -> Option<Wire>, area: impl Fn(&Thing) -> Option<Rect>) -> Page {
    let mut pen = Tracer { stage, page: Page::default(), clips: 0, photo: None, tail: None, cut: false };
    // Như trên mặt vẽ: khung ở dưới cùng, rồi mũi tên, rồi mọi món khác.
    let layer = |t: &Thing| match t.what() {
        What::Frame => 0,
        What::Link => 1,
        _ => 2,
    };
    for want in 0..3 {
        for t in things.iter().filter(|t| layer(t) == want) {
            let mut span = area(t);
            if t.is_link() {
                if let Some(w) = wire(t) {
                    pen.wire(t, &w);
                }
            } else if let Ok(Some(el)) = world.query_selector(&format!("div[data-item=\"{}\"]", t.id)) {
                let paper = pen.item(&el, t);
                // Tờ giấy tự dài theo chữ, nên cỡ thật nằm trên trang chứ không nằm trong bản ghi.
                if t.what() == What::Note {
                    span = bound([span, paper].into_iter().flatten());
                }
            }
            let thick = if matches!(t.what(), What::Path | What::Link) { t.thick() / 2.0 } else { 0.0 };
            pen.page.span = bound([pen.page.span, span.map(|r| inset(&r, [-thick; 4]))].into_iter().flatten());
        }
    }
    pen.page
}

/// Những điều khối con nhận từ khối chứa nó.
#[derive(Clone, Default)]
struct Within {
    /// Khối ngoài cắt mọi thứ lòi ra khỏi khung này.
    seen: Option<(Rect, Corners)>,
    /// Gạch chân, gạch ngang.
    line: String,
}

struct Tracer<'a> {
    stage: &'a Stage,
    page: Page,
    clips: usize,
    /// Địa chỉ ảnh cỡ đầy đủ của món đang đọc.
    photo: Option<String>,
    /// Chỗ hết chữ của dòng vừa viết, tính trong `body`, và khối đang đọc có chữ nào bị cắt mà chưa có dấu ba chấm không.
    tail: Option<usize>,
    cut: bool,
}

/// Hỏi kiểu đã tính xong của một thẻ.
fn style_of(el: &Element) -> Option<CssStyleDeclaration> {
    window().get_computed_style(el).ok().flatten()
}

fn get(css: &CssStyleDeclaration, name: &str) -> String {
    css.get_property_value(name).unwrap_or_default()
}

fn hidden(css: &CssStyleDeclaration) -> bool {
    get(css, "display") == "none" || get(css, "visibility") == "hidden" || get(css, "opacity") == "0"
}

fn kids(of: &Node) -> impl Iterator<Item = Node> + use<> {
    let all = of.child_nodes();
    (0..all.length()).filter_map(move |i| all.item(i))
}

fn corners(css: &CssStyleDeclaration, r: &Rect) -> Corners {
    ["top-left", "top-right", "bottom-right", "bottom-left"].map(|c| corner(&get(css, &format!("border-{c}-radius")), r))
}

/// Bề dày viền: trên, phải, dưới, trái.
fn borders(css: &CssStyleDeclaration) -> [f64; 4] {
    ["top", "right", "bottom", "left"].map(|s| px(&get(css, &format!("border-{s}-width"))))
}

impl Tracer<'_> {
    /// Đọc một món từ bản sao của nó. Trả về khung thật của khối đầu tiên bên trong.
    fn item(&mut self, el: &Element, t: &Thing) -> Option<Rect> {
        let twin: Element = el.clone_node_with_deep(true).ok()?.dyn_into().ok()?;
        self.stage.el.append_child(&twin).ok()?;
        self.photo = picture_url(&t.art(), false).filter(|_| t.is_photo());
        self.walk(&twin, &Within::default());
        let inner = twin.first_element_child().map(|el| self.stage.at(&el.get_bounding_client_rect()));
        twin.remove();
        inner
    }

    fn walk(&mut self, el: &Element, within: &Within) {
        let Some(css) = style_of(el).filter(|css| !hidden(css)) else { return };
        // Đo lúc còn đứng thẳng rồi mới xoay cả nhóm. Đây là bản sao, nên cứ gỡ phép xoay của nó ra.
        let turn = ink::matrix(&get(&css, "transform"));
        if let Some(el) = el.dyn_ref::<HtmlElement>().filter(|_| turn.is_some()) {
            let _ = HtmlElement::style(el).set_property("transform", "none");
        }
        let start = self.page.body.len();
        let own = self.stage.at(&el.get_bounding_client_rect());
        if el.tag_name().eq_ignore_ascii_case("svg") {
            self.sketch(el, &css, &own, within);
        } else {
            self.block(el, &css, &own, within);
        }
        let mut hold = String::new();
        let fade: f64 = get(&css, "opacity").parse().unwrap_or(1.0);
        if fade < 1.0 {
            hold += &format!(" opacity=\"{}\"", n(fade));
        }
        if let Some([a, b, c, d, e, f]) = turn {
            let origin = get(&css, "transform-origin");
            let mut origin = origin.split_whitespace().map(px);
            let (x, y) = (own.x + origin.next().unwrap_or(0.0), own.y + origin.next().unwrap_or(0.0));
            hold += &format!(" transform=\"translate({} {}) matrix({a} {b} {c} {d} {e} {f}) translate({} {})\"", n(x), n(y), n(-x), n(-y));
        }
        self.wrap(start, &hold);
    }

    /// Một khối thường: nền, viền, ảnh, rồi tới những thứ bên trong.
    fn block(&mut self, el: &Element, css: &CssStyleDeclaration, own: &Rect, within: &Within) {
        // Đoạn chữ có nền mà xuống dòng thì gồm nhiều khung.
        let boxes = el.get_client_rects();
        for r in (0..boxes.length()).filter_map(|i| boxes.item(i)) {
            self.paint(&self.stage.at(&r), css, within);
        }
        if let Some(img) = el.dyn_ref::<web_sys::HtmlImageElement>() {
            let how = if get(css, "object-fit") == "contain" { "meet" } else { "slice" };
            self.picture(vec![img.src()], own, corners(css, own), how, within);
            return;
        }
        let mut inside = within.clone();
        let line = get(css, "text-decoration-line");
        if !line.is_empty() && line != "none" && !inside.line.contains(&line) {
            inside.line = format!("{} {line}", inside.line).trim().to_owned();
        }
        if !matches!(get(css, "overflow-x").as_str(), "" | "visible") {
            let by = borders(css);
            let mine = inset(own, by);
            let seen = within.seen.as_ref().map_or(mine, |(out, _)| cross(out, &mine));
            inside.seen = Some((seen, shrink(&corners(css, own), by)));
        }
        // Khối chỉ hiện vài dòng thì dòng cuối còn thấy phải có dấu ba chấm, kể cả khi chỗ bị cắt rơi đúng vào đầu một đoạn.
        let clamp = !matches!(get(css, "-webkit-line-clamp").as_str(), "" | "none");
        if clamp {
            (self.tail, self.cut) = (None, false);
        }
        for kid in kids(el) {
            if let Some(el) = kid.dyn_ref::<Element>() {
                self.walk(el, &inside);
            } else if kid.node_type() == Node::TEXT_NODE {
                self.words(&kid, css, &inside);
            }
        }
        if clamp && self.cut && let Some(at) = self.tail {
            self.page.body.insert(at, '…');
        }
    }

    /// Bóng, nền và viền của một khung.
    fn paint(&mut self, r: &Rect, css: &CssStyleDeclaration, within: &Within) {
        if r.w <= 0.0 || r.h <= 0.0 {
            return;
        }
        let start = self.page.body.len();
        let round = corners(css, r);
        let sides = ["top", "right", "bottom", "left"];
        let wide = borders(css);
        let ink: [Option<Color>; 4] = std::array::from_fn(|i| ink::color(&get(css, &format!("border-{}-color", sides[i]))).filter(|_| wide[i] > 0.0));
        let fill = ink::color(&get(css, "background-color"));
        for s in ink::shadows(&get(css, "box-shadow")).iter().rev().filter(|s| s.blur == 0.0) {
            let by = [-s.spread; 4];
            let r = inset(&Rect { x: r.x + s.x, y: r.y + s.y, ..*r }, by);
            self.page.body += &format!("<path d=\"{}\"{}/>", rounded(&r, &round), paint("fill", Some(&s.color)));
        }
        let even = ink[0].is_some() && wide.iter().all(|w| *w == wide[0]) && ink.iter().all(|c| *c == ink[0]);
        if even {
            // Viền đều thì vẽ bằng một nét, để mở trong Figma còn sửa được độ dày.
            let (w, half) = (wide[0], [wide[0] / 2.0; 4]);
            let dash = if get(css, "border-top-style") == "dashed" { format!(" stroke-dasharray=\"{} {}\"", n(w * 2.0), n(w)) } else { String::new() };
            self.page.body += &format!("<path d=\"{}\"{}{} stroke-width=\"{}\"{dash}/>", rounded(&inset(r, half), &shrink(&round, half)), paint("fill", fill.as_ref()), paint("stroke", ink[0].as_ref()), n(w));
        } else {
            if fill.is_some() {
                self.page.body += &format!("<path d=\"{}\"{}/>", rounded(r, &round), paint("fill", fill.as_ref()));
            }
            // Các cạnh dày khác nhau: mỗi màu là phần nằm giữa mép ngoài và mép trong.
            let mut done: Vec<&Color> = vec![];
            for c in ink.iter().flatten() {
                if done.contains(&c) {
                    continue;
                }
                done.push(c);
                let by = std::array::from_fn(|i| if ink[i].as_ref() == Some(c) { wide[i] } else { 0.0 });
                self.page.body += &format!("<path d=\"{}{}\" fill-rule=\"evenodd\"{}/>", rounded(r, &round), rounded(&inset(r, by), &shrink(&round, by)), paint("fill", Some(c)));
            }
        }
        self.confine(start, r, within);
        let urls = ink::urls(&get(css, "background-image"));
        if !urls.is_empty() {
            let how = if get(css, "background-size").contains("contain") { "meet" } else { "slice" };
            self.picture(urls, r, round, how, within);
        }
    }

    fn picture(&mut self, urls: Vec<String>, r: &Rect, round: Corners, how: &str, within: &Within) {
        let start = self.page.body.len();
        let clip = self.clip(r, &round);
        let no = self.page.shots.len();
        self.page.body += &format!("<image x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" preserveAspectRatio=\"xMidYMid {how}\" clip-path=\"url(#{clip})\" xlink:href=\"{SLOT}{no}{SLOT}\"/>", n(r.x), n(r.y), n(r.w), n(r.h));
        self.page.shots.push(Shot { urls: self.photo.clone().into_iter().chain(urls).collect(), w: r.w, h: r.h });
        self.confine(start, r, within);
    }

    // ---- Hình vẽ

    /// Một thẻ `svg`: icon, hình trong thư viện, nét bút, sticker, ảnh vẽ sẵn.
    fn sketch(&mut self, el: &Element, css: &CssStyleDeclaration, own: &Rect, within: &Within) {
        let start = self.page.body.len();
        self.shapes(el);
        if self.page.body.len() == start {
            return;
        }
        let view: Vec<f64> = el.get_attribute("viewBox").unwrap_or_default().split([' ', ',']).filter_map(|v| v.parse().ok()).collect();
        let slice = el.get_attribute("preserveAspectRatio").is_some_and(|how| how.contains("slice"));
        let (x, y, k) = match view[..] {
            [left, top, w, h] if w > 0.0 && h > 0.0 => {
                let (a, b) = (own.w / w, own.h / h);
                let k = if slice { a.max(b) } else { a.min(b) };
                (own.cx() - (left + w / 2.0) * k, own.cy() - (top + h / 2.0) * k, k)
            }
            _ => (own.x, own.y, 1.0),
        };
        let size = if k == 1.0 { String::new() } else { format!(" scale({})", (k * 1e4).round() / 1e4) };
        self.wrap(start, &format!(" transform=\"translate({} {}){size}\"", n(x), n(y)));
        if let Some(s) = ink::drop_shadow(&get(css, "filter")) {
            let id = self.name();
            self.page.defs += &format!(
                "<filter id=\"{id}\" x=\"-20%\" y=\"-20%\" width=\"140%\" height=\"140%\"><feGaussianBlur in=\"SourceAlpha\" stdDeviation=\"{}\"/><feOffset dx=\"{}\" dy=\"{}\" result=\"low\"/><feFlood flood-color=\"{}\" flood-opacity=\"{}\"/><feComposite in2=\"low\" operator=\"in\"/><feMerge><feMergeNode/><feMergeNode in=\"SourceGraphic\"/></feMerge></filter>",
                n(s.blur), n(s.x), n(s.y), s.color.code, n(s.color.alpha),
            );
            self.wrap(start, &format!(" filter=\"url(#{id})\""));
        }
        let round = corners(css, own);
        if get(css, "overflow-x") != "visible" && (slice || round.iter().any(|c| c.0 > 0.0)) {
            let id = self.clip(own, &round);
            self.wrap(start, &format!(" clip-path=\"url(#{id})\""));
        }
        // Khối SVG cỡ 1x1 chỉ là gốc tọa độ, nét của nó nằm ở chỗ khác.
        if own.w > 1.0 && own.h > 1.0 {
            self.confine(start, own, within);
        }
    }

    fn shapes(&mut self, from: &Element) {
        const PARTS: [(&str, &[&str]); 7] = [
            ("path", &["d"]),
            ("rect", &["x", "y", "width", "height", "rx", "ry"]),
            ("circle", &["cx", "cy", "r"]),
            ("ellipse", &["cx", "cy", "rx", "ry"]),
            ("line", &["x1", "y1", "x2", "y2"]),
            ("polyline", &["points"]),
            ("polygon", &["points"]),
        ];
        for el in kids(from).filter_map(|kid| kid.dyn_into::<Element>().ok()) {
            let Some(css) = style_of(&el).filter(|css| !hidden(css)) else { continue };
            let mut hold = el.get_attribute("transform").map(|t| format!(" transform=\"{}\"", escape(&t))).unwrap_or_default();
            let fade: f64 = get(&css, "opacity").parse().unwrap_or(1.0);
            if fade < 1.0 {
                hold += &format!(" opacity=\"{}\"", n(fade));
            }
            let tag = el.tag_name();
            if tag == "g" {
                let start = self.page.body.len();
                self.shapes(&el);
                self.wrap(start, &hold);
                continue;
            }
            let Some((tag, names)) = PARTS.iter().find(|(name, _)| *name == tag) else { continue };
            let wide = px(&get(&css, "stroke-width"));
            let (fill, line) = (ink::color(&get(&css, "fill")), ink::color(&get(&css, "stroke")).filter(|_| wide > 0.0));
            // Vùng trong suốt chỉ để bấm cho dễ thì không có trong file.
            if (fill.is_none() && line.is_none()) || (*tag == "path" && el.get_attribute("d").is_none_or(|d| d.is_empty())) {
                continue;
            }
            let mut out = format!("<{tag}");
            for name in *names {
                if let Some(v) = el.get_attribute(name) {
                    out += &format!(" {name}=\"{}\"", escape(&v));
                }
            }
            out += &hold;
            out += &paint("fill", fill.as_ref());
            if line.is_some() {
                out += &paint("stroke", line.as_ref());
                out += &format!(" stroke-width=\"{}\" stroke-linecap=\"{}\" stroke-linejoin=\"{}\"", n(wide), get(&css, "stroke-linecap"), get(&css, "stroke-linejoin"));
                let dash = get(&css, "stroke-dasharray").replace("px", "");
                if !dash.is_empty() && dash != "none" {
                    out += &format!(" stroke-dasharray=\"{dash}\"");
                }
            }
            self.page.body += &out;
            self.page.body += "/>";
        }
    }

    /// Mũi tên lấy từ đường đã tính chứ không từ trang, vì mũi tên đang chọn được vẽ xanh và dày hơn.
    fn wire(&mut self, t: &Thing, w: &Wire) {
        let ink = self.stage.color(pen(&t.ink_or(WIRE_INK)));
        let (thick, dash) = (t.thick(), dashes(&t.line, t.thick()));
        let mut out = format!("<g fill=\"none\"{} stroke-width=\"{}\" stroke-linecap=\"round\" stroke-linejoin=\"round\"><path d=\"{}\" stroke-dasharray=\"{dash}\"/>", paint("stroke", ink.as_ref()), n(thick), w.d);
        if !w.nib.is_empty() {
            out += &format!("<path d=\"{}\"/>", w.nib);
        }
        if !w.head.is_empty() {
            out += &format!("<path d=\"{}\"{} stroke-width=\"1\"/>", w.head, paint("fill", ink.as_ref()));
        }
        self.page.body += &out;
        self.page.body += "</g>";
    }

    // ---- Chữ

    /// Một đoạn chữ liền: mỗi dòng là một `tspan`, đứng đúng chỗ trình duyệt đã đặt nó.
    fn words(&mut self, node: &Node, css: &CssStyleDeclaration, within: &Within) {
        let all = node.text_content().unwrap_or_default();
        if all.chars().all(ink::blank) {
            return;
        }
        let range = &self.stage.range;
        let (mut letters, mut lost, mut to): (Vec<Letter>, usize, u32) = (vec![], 0, 0);
        for ch in all.chars() {
            let from = to;
            to += ch.len_utf16() as u32;
            if range.set_start(node, from).is_err() || range.set_end(node, to).is_err() {
                continue;
            }
            // Ký tự đầu dòng có khi được báo hai chỗ: cuối dòng trước với bề ngang 0, rồi mới tới chỗ thật.
            let spots: Vec<DomRect> = range.get_client_rects().map(|s| (0..s.length()).filter_map(|i| s.item(i)).collect()).unwrap_or_default();
            match spots.iter().find(|r| r.width() > 0.0).or(spots.last()).map(|r| self.stage.at(r)) {
                Some(r) => {
                    letters.push(Letter { ch, x: r.x, y: r.y, r: r.r(), h: r.h });
                    lost = 0;
                }
                // Dấu rời, hay phần sau của một emoji ghép, có khi không có chỗ riêng: nó đi cùng ký tự trước.
                None if !ink::blank(ch) => {
                    if let Some(last) = letters.last().copied() {
                        letters.push(Letter { ch, x: last.r, ..last });
                        lost += 1;
                    }
                }
                None => {}
            }
        }
        // Cả một đoạn dài ở cuối không có chỗ thì đó là chữ đã bị trình duyệt giấu.
        let gone = lost > 8;
        if gone {
            letters.truncate(letters.len() - lost);
        }
        let [family, size, weight, slant] = ["font-family", "font-size", "font-weight", "font-style"].map(|name| get(css, name));
        self.stage.pen.set_font(&format!("{slant} {weight} {size} {family}"));
        let Ok(dot) = self.stage.pen.measure_text("…") else { return };
        // Khung của chữ cao từ đỉnh tới đáy phông, còn SVG thì đặt chữ theo đường chân.
        let (up, down) = (dot.font_bounding_box_ascent(), dot.font_bounding_box_descent());
        let base = if up + down > 0.0 { up / (up + down) } else { 0.8 };
        let (mut rows, cut) = ink::rows(&letters, within.seen.as_ref().map(|(r, _)| r), dot.width());
        if gone && !cut && let Some(row) = rows.last_mut() {
            row.text.push('…');
            row.r += dot.width();
        }
        let Some(last) = rows.last() else {
            self.cut = true;
            return;
        };
        self.cut = false;
        // Neo chữ theo cách canh của nó, để máy thiếu phông mở file ra thì chữ vẫn nằm cân.
        let (anchor, part) = match get(css, "text-align").as_str() {
            "center" => (" text-anchor=\"middle\"", 0.5),
            "right" | "end" => (" text-anchor=\"end\"", 1.0),
            _ => ("", 0.0),
        };
        let mut look = format!("{}{anchor}", paint("fill", ink::color(&get(css, "color")).as_ref()));
        if slant != "normal" {
            look += " font-style=\"italic\"";
        }
        if !within.line.is_empty() {
            look += &format!(" text-decoration=\"{}\"", within.line);
        }
        let gap = px(&get(css, "letter-spacing"));
        if gap != 0.0 {
            look += &format!(" letter-spacing=\"{}\"", n(gap));
        }
        let bold = px(&get(css, "-webkit-text-stroke-width"));
        if bold > 0.0 {
            look += &format!("{} stroke-width=\"{}\"", paint("stroke", ink::color(&get(css, "-webkit-text-stroke-color")).as_ref()), n(bold));
        }
        if get(css, "font-synthesis") == "none" {
            look += " style=\"font-synthesis:none\"";
        }
        let end = last.text.clone();
        let spans: String = rows.iter().map(|r| format!("<tspan x=\"{}\" y=\"{}\">{}</tspan>", n(r.x + (r.r - r.x) * part), n(r.y + r.h * base), escape(&r.text))).collect();
        self.page.body += &format!("<text xml:space=\"preserve\" font-family=\"{}\" font-size=\"{}\" font-weight=\"{weight}\"{look}>{spans}</text>", escape(&family).replace("&quot;", "'"), n(px(&size)));
        // Đã có dấu ba chấm thì khối chứa nó khỏi thêm nữa.
        self.tail = (!end.ends_with('…')).then(|| self.page.body.len() - "</tspan></text>".len());
        self.page.letters.extend(rows.iter().flat_map(|r| r.text.chars()));
        self.page.fonts.insert((family, weight));
    }

    // ---- Nhóm và khuôn cắt

    /// Gói mọi thứ viết từ `start` vào một nhóm.
    fn wrap(&mut self, start: usize, hold: &str) {
        if hold.is_empty() || self.page.body.len() == start {
            return;
        }
        let open = format!("<g{hold}>");
        self.page.body.insert_str(start, &open);
        self.page.body += "</g>";
        self.tail = self.tail.map(|at| if at >= start { at + open.len() } else { at });
    }

    fn name(&mut self) -> String {
        self.clips += 1;
        format!("c{}", self.clips)
    }

    fn clip(&mut self, r: &Rect, round: &Corners) -> String {
        let id = self.name();
        self.page.defs += &format!("<clipPath id=\"{id}\"><path d=\"{}\"/></clipPath>", rounded(r, round));
        id
    }

    /// Thứ vừa vẽ từ `start`, nằm trong `r`, mà lòi ra khỏi khối chứa nó thì cắt đi.
    fn confine(&mut self, start: usize, r: &Rect, within: &Within) {
        let Some((seen, round)) = &within.seen else { return };
        if inset(seen, [-0.5; 4]).holds(r) {
            return;
        }
        if !seen.touches(r) {
            self.page.body.truncate(start);
            return;
        }
        let id = self.clip(seen, round);
        self.wrap(start, &format!(" clip-path=\"url(#{id})\""));
    }
}
