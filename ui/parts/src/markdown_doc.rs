//! Từ MarkdownDoc.dc.html của bản vẽ.
use crate::attach::files_in;
use crate::dom;
use crate::page::{END, Page, Sent, Step, len16, same};
use crate::prelude::*;
use blitz_core::note::{LineKind, Look, Run, runs};
use std::time::Duration;
use wasm_bindgen::JsCast;
use web_sys::HtmlTextAreaElement;

/// Việc bên ngoài làm được với trang, đưa ra qua `on_ready`.
#[derive(Clone, Copy)]
pub struct DocHandle {
    /// Nút của [`MdBar`]: `bold`, `head`, `list`, `todo`.
    pub tool: On<&'static str>,
    /// Thêm một dòng, như dòng của [`Attach::line`], vào sau dòng đang gõ.
    pub insert: On<String>,
    /// Đưa con trỏ vào dòng đầu.
    pub first: On<()>,
}

/// File, board hay link vừa được bấm mở.
#[derive(Clone, Debug, PartialEq)]
pub struct DocLink {
    pub label: String,
    pub kind: String,
    pub target: String,
}

/// Nút vừa bấm ở cuối dòng của một Sub-task.
#[derive(Clone, Copy)]
enum Ask {
    /// Cạnh dưới của dòng, tính theo cửa sổ.
    Alarm(f64),
    Remove,
}

#[derive(Clone, PartialEq)]
struct Block {
    key: u32,
    last: &'static str,
    line: bool,
    pic: bool,
    file: bool,
    dot: bool,
    num: String,
    todo: bool,
    done: bool,
    sub: Id,
    /// Khung và kiểu chữ của dòng.
    frame: String,
    look: String,
    body: String,
    /// Của ảnh và file.
    kind: String,
    src: String,
}

fn blocks_of(page: &Page) -> Vec<Block> {
    let quote = |i: Option<usize>| i.and_then(|i| page.rows.get(i)).is_some_and(|r| r.line.kind == LineKind::Quote);
    page.rows
        .iter()
        .enumerate()
        .map(|(i, r)| {
            let l = &r.line;
            let mut b = Block {
                key: r.key,
                last: if i + 1 == page.rows.len() { "yes" } else { "no" },
                line: l.can_type(),
                pic: false,
                file: false,
                dot: l.kind == LineKind::Dot,
                num: String::new(),
                todo: false,
                done: false,
                sub: Id::new(),
                frame: "padding: 2px 0".into(),
                look: String::new(),
                body: l.body.clone(),
                kind: String::new(),
                src: String::new(),
            };
            match &l.kind {
                LineKind::Text | LineKind::Dot => {}
                LineKind::Head(n) => {
                    let size = [23, 20, 18][(*n as usize).clamp(1, 3) - 1];
                    b.look = format!("font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.3; font-size: {size}px");
                    b.frame = format!("padding: {}px 0 3px", if i > 0 { 12 } else { 0 });
                }
                LineKind::Num(n) => b.num = format!("{n}."),
                LineKind::Todo { done, id } => {
                    (b.todo, b.done, b.sub) = (true, *done, id.clone().unwrap_or_default());
                    if *done {
                        b.look = "color: var(--ink-3); text-decoration: line-through".into();
                    }
                    b.frame = "padding: 4px 0".into();
                }
                LineKind::Quote => {
                    // Các dòng trích dẫn liền nhau thành một khối.
                    let top = if quote(i.checked_sub(1)) { 0 } else { 12 };
                    let end = if quote(Some(i + 1)) { "0 0" } else { "12px 12px; margin-bottom: 6px" };
                    b.frame = format!("padding: 9px 14px; background: var(--sun); border-radius: {top}px {top}px {end}");
                }
                LineKind::Image { src } => (b.pic, b.src) = (true, src.clone()),
                LineKind::File { label, target } => (b.file, b.kind, b.src) = (true, label.clone(), target.clone()),
            }
            if l.deep > 0 {
                b.frame += &format!("; margin-left: {}px", l.deep as u32 * 24);
            }
            b
        })
        .collect()
}

fn look_of(r: &Run) -> &'static str {
    match r.look {
        Look::Plain => "",
        Look::Bold => "font-weight: 800",
        Look::Italic => "font-style: italic",
        Look::Strike => "text-decoration: line-through",
        Look::Code => "padding: 1px 6px; border-radius: 6px; background: var(--soft); font-family: ui-monospace, Consolas, monospace; font-size: 14px",
        Look::Link => "color: var(--blue); text-decoration: underline",
    }
}

/// Người dùng đang bôi đen chữ để chép, không phải bấm để gõ.
fn selecting() -> bool {
    window().get_selection().ok().flatten().is_some_and(|s| !s.is_collapsed())
}

/// Chữ nằm dưới con trỏ chuột: nút chữ và vị trí trong nó.
fn caret_at(x: i32, y: i32) -> Option<(web_sys::Node, usize)> {
    let doc = document();
    let get = |o: &wasm_bindgen::JsValue, k: &str| js_sys::Reflect::get(o, &k.into()).ok().filter(|v| !v.is_null() && !v.is_undefined());
    let call = |name: &str| get(&doc, name)?.dyn_into::<js_sys::Function>().ok()?.call2(&doc, &x.into(), &y.into()).ok().filter(|v| !v.is_null());
    let (hit, node, offset) = match call("caretPositionFromPoint") {
        Some(hit) => (hit, "offsetNode", "offset"),
        None => (call("caretRangeFromPoint")?, "startContainer", "startOffset"),
    };
    Some((get(&hit, node)?.dyn_into().ok()?, get(&hit, offset)?.as_f64()? as usize))
}

#[component]
pub fn MarkdownDoc(
    /// Mô tả của Task. Đổi từ nơi khác trong lúc đang gõ thì hai bên được ghép lại, con trỏ không nhảy.
    /// Sang Task khác thì dựng lại component.
    #[prop(into)]
    text: Signal<String>,
    #[prop(into, default = t!("Viết gì cũng được, dán ảnh vào cũng được").into())] hint: Signal<String>,
    /// Mở ra là đang gõ ở dòng này. -1 là không.
    #[prop(into, default = (-1).into())]
    line: Signal<i32>,
    #[prop(into, default = "auto".into())] pic_height: Signal<String>,
    /// Ảnh cao tối đa bao nhiêu px. 0 là theo `pic_height`.
    #[prop(into, optional)]
    pic_max: Signal<f64>,
    /// Khoảng trống bấm được ở cuối trang.
    #[prop(into, default = 24.0.into())]
    tail: Signal<f64>,
    #[prop(into, optional)] starters: Signal<bool>,
    /// Bản mới của mô tả, 0,4 giây sau lần gõ cuối, hoặc ngay khi rời trang, tick hay thêm ảnh.
    #[prop(into, optional)]
    on_text: On<String>,
    #[prop(into, optional)] on_ready: On<DocHandle>,
    #[prop(into, optional)] on_escape: On<ev::KeyboardEvent>,
    #[prop(into, optional)] on_open: On<DocLink>,
    /// File vừa dán hoặc thả vào trang. Cất bằng [`keep_files`] rồi gọi `insert` của [`DocHandle`].
    #[prop(into, optional)]
    on_files: On<Vec<web_sys::File>>,
    /// Giờ nhắc của các Sub-task trong trang, hiện ở cuối dòng.
    #[prop(into, optional)]
    alarms: Signal<Vec<SubAlarm>>,
    /// Đặt giờ nhắc cho một Sub-task. Số đi kèm là cạnh dưới của dòng, tính theo cửa sổ. Có hàm này hoặc `on_remove`
    /// thì cuối mỗi dòng tick mới có nút.
    #[prop(into, optional)]
    on_alarm: On<(Id, f64)>,
    /// Xóa một Sub-task. Lúc gọi thì trang đã gửi lưu mọi chữ đang gõ.
    #[prop(into, optional)]
    on_remove: On<Id>,
    /// Trang giống hệt nhau ở hai cỡ màn hình. Vẫn nhận prop này để gọi được như các component khác.
    #[prop(into, optional, name = "phone")]
    _phone: Signal<bool>,
) -> impl IntoView {
    let page = RwSignal::new(text.with_untracked(|t| Page::read(t)));
    let at = RwSignal::new(None::<u32>);
    // Dòng ảnh đang được xem to.
    let viewing = RwSignal::new(None::<u32>);
    // Ô đang gõ, chỗ cần đặt con trỏ khi ô của dòng ấy hiện ra, và dòng vừa rời, để biết ảnh chèn vào đâu.
    let area = StoredValue::new_local(None::<HtmlTextAreaElement>);
    let want = StoredValue::new(None::<(u32, usize, usize)>);
    let last = StoredValue::new(None::<u32>);
    // Bấm chuột vào một dòng thì trang đứng yên; đi bằng phím thì cuộn theo.
    let still = StoredValue::new(false);
    let shift = StoredValue::new(false);
    if let Ok(i) = usize::try_from(line.get_untracked()) {
        page.update(|p| {
            if p.rows.is_empty() {
                p.end();
            }
        });
        at.set(page.with_untracked(|p| p.rows.get(i).map(|r| r.key)));
    }

    // ---- Lưu. `known` là bản cuối kho dữ liệu đưa xuống; `sent` là các bản đã gửi mà chưa thấy về.
    let known = StoredValue::new(text.get_untracked());
    let sent = StoredValue::new(Vec::<Sent>::new());
    let timer = StoredValue::new(None::<TimeoutHandle>);
    let save = move || {
        if let Some(t) = timer.try_update_value(Option::take).flatten() {
            t.clear();
        }
        let Some((now, keys)) = page.try_with_untracked(|p| (p.text(), p.keys())) else { return };
        let before = sent.with_value(|s| s.last().map(|s| s.text.clone())).unwrap_or_else(|| known.get_value());
        if on_text.is_set() && !same(&now, &before) {
            sent.update_value(|s| {
                s.push(Sent { text: now.clone(), keys });
                let old = s.len().saturating_sub(20);
                s.drain(..old);
            });
            on_text.call(now);
        }
    };
    let save_soon = move || {
        if let Some(t) = timer.try_update_value(Option::take).flatten() {
            t.clear();
        }
        timer.set_value(set_timeout_with_handle(save, Duration::from_millis(400)).ok());
    };
    on_cleanup(save);
    // Dòng vừa gõ chưa có id thì đợi nó lưu xong rồi mới làm việc của nút.
    let wait = StoredValue::new(None::<(u32, Ask)>);
    let act = move |key: u32, ask: Ask| {
        let id = page.with_untracked(|p| p.sub(key));
        wait.set_value(id.is_none().then_some((key, ask)));
        match (id, ask) {
            (Some(id), Ask::Alarm(y)) => on_alarm.call((id, y)),
            (Some(id), Ask::Remove) => on_remove.call(id),
            (None, _) => {}
        }
    };
    Effect::new(move |_| {
        let new = text.get();
        if new == known.get_value() {
            return;
        }
        let echo = sent.with_value(|s| s.iter().position(|s| same(&s.text, &new)));
        page.update(|p| match echo {
            Some(i) => {
                let back = sent.try_update_value(|s| s.drain(..=i).next_back()).flatten();
                if let Some(back) = back {
                    p.adopt(&back, &new, at.get_untracked());
                }
            }
            None => p.merge(&known.get_value(), &new),
        });
        known.set_value(new);
        if at.get_untracked().is_some_and(|k| page.with_untracked(|p| p.index(k).is_none())) {
            at.set(None);
        }
        if echo.is_none() {
            save_soon();
        }
        if let Some((key, ask)) = wait.get_value() {
            act(key, ask);
        }
    });

    // ---- Con trỏ
    let place = move |el: &HtmlTextAreaElement, body: &str, a: usize, b: usize| {
        if el.value() != body {
            el.set_value(body);
        }
        dom::focus(el);
        let n = len16(body);
        let a = a.min(n);
        let _ = el.set_selection_range(a as u32, b.clamp(a, n) as u32);
        if !still.get_value() {
            dom::show(el);
        }
        still.set_value(false);
    };
    let go = move |step: Step| match step {
        Step::Close => {
            at.set(None);
            viewing.set(None);
        }
        Step::Go(key, a, b) => {
            wait.set_value(None);
            last.set_value(Some(key));
            viewing.set(None);
            let body = page.with_untracked(|p| p.index(key).map(|i| p.rows[i].line.body.clone()));
            match area.get_value().filter(|_| at.get_untracked() == Some(key)).zip(body) {
                Some((el, body)) => place(&el, &body, a, b),
                None => {
                    want.set_value(Some((key, a, b)));
                    at.set(Some(key));
                }
            }
        }
    };
    // Làm một thao tác trên trang rồi đưa con trỏ tới chỗ của nó.
    let run = move |f: &mut dyn FnMut(&mut Page) -> Option<Step>| {
        let step = page.try_update(f).flatten();
        let done = step.is_some();
        if let Some(step) = step {
            go(step);
            save_soon();
        }
        done
    };
    let here = move || at.get_untracked().and_then(|k| page.with_untracked(|p| p.index(k)));
    let to_end = move || {
        run(&mut |p| Some(p.end()));
    };
    let wrap = move |mark: &str| match here().zip(area.get_value()) {
        Some((i, el)) => {
            let (a, b) = dom::caret(&el);
            run(&mut |p| Some(p.wrap(i, a, b, mark)));
        }
        None => to_end(),
    };
    let tool = move |what: &'static str| {
        if what == "bold" {
            wrap("**");
            return;
        }
        let i = here();
        let a = i.and(area.get_value()).map_or(0, |el| dom::caret(&el).0);
        run(&mut |p| Some(p.mark(i, what, a)));
    };
    let insert = move |raw: String| {
        let i = here().or_else(|| last.get_value().and_then(|k| page.with_untracked(|p| p.index(k))));
        let mut key = None;
        run(&mut |p| {
            let (step, k) = p.insert(i, raw.clone());
            key = Some(k);
            Some(step)
        });
        // Ảnh kế tiếp nằm ngay sau ảnh này.
        last.set_value(key);
        save();
    };
    let first = move |_: ()| {
        run(&mut |p| {
            let key = p.rows.iter().find(|r| r.line.can_type()).map(|r| r.key);
            Some(key.map_or_else(|| p.end(), |k| Step::Go(k, 0, 0)))
        });
    };
    Effect::new(move |_| on_ready.call(DocHandle { tool: On::from(tool), insert: On::from(insert), first: On::from(first) }));

    // ---- Bấm chuột
    let press = move |e: ev::MouseEvent, key: u32| {
        if selecting() {
            return;
        }
        let row = e.current_target().and_then(|t| t.dyn_into::<web_sys::Element>().ok());
        let hit = caret_at(e.client_x(), e.client_y()).and_then(|(node, o)| {
            let run = node.parent_element().filter(|_| node.node_type() == 3)?.closest("[data-at]").ok()??;
            let start = run.get_attribute("data-at")?.parse::<usize>().ok()?;
            row.is_some_and(|r| r.contains(Some(&run))).then_some((start, o))
        });
        if e.ctrl_key() || e.meta_key() {
            let body = page.with_untracked(|p| p.index(key).map(|i| p.rows[i].line.body.clone())).unwrap_or_default();
            if let Some(link) = hit.and_then(|(start, _)| runs(&body).into_iter().find(|r| r.at == start && r.look == Look::Link)) {
                on_open.call(DocLink { label: link.text, kind: "LINK".into(), target: link.href });
                return;
            }
        }
        still.set_value(true);
        let a = hit.map_or(END, |(start, o)| start + o);
        go(Step::Go(key, a, a));
    };
    let rest = move |e: ev::MouseEvent| {
        let on = event_target::<web_sys::Element>(&e);
        let busy = on.closest(r#"button, a, textarea, [data-line], [data-last="no"]"#).is_ok_and(|x| x.is_some());
        // Dòng vừa được bấm đã đổi thành ô gõ, nên chỗ bấm không còn trên trang nữa: việc đó xong rồi.
        if on.is_connected() && !busy && !selecting() {
            to_end();
        }
    };
    let take = move |files: Vec<web_sys::File>, e: &ev::Event| {
        if on_files.is_set() && !files.is_empty() {
            e.prevent_default();
            on_files.call(files);
        }
    };
    let on_paste = move |e: ev::ClipboardEvent| take(pasted(&e), &e);
    let on_drop = move |e: ev::DragEvent| take(files_in(e.data_transfer().and_then(|d| d.files())), &e);
    let on_over = |e: ev::DragEvent| e.prevent_default();

    // ---- Gõ
    let typed = move |key: u32, el: &HtmlTextAreaElement, composing: bool| {
        let Some(i) = page.with_untracked(|p| p.index(key)) else { return };
        let (value, a) = (el.value(), dom::caret(el).0);
        let step = page.try_update(|p| {
            // Bộ gõ đang ghép chữ thì không được đụng vào ô, nếu không chữ đang ghép sẽ hỏng.
            if composing {
                p.compose(i, &value);
                return None;
            }
            p.typed(i, &value, a)
        });
        if let Some(step) = step.flatten() {
            go(step);
        }
        save_soon();
    };
    // Bàn phím điện thoại và vài bộ gõ không báo phím Enter, Backspace qua `keydown`, chỉ báo ở đây.
    let before = move |e: ev::InputEvent| {
        let Some(i) = here().filter(|_| !e.is_composing()) else { return };
        let (a, b) = dom::caret(&event_target::<HtmlTextAreaElement>(&e));
        let done = match e.input_type().as_str() {
            "insertLineBreak" | "insertParagraph" if !shift.get_value() => run(&mut |p| Some(p.enter(i, a, b))),
            "deleteContentBackward" if a == 0 && b == 0 => run(&mut |p| p.back(i)),
            _ => false,
        };
        if done {
            e.prevent_default();
        }
    };
    let on_key = move |e: ev::KeyboardEvent| {
        shift.set_value(e.shift_key());
        let Some(i) = here().filter(|_| !e.is_composing() && e.key_code() != 229) else { return };
        let el = event_target::<HtmlTextAreaElement>(&e);
        let (a, b) = dom::caret(&el);
        let key = e.key();
        let n = page.with_untracked(|p| len16(&p.rows[i].line.body));
        let done = match key.as_str() {
            "Escape" => {
                e.stop_propagation();
                if on_escape.is_set() {
                    on_escape.call(e);
                } else {
                    let _ = el.blur();
                }
                return;
            }
            "b" | "B" | "i" | "I" if e.ctrl_key() || e.meta_key() => {
                wrap(if key.eq_ignore_ascii_case("b") { "**" } else { "*" });
                true
            }
            "Enter" if !e.shift_key() => run(&mut |p| Some(p.enter(i, a, b))),
            "Tab" => run(&mut |p| p.indent(i, e.shift_key(), a, b)),
            "Backspace" if a == 0 && b == 0 => run(&mut |p| p.back(i)),
            "Delete" if a == n && b == n => run(&mut |p| p.delete(i)),
            _ if e.shift_key() || a != b => false,
            _ => {
                let one = el.offset_height() < 40;
                let near = |d| page.with_untracked(|p| p.near(i, d));
                let to = match key.as_str() {
                    "ArrowUp" if one || a == 0 => near(-1).map(|k| (k, a)),
                    "ArrowDown" if one || a == n => near(1).map(|k| (k, if one { a } else { 0 })),
                    "ArrowLeft" if a == 0 => near(-1).map(|k| (k, END)),
                    "ArrowRight" if a == n => near(1).map(|k| (k, 0)),
                    _ => None,
                };
                if let Some((k, a)) = to {
                    go(Step::Go(k, a, a));
                }
                to.is_some()
            }
        };
        if done {
            e.prevent_default();
        }
    };
    let leave = move |key: u32| {
        // Ô cũng mất bàn phím khi con trỏ vừa được đưa sang dòng khác, hoặc khi cả trang vừa đóng (và đã lưu xong).
        if at.try_get_untracked().flatten() != Some(key) {
            return;
        }
        last.set_value(Some(key));
        page.update(|p| {
            if let Some(i) = p.index(key) {
                p.leave(i);
            }
        });
        at.set(None);
        save();
    };
    let editor = move |key: u32, b: Signal<Block>| {
        let el = NodeRef::<html::Textarea>::new();
        let body = Memo::new(move |_| b.with(|b| b.body.clone()));
        Effect::new(move |_| {
            let (Some(el), body) = (el.get(), body.get()) else { return };
            let own: HtmlTextAreaElement = el;
            if let Some((_, a, z)) = want.get_value().filter(|w| w.0 == key) {
                want.set_value(None);
                place(&own, &body, a, z);
            } else if own.value() != body {
                // Chữ đổi từ nơi khác: giữ con trỏ ở chỗ cũ.
                let (a, z) = dom::caret(&own);
                own.set_value(&body);
                let _ = own.set_selection_range(a as u32, z as u32);
            }
            area.set_value(Some(own));
        });
        let hint = calc(move || if page.with(|p| p.rows.len() == 1 && p.rows[0].line.kind == LineKind::Text) { hint.get() } else { String::new() });
        let on_input = move |e: ev::Event| {
            let composing = e.dyn_ref::<ev::InputEvent>().is_some_and(|e| e.is_composing());
            typed(key, &event_target(&e), composing);
        };
        let composed = move |e: ev::CompositionEvent| typed(key, &event_target(&e), false);
        view! {
            <textarea aria-label=t!("Dòng đang gõ") rows="1" placeholder=at!(hint) spellcheck="false" node_ref=el on:beforeinput=before on:input=on_input on:compositionend=composed on:keydown=on_key on:focusout=move |_| leave(key) style="position: absolute; inset: 0; display: block; width: 100%; height: 100%; box-sizing: border-box; margin: 0; padding: 0; border: 0; border-radius: 4px; outline: 0; resize: none; overflow: hidden; background: transparent; caret-color: var(--blue); color: inherit; font: inherit; white-space: pre-wrap; overflow-wrap: anywhere" />
        }
    };

    let touch = kit::screen::Frame::here().touch;
    let has_tools = on_alarm.is_set() || on_remove.is_set();
    let on_tool = move |e: ev::MouseEvent, key: u32, alarm: bool| {
        let Some(button) = e.current_target().and_then(|t| t.dyn_into::<web_sys::HtmlElement>().ok()) else { return };
        let bottom = button.closest("[data-line]").ok().flatten().map_or(0.0, |row| row.get_bounding_client_rect().bottom());
        // Rời ô đang gõ, để mọi chữ đã được gửi lưu trước khi nút làm việc của nó.
        dom::focus(&button);
        save();
        let blank = page.with_untracked(|p| p.index(key).filter(|i| p.sub(key).is_none() && p.rows[*i].line.body.trim().is_empty()));
        match blank {
            Some(i) => {
                page.update(|p| p.remove(i));
                save();
            }
            None => act(key, if alarm { Ask::Alarm(bottom) } else { Ask::Remove }),
        }
    };

    let blocks = Memo::new(move |_| page.with(blocks_of));
    let empty = calc(move || blocks.with(Vec::is_empty));
    let has_hint = empty;
    let has_starters = calc(move || empty.get() && starters.get());
    let start = move |_: ev::MouseEvent| to_end();
    let starts = [("#", t!("Tiêu đề"), "head"), ("-", t!("Danh sách"), "list"), ("[]", t!("Ô tick"), "todo")];
    view! {
        <div>
            <div data-md on:click=rest on:paste=on_paste on:dragover=on_over on:drop=on_drop style="flex: 1; width: 100%; box-sizing: border-box; display: flex; flex-direction: column; font-size: 16px; line-height: 1.5; font-weight: 600; color: var(--ink); cursor: text; user-select: text; -webkit-user-select: text">
                <Each list=blocks key=|_, b| b.key let:b>
                    {
                    let key = b.with_untracked(|b| b.key);
                    let index = move || page.with_untracked(|p| p.index(key));
                    let edit = calc(move || at.get() == Some(key));
                    let show = calc(move || !edit.get());
                    let line_runs = Memo::new(move |_| b.with(|b| if b.line { runs(&b.body) } else { vec![] }));
                    let tick = move |_: ev::MouseEvent| {
                        if let Some(i) = index() {
                            page.update(|p| p.tick(i));
                            save();
                        }
                    };
                    let big = calc(move || viewing.get() == Some(key));
                    let aria = calc(move || t!("Xem ảnh {}", b.with(|b| b.body.clone())));
                    let ratio = RwSignal::new(1.0);
                    let tall = calc(move || {
                        let (max, height) = (pic_max.get(), pic_height.get());
                        if max > 0.0 {
                            format!("{max}px")
                        } else if !height.is_empty() && height.bytes().all(|b| b.is_ascii_digit()) {
                            format!("{height}px")
                        } else {
                            height
                        }
                    });
                    let wide = calc(move || match (pic_max.get(), ratio.get()) {
                        (0.0, _) => "min(100%, 420px)".to_owned(),
                        (max, r) if r < 1.2 => format!("min(100%, {}px)", (max * r).round()),
                        _ => "100%".into(),
                    });
                    let enlarge = move |_: ev::MouseEvent| {
                        at.set(None);
                        viewing.set(Some(key));
                    };
                    let remove = move |_: ev::MouseEvent| {
                        if let Some(i) = index() {
                            page.update(|p| p.remove(i));
                            go(Step::Close);
                            save();
                        }
                    };
                    // Trang chỉ để đọc thì trong khung xem ảnh không có nút bỏ.
                    let bin = if on_text.is_set() { On::from(remove) } else { On::default() };
                    let open = move |_: ev::MouseEvent| {
                        let (label, kind, target) = b.with_untracked(|b| (b.body.clone(), b.kind.clone(), b.src.clone()));
                        on_open.call(DocLink { label, kind, target });
                    };
                    let ghost = calc(move || b.with(|b| format!("{}\u{200b}", b.body)));
                    let alarm = Memo::new(move |_| b.with(|b| alarms.with(|all| all.iter().find(|a| a.id == b.sub).cloned())).unwrap_or_default());
                    let tools = calc(move || has_tools && b.with(|b| b.todo));
                    let can_alarm = calc(move || b.with(|b| !b.done && !b.body.trim().is_empty()));
                    view! {
                    <div data-last=at!(b.last)>
                        <Show when=yes!(b.line)>
                            <div data-line style=css!("display: flex; align-items: flex-start; gap: 10px; {}", b.frame)>
                                <Show when=yes!(b.dot)>
                                    <span aria-hidden="true" style="flex: none; width: 7px; height: 7px; margin: 9px 3px 0 5px; border-radius: 50%; background: #2560f0" />
                                </Show>
                                <Show when=yes!(b.num)>
                                    <span style="flex: none; min-width: 15px; font-weight: 800; color: var(--blue)">
                                        <span>{txt!(b.num)}</span>
                                    </span>
                                </Show>
                                <Show when=yes!(b.todo)>
                                    <span style="flex: none; margin-top: 1px">
                                        <TaskCheck priority="none" done=sig!(b.done) size=22.0 on_press=tick />
                                    </span>
                                </Show>
                                <div style=css!("position: relative; flex: 1; min-width: 0; {}", b.look)>
                                    <Show when=yes!(show)>
                                        <div on:click=move |e| press(e, key) style="min-height: 1lh; cursor: text; white-space: pre-wrap; overflow-wrap: anywhere">
                                            <Each list=line_runs key=|i, _| i let:r>
                                                <span data-at=at!(r.at) style=move || format!("display: inline; {}", r.with(look_of))>
                                                    <span>{txt!(r.text)}</span>
                                                </span>
                                            </Each>
                                        </div>
                                    </Show>
                                    <Show when=yes!(edit)>
                                        <div aria-hidden="true" style="visibility: hidden; white-space: pre-wrap; overflow-wrap: anywhere">
                                            <span>{txt!(ghost)}</span>
                                        </div>
                                        {editor(key, b)}
                                    </Show>
                                </div>
                                <Show when=yes!(tools)>
                                    <SubTools time=sig!(alarm.label) rings=sig!(alarm.rings) open=can_alarm touch=touch editing=edit on_alarm=move |e| on_tool(e, key, true) on_remove={move |e| on_tool(e, key, false)} {..} style="flex: none" />
                                </Show>
                            </div>
                        </Show>
                        <Show when=yes!(b.pic)>
                            <figure style=css!("position: relative; width: {}; margin: 10px 0 8px", wide)>
                                <button type="button" data-pic on:click=enlarge aria-label=at!(aria) aria-haspopup="dialog" style="display: block; width: 100%; box-sizing: border-box; padding: 0; overflow: hidden; border: 3px solid var(--line); border-radius: 18px; background: var(--soft); cursor: zoom-in">
                                    <Photo src=sig!(b.src) label=sig!(b.body) height=tall on_ratio=move |r| ratio.set(r) />
                                </button>
                                <Show when=yes!(big)>
                                    <PhotoViewer src=sig!(b.src) label=sig!(b.body) on_close=move |()| viewing.set(None) on_remove=bin />
                                </Show>
                                <figcaption style="margin-top: 5px; font-size: 14px; line-height: 1.3; font-weight: 700; color: var(--ink-3)">
                                    <span>{txt!(b.body)}</span>
                                </figcaption>
                            </figure>
                        </Show>
                        <Show when=yes!(b.file)>
                            <div style="margin: 6px 0">
                                <DocFile label=sig!(b.body) kind=sig!(b.kind) on_open=open on_remove=remove />
                            </div>
                        </Show>
                    </div>
                    }}
                </Each>
                <Show when=yes!(has_hint)>
                    <div data-line on:click=start style="padding: 2px 0; cursor: text; color: var(--ink-3)">
                        <span>{txt!(hint)}</span>
                    </div>
                </Show>
                <Show when=yes!(has_starters)>
                    <div style="display: flex; flex-direction: column; align-items: flex-start; gap: 2px; margin-top: 12px">
                        {starts.map(|(sign, label, what)| view! {
                            <button type="button" on:click=move |_| tool(what) style="height: 40px; padding: 0 12px 0 0; border: 0; border-radius: 12px; background: transparent; display: flex; align-items: center; gap: 12px; color: var(--ink-2); font: 700 15px/1.2 Nunito, sans-serif; cursor: pointer">
                                <span style="min-width: 34px; height: 30px; box-sizing: border-box; background: var(--paper); border: 2px solid var(--line); border-bottom: 4px solid var(--line); border-radius: 9px; display: flex; align-items: center; justify-content: center; color: var(--blue); font: 800 14px/1 ui-monospace, Consolas, monospace">
                                    <span>{sign}</span>
                                </span>
                                <span>{label}</span>
                            </button>
                        }).into_view()}
                    </div>
                </Show>
                <div style=css!("flex: 1; min-height: {}px", tail) />
            </div>
        </div>
    }
}
