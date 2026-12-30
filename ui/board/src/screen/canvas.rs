//! Mặt vẽ: các món, mũi tên, và những thứ đang vẽ dở. Mỗi món tự theo dõi bản ghi của mình, nên kéo một
//! món chỉ vẽ lại món đó và các mũi tên nối vào nó.
//!
//! Trong một closure vẽ, đọc `Memo` gốc trước rồi mới đọc `Memo` tính từ nó. Đọc ngược lại thì lần đổi nào chỉ chạm
//! tới cái gốc sẽ không vẽ lại: thư viện đã tính xong cái gốc trong lúc kiểm cái kia, rồi coi như không có gì mới.

use ::parts::{Photo, real_size};
use super::bars::{Bars, PhoneBars};
use super::bench::{Bench, focus_when_shown};
use super::palm;
use super::scene::One;
use super::state::{Sketch, Tool};
use crate::dom::on_resize;
use crate::prelude::*;
use blitz_core::{Crop, Form, stamp};
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;

/// Đọc một điều từ một món. Món vừa bị xóa thì giữ bản cuối tới khi nó rời màn hình.
fn of<T: Default + Send + Sync + 'static>(t: Memo<Option<One>>, f: impl Fn(&Thing) -> T + Send + Sync + 'static) -> Signal<T> {
    calc(move || t.with(|t| t.as_ref().map(|t| f(t)).unwrap_or_default()))
}

fn watched(b: Bench, id: Id) -> Memo<Option<One>> {
    Memo::new(move |old: Option<&Option<One>>| b.see(&id).or_else(|| old.cloned().flatten()))
}

#[component]
pub fn CanvasView() -> impl IntoView {
    let b = Bench::here();
    measure(b);
    if b.touch {
        palm::guard(b);
        // Đang gõ vào một món, hoặc bàn phím vừa lên: đưa món đó vào chỗ đọc được. Tablet nằm ngang đủ rộng nên giữ độ phóng.
        Effect::new(move |was: Option<bool>| {
            let id = b.write.get();
            b.size.track();
            if !id.is_empty() {
                if b.phone { b.readable(&id) } else { b.show(&id) }
            } else if was == Some(true) {
                // Gõ xong thì khay và thanh của món trở lại. Đợi bàn phím xuống rồi mới xem món có bị chúng che không.
                b.later("show", 340, move || {
                    if let Some(id) = b.peek_sel().filter(|_| b.write.with_untracked(String::is_empty)) {
                        b.show(&id);
                    }
                });
            }
            !id.is_empty()
        });
    }
    // Đang chọn thêm mà cầm công cụ khác, gõ chữ hay bỏ chọn thì thôi chọn thêm.
    Effect::new(move |_| {
        let busy = !b.write.with(String::is_empty) || b.tool.get() != Tool::Select || b.picked.with(Vec::is_empty);
        if busy && b.adding.get() {
            b.adding.set(false);
        }
    });
    let wires = Memo::new(move |_| b.all().iter().filter(|t| t.is_link()).map(|t| t.id.clone()).collect::<Vec<_>>());
    let items = Memo::new(move |_| b.all().iter().filter(|t| !t.is_link()).map(|t| t.id.clone()).collect::<Vec<_>>());
    // Món đang gõ bị xóa ở máy khác thì thôi gõ.
    Effect::new(move |_| {
        if b.write.with(|w| !w.is_empty() && items.with(|all| !all.contains(w))) {
            b.write.set(Id::new());
        }
    });
    // Thả chuột phải ở ngoài mặt vẽ sau khi dời thì trình duyệt cũng đòi mở menu của nó.
    let live = [
        window_event_listener(ev::pointerup, move |e| {
            // Bàn tay nhấc lên giữa lúc bút đang vẽ thì nét của bút chưa xong.
            if !palm::is_palm(e.pointer_id()) {
                b.rest();
            }
        }),
        window_event_listener(ev::contextmenu, move |e| {
            if b.moved.get_value() {
                e.prevent_default();
            }
        }),
    ];
    on_cleanup(move || live.into_iter().for_each(WindowListenerHandle::remove));
    let busy = Memo::new(move |_| b.panning.get() || b.lifted.with(Option::is_some));
    // Tay không cầm gì, nên giữ Alt mà kéo một món là kéo ra bản sao của nó.
    let free = calc(move || !b.touch && !b.hand.get() && b.tool.get() == Tool::Select);
    let ground = move || {
        let c = b.camera.get();
        // Thu nhỏ thì chấm thưa bớt chứ không dày đặc.
        let mut cell = 26.0 * c.zoom / 100.0;
        while cell < 16.0 {
            cell *= 2.0;
        }
        let cursor = match b.tool.get() {
            _ if b.hand.get() => "grab",
            Tool::Select => "default",
            Tool::Text => "text",
            // Sticker đang cầm đi theo chuột, nên nó là con trỏ.
            Tool::Stamp if b.aim.with(Option::is_some) => "none",
            _ => "crosshair",
        };
        format!("flex: 1; min-height: 0; position: relative; overflow: hidden; touch-action: none; background-color: var(--page); background-image: radial-gradient(var(--dot) 1.5px, transparent 1.6px); background-size: {cell}px {cell}px; background-position: {}px {}px; cursor: {cursor}", c.pan.x, c.pan.y)
    };
    let world = move || {
        let c = b.camera.get();
        format!("position: absolute; left: 0; top: 0; width: 1092px; height: 836px; transform-origin: 0 0; transform: translate({}px, {}px) scale({})", c.pan.x, c.pan.y, c.zoom / 100.0)
    };
    let draft = move || {
        let (d, ink, thick, fade) = match b.sketch.get() {
            Sketch::Ink { d, ink, thick, fade } => (d, ink, thick, fade),
            _ => (String::new(), INK.to_owned(), 3.5, 1.0),
        };
        view! {
            <svg aria-hidden="true" width="1" height="1" style=format!("position: absolute; left: 0; top: 0; z-index: 3; overflow: visible; pointer-events: none; fill: none; stroke: {}; stroke-width: {thick}; opacity: {fade}; stroke-linecap: round; stroke-linejoin: round", pen(&ink))>
                <path d=d></path>
            </svg>
        }
    };
    view! {
        <style>"[data-busy=\"true\"],[data-busy=\"true\"] *{cursor:grabbing!important}html[data-alt] [data-free=\"true\"] [data-item]{cursor:copy!important}[data-item] textarea{text-align:inherit}"</style>
        <div node_ref=b.view data-free=at!(free) data-busy=move || busy.get().to_string() on:pointerdown=move |e| b.down(e) on:pointermove=move |e| b.hover(&e) on:pointerleave=move |_| b.unhover() on:click=move |e| b.tap(e) on:dblclick=move |e| b.twice(e) on:dragover=move |e: ev::DragEvent| e.prevent_default() on:drop=move |e| b.dropped(e) on:contextmenu=move |e| b.right_click(e) style=ground>
            <div node_ref=b.world style=world>
                <For each=move || wires.get() key=|id| id.clone() let:id>
                    <WireView id=id />
                </For>
                <DraftWire />
                <For each=move || items.get() key=|id| id.clone() let:id>
                    <ItemView id=id />
                </For>
                <Uncut />
                <WetInk />
                {draft}
                <HookHint />
                <Guides />
            </div>
            <Bars />
            <Show when=move || b.phone>
                <PhoneBars />
            </Show>
            <super::tray::Tray />
            <super::side::OpenCard />
            <super::tray::Ghost />
            <super::stamps::HeldStamp />
            <Show when=move || !b.touch>
                <div data-key-guide style="position: absolute; top: 14px; right: 14px; bottom: 112px; z-index: 8; overflow: hidden; pointer-events: none">
                    {move || {
                        // Mặt vẽ hẹp thì chỉ còn nhóm của món đang chọn.
                        let shown = if b.tight(620.0) { 1..2 } else { 1..3 };
                        view! { <KeyGuide groups=super::keys::key_guide()[shown].to_vec() /> }
                    }}
                </div>
            </Show>
        </div>
    }
}

/// Theo dõi cỡ của mặt vẽ, và nghe bánh lăn. Bánh lăn phải tự gắn, vì trình duyệt chỉ cho chặn cuộn trang khi khai rõ.
fn measure(b: Bench) {
    on_resize(b.view, move |w, h| {
        b.measured(w, h);
        if let (Some(root), Some(view)) = (b.root.try_get_untracked().flatten(), b.view.try_get_untracked().flatten()) {
            b.span.set((root.get_bounding_client_rect().right() - view.get_bounding_client_rect().left()).round());
        }
    });
    Effect::new(move |_| {
        let Some(view) = b.view.get() else { return };
        let wheel = Closure::<dyn Fn(web_sys::WheelEvent)>::new(move |e| b.wheel(e));
        let how = web_sys::AddEventListenerOptions::new();
        how.set_passive(false);
        let _ = view.add_event_listener_with_callback_and_add_event_listener_options("wheel", wheel.as_ref().unchecked_ref(), &how);
        wheel.forget();
    });
}

// ---- Mũi tên

/// `thick` là độ dày trên màn hình: mũi tên đang chọn dày hơn bản ghi một chút.
fn wire_look(w: &Wire, id: &str, t: &Thing, ink: &str, thick: f64) -> impl IntoView + use<> {
    let (d, head, nib) = (w.d.clone(), w.head.clone(), w.nib.clone());
    let dash = dashes(&t.line, thick);
    view! {
        <svg aria-hidden="true" width="1" height="1" style=format!("position: absolute; left: 0; top: 0; z-index: 1; overflow: visible; pointer-events: none; fill: none; stroke: {ink}; stroke-width: {thick}; stroke-linecap: round; stroke-linejoin: round")>
            <path data-item=id.to_owned() d=d.clone() style="stroke: transparent; stroke-width: 20; pointer-events: stroke; cursor: pointer"></path>
            <path d=d style=format!("stroke-dasharray: {dash}")></path>
            <path d=nib></path>
            <path d=head style=format!("fill: {ink}; stroke-width: 1")></path>
        </svg>
    }
}

#[component]
fn WireView(id: Id) -> impl IntoView {
    let b = Bench::here();
    let t = watched(b, id.clone());
    let own = id.clone();
    let on = Memo::new(move |_| b.picked.with(|p| p.contains(&own)));
    let path = Memo::new(move |_| t.with(|t| t.as_ref().and_then(|t| b.wire(t))));
    let ink = Memo::new(move |_| if on.get() { "var(--blue)".to_owned() } else { of(t, |t| pen(&t.ink_or(WIRE_INK)).to_owned()).get() });
    move || {
        let t = t.get()?;
        let thick = t.thick() + if on.get() { 2.0 } else { 0.0 };
        path.with(|w| w.as_ref().map(|w| wire_look(w, &id, &t, &ink.get(), thick)))
    }
}

/// Mũi tên đang kéo ra.
#[component]
fn DraftWire() -> impl IntoView {
    let b = Bench::here();
    move || {
        let Sketch::Wire(link) = b.sketch.get() else { return None };
        b.wire(&link).map(|w| wire_look(&w, "draft", &link, pen(&link.ink_or(WIRE_INK)), link.thick()))
    }
}

/// Các nét của lượt viết này, chưa thành món. Chúng nằm chung một lớp nhẹ, nên thêm một nét không động tới món nào khác.
#[component]
fn WetInk() -> impl IntoView {
    let b = Bench::here();
    view! {
        <svg aria-hidden="true" width="1" height="1" style="position: absolute; left: 0; top: 0; z-index: 3; overflow: visible; pointer-events: none; fill: none; stroke-linecap: round; stroke-linejoin: round">
            <For each=move || b.wet.get() key=|t| t.id.clone() let:t>
                <path d=t.path.clone() transform=format!("translate({} {})", t.x, t.y) style=format!("stroke: {}; stroke-width: {}; opacity: {}", pen(&t.ink_or(INK)), t.thick(), t.fade())></path>
            </For>
        </svg>
    }
}

/// Thứ mà đầu mũi tên sẽ bám vào thì sáng viền lên, kèm những chỗ hút vào và chỗ sẽ bám. Nét to như nhau ở mọi mức phóng.
#[component]
fn HookHint() -> impl IntoView {
    let b = Bench::here();
    move || {
        let hook = b.hook.get()?;
        let one = 100.0 / b.camera.get().zoom;
        let dot = |p: Spot, r: f64, fill: &'static str, edge: &'static str| view! { <circle cx=p.x cy=p.y r=r * one fill=fill stroke=edge stroke-width=2.0 * one></circle> };
        let dots = hook.dots.iter().map(|p| dot(*p, 4.5, "var(--paper)", "var(--blue)")).collect_view();
        let at = hook.p.map(|p| dot(p, 7.0, "var(--blue)", "var(--paper)"));
        Some(view! {
            <svg aria-hidden="true" width="1" height="1" style="position: absolute; left: 0; top: 0; z-index: 3; overflow: visible; pointer-events: none">
                <path d=hook.edge.clone() style=format!("fill: none; stroke: #4cc3ff; stroke-width: {}; stroke-linejoin: round; opacity: .9", 4.0 * one)></path>
                {dots}
                {at}
            </svg>
        })
    }
}

/// Đường canh khi món đang kéo thẳng hàng với món khác, và hai vạch đo khi các món cách đều nhau. Nét mảnh như nhau ở mọi
/// mức phóng.
#[component]
fn Guides() -> impl IntoView {
    let b = Bench::here();
    move || {
        let one = 100.0 / b.camera.get().zoom;
        b.guides.with(|all| {
            (!all.is_empty()).then(|| {
                let lines = all.iter().map(|g| {
                    let (dx, dy) = if g.from.y == g.to.y { (0.0, 5.0 * one) } else { (5.0 * one, 0.0) };
                    // Vạch đo khoảng cách có một gạch ngang ở mỗi đầu.
                    let ends = [g.from, g.to].into_iter().filter(|_| g.gap).map(|p| format!("M{} {}L{} {}", p.x - dx, p.y - dy, p.x + dx, p.y + dy)).collect::<String>();
                    view! { <path d=format!("M{} {}L{} {}{ends}", g.from.x, g.from.y, g.to.x, g.to.y)></path> }
                });
                view! {
                    <svg aria-hidden="true" width="1" height="1" style=format!("position: absolute; left: 0; top: 0; z-index: 3; overflow: visible; pointer-events: none; fill: none; stroke: var(--red); stroke-width: {}", 1.5 * one)>
                        {lines.collect_view()}
                    </svg>
                }
            })
        })
    }
}

// ---- Một món

#[component]
fn ItemView(id: Id) -> impl IntoView {
    let b = Bench::here();
    let t = watched(b, id.clone());
    let what = Memo::new(move |_| of(t, |t| Some(t.what())).get().unwrap_or(What::Box));
    let (one, all, writer) = (id.clone(), id.clone(), id.clone());
    let on = Memo::new(move |_| b.picked.with(|p| p.len() == 1 && p[0] == one));
    let many = Memo::new(move |_| b.picked.with(|p| p.len() > 1 && p.contains(&all)));
    let writing = Memo::new(move |_| b.write.with(|w| *w == writer));
    let look = move || {
        let (x, y, (w, h), turn) = t.with(|t| t.as_ref().map(|t| (t.x, t.y, t.size(), t.turn())).unwrap_or_default());
        let what = what.get();
        let cursor = if b.tool.get() == Tool::Select && !b.hand.get() { "grab" } else { "inherit" };
        let through = if what == What::Path { "; pointer-events: none" } else { "" };
        let z = match what {
            What::Frame => 0,
            // Đang gõ hay đang cắt thì phải thấy trọn. Chỉ chọn thôi thì giữ đúng lớp, để đưa lên hay đưa xuống là thấy ngay.
            _ if writing.get() || (on.get() && b.in_crop().is_some()) => 2,
            _ => 1,
        };
        let rim = match what {
            _ if !many.get() => String::new(),
            What::Dot => rim("50%"),
            What::Note => rim("6px"),
            What::Box if of(t, |t| t.raw).get() => rim("0"),
            _ => rim("18px"),
        };
        let turned = if turn == 0.0 { String::new() } else { format!("; transform: rotate({turn}deg)") };
        let own = of(t, |t| t.own_css()).get();
        format!("{own}position: absolute; left: {x}px; top: {y}px; width: {w}px; height: {h}px; cursor: {cursor}{through}; z-index: {z}{rim}{turned}")
    };
    let hue = of(t, |t| t.hue_word());
    let key = StoredValue::new(id.clone());
    let body = move || {
        let id = key.get_value();
        match what.get() {
            What::Note | What::Box | What::Frame | What::Text if writing.get() => write_view(b, t, what.get_untracked(), id).into_any(),
            What::Note => {
                // Đang mở bảng xuất file thì tờ giấy đứng như lúc không chọn, vì file chép từ đây.
                let tilt = calc(move || if (on.get() || many.get()) && b.export.with(Option::is_none) { 0.0 } else { of(t, |t| t.tilt).get() });
                // Có tên nơi để thì tờ giấy có ô tick, mà ghi chú thì không có chuyện xong.
                let place = of(t, |t| t.task.as_ref().filter(|t| t.form == Form::Todo).map(|t| t.place.clone()).unwrap_or_default());
                view! { <Sticky text=of(t, |t| t.words()) hue=hue tilt=tilt width=of(t, |t| t.size().0) height=of(t, |t| t.size().1) fixed=of(t, |t| t.fixed) place=place done=done_of(t) on_tick=move |_| b.tick(&id) {..} style=paper_font(t) /> }.into_any()
            }
            What::Box => view! { <FlowBox text=of(t, |t| t.words()) hue=hue shape=of(t, |t| t.shape()) width=of(t, |t| t.size().0) height=of(t, |t| t.size().1) skin=of(t, |t| Skin::read(t)) /> }.into_any(),
            What::Stamp => {
                let fresh = Memo::new(move |_| b.dabbed.with(|d| key.with_value(|id| d == id)));
                view! { <super::stamps::Placed look=of(t, |t| stamp::known(&t.look).look) size=of(t, |t| t.size().0) fresh=fresh /> }.into_any()
            }
            What::Frame => view! { <MoodFrame title=of(t, |t| t.words()) hue=hue height=of(t, |t| t.size().1) /> }.into_any(),
            What::Card => {
                let linked = move |f: fn(&Linked) -> String| of(t, move |t| t.task.as_ref().map(f).unwrap_or_default());
                let face = b.app.memo(move |d, clock| {
                    let task = t.with(|t| t.as_ref().and_then(|t| t.task.as_ref()).and_then(|k| d.tasks.get(&k.id)));
                    task.map(|t| CardFace::read(d, clock, t)).unwrap_or_default()
                });
                let priority = of(t, |t| t.task.as_ref().map_or("none", |t| t.priority.as_str()));
                let form = of(t, |t| t.task.as_ref().map(|t| t.form).unwrap_or_default());
                let paper = of(t, |t| t.task.as_ref().map_or("", |t| t.hue.as_str()));
                view! { <LinkedTask form=form hue=paper icon=linked(|t| t.icon.clone()) title=linked(|t| t.title.clone()) folder=linked(|t| t.place.clone()) priority=priority done=done_of(t) when=sig!(face.when) rings=sig!(face.rings) due=sig!(face.due) near=sig!(face.near) steps=sig!(face.steps) tags=sig!(face.tags) on_tick=move |_| b.tick(&id) /> }.into_any()
            }
            What::Pic => view! { <Picture t=t /> }.into_any(),
            What::Dot => view! { <div style=move || format!("width: 44px; height: 44px; box-sizing: border-box; background: {}; border: 3px solid var(--paper); border-radius: 50%; box-shadow: 0 3px 0 #5fdd9d", of(t, |t| t.ink_or("var(--dot)")).get())></div> }.into_any(),
            What::Text => {
                let words = of(t, |t| if t.text.is_empty() { t!("Gõ chữ").to_owned() } else { t.text.clone() });
                view! { <div style=move || format!("white-space: pre-wrap; overflow-wrap: anywhere; {}", written(t))><span>{txt!(words)}</span></div> }.into_any()
            }
            What::Path => {
                // Nét ngang hay dọc hẳn thì có một cạnh bằng 0, mà khối SVG có cạnh bằng 0 thì trình duyệt không vẽ gì trong đó.
                let (w, h, d) = (of(t, |t| t.w.max(1.0)), of(t, |t| t.h.max(1.0)), of(t, |t| t.path.clone()));
                let look = of(t, |t| format!("display: block; overflow: visible; fill: none; stroke: {}; stroke-width: {}; opacity: {}; stroke-linecap: round; stroke-linejoin: round", pen(&t.ink_or(INK)), t.thick(), t.fade()));
                view! {
                    <svg aria-hidden="true" width=at!(w) height=at!(h) style=move || look.get()>
                        <path d=at!(d) style="stroke: transparent; stroke-width: 20; pointer-events: stroke; cursor: grab"></path>
                        <path d=at!(d)></path>
                    </svg>
                }
                .into_any()
            }
            // Mũi tên có danh sách riêng, vẽ bằng `WireView`.
            What::Link => ().into_any(),
        }
    };
    view! { <div data-item=id data-hue=at!(hue) style=look>{body}</div> }
}

fn rim(round: &str) -> String {
    format!("; outline: 3px solid var(--blue); outline-offset: 3px; border-radius: {round}")
}

fn done_of(t: Memo<Option<One>>) -> Signal<bool> {
    of(t, |t| t.task.as_ref().is_some_and(|t| t.done))
}

fn written(t: Memo<Option<One>>) -> String {
    t.with(|t| t.as_ref().map(|t| type_look(t)).unwrap_or_default())
}

/// Kiểu chữ của một món chữ.
pub fn type_look(t: &Thing) -> String {
    let ink = if t.hue.is_some() { "var(--hink)".to_owned() } else { pen(&t.ink_or(INK)).to_owned() };
    format!("{}; text-align: {}; color: {ink}", Font::of(t).look(t.item.size), aligned(t))
}

/// Phông và cách canh chữ của tờ giấy. Phông chỉ có một độ đậm thì để nguyên, không cho trình duyệt tự tô đậm thêm.
fn paper_font(t: Memo<Option<One>>) -> impl Fn() -> String + Clone + Send + Sync + 'static {
    let look = of(t, |t| format!("font-family: {}; font-synthesis: none; text-align: {}", Font::of(t).css, aligned(t)));
    move || look.get()
}

/// Món đang được gõ. Chữ trong ô là của riêng ô này tới khi gõ xong: bản ghi về giữa chừng không đè lên, và bộ gõ
/// tiếng Việt không bị ngắt.
fn write_view(b: Bench, t: Memo<Option<One>>, what: What, id: Id) -> impl IntoView {
    b.words.set(b.peek(&id).map(|t| t.words()).unwrap_or_default());
    let (text, on_text, on_blur) = (b.words, b.on_words, b.on_leave);
    let hue = of(t, |t| t.hue_word());
    let height = of(t, |t| t.size().1);
    let (area, line) = (NodeRef::<html::Textarea>::new(), NodeRef::<html::Input>::new());
    focus_when_shown(area);
    focus_when_shown(line);
    match what {
        What::Note => {
            let place = of(t, |t| t.task.as_ref().map(|t| t.place.clone()).unwrap_or_default());
            view! { <Sticky text=text hue=hue tilt=0.0 width=of(t, |t| t.size().0) height=height input_ref=area on_text=on_text on_blur=on_blur fixed=of(t, |t| t.fixed) place=place done=done_of(t) {..} style=paper_font(t) /> }.into_any()
        }
        What::Box => view! { <FlowBox text=text hue=hue shape=of(t, |t| t.shape()) width=of(t, |t| t.size().0) height=height skin=of(t, |t| Skin::read(t)) input_ref=area on_text=on_text on_blur=on_blur /> }.into_any(),
        What::Frame => view! { <MoodFrame title=text hue=hue height=height input_ref=line on_text=on_text on_blur=on_blur /> }.into_any(),
        _ => {
            let look = move || format!("display: block; width: 100%; height: 100%; box-sizing: border-box; padding: 0; border: 0; outline: 0; resize: none; overflow: hidden; overflow-wrap: anywhere; background: transparent; {}", written(t));
            view! { <textarea aria-label=t!("Chữ") placeholder=t!("Gõ chữ") node_ref=area prop:value=move || text.get() on:input=fire!(on_text) on:blur=fire!(on_blur) style=look></textarea> }.into_any()
        }
    }
}

#[component]
fn Picture(t: Memo<Option<One>>) -> impl IntoView {
    let b = Bench::here();
    let art = Memo::new(move |_| of(t, |t| t.art()).get());
    let say = if b.touch { t!("Thêm ảnh") } else { t!("Thả ảnh") };
    // Khung đặt từ hồi chưa đọc cỡ ảnh: đọc cỡ thật để màn hình thu khung lại cho khớp. Bản ghi giữ nguyên tới khi người
    // dùng tự dời hay kéo cỡ ảnh đó. Ảnh đang chọn mà chưa cắt thì cũng cần cỡ thật, để biết cắt được tới đâu.
    let blind = Memo::new(move |_| t.with(|t| t.as_ref().is_some_and(|t| t.is_blind())));
    let asked = Memo::new(move |_| t.with(|t| t.as_ref().is_some_and(|t| t.is_blind() || (t.is_photo() && t.crop.is_none() && b.picked.with(|p| p[..] == [t.id.clone()])))));
    Effect::new(move |_| {
        let art = art.get();
        let Some(url) = picture_url(&art, true).filter(|_| asked.get() && b.real.with_untracked(|r| !r.contains_key(&art))) else { return };
        spawn_local(async move {
            if let Some(size) = real_size(&url).await {
                b.real.update(|r| {
                    r.insert(art, size);
                });
            }
        });
    });
    let big = of(t, |t| {
        let ((w, h), c) = (t.size(), t.cropped().unwrap_or(Crop { x: 0.0, y: 0.0, w: 1.0, h: 1.0 }));
        (w / c.w).max(h / c.h)
    });
    let inner = of(t, |t| match t.cropped() {
        Some(c) => format!("position: absolute; left: {}%; top: {}%; width: {}%; height: {}%", -100.0 * c.x / c.w, -100.0 * c.y / c.h, 100.0 / c.w, 100.0 / c.h),
        None => "width: 100%; height: 100%".to_owned(),
    });
    move || {
        let art = art.get();
        if art.is_empty() {
            return view! {
                <div style="width: 100%; height: 100%; box-sizing: border-box; border: 3px dashed #5fdd9d; border-radius: 14px; background: var(--paper); display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 4px; color: var(--green-2); font-size: 13px; font-weight: 800">
                    <Icon icon="image" size=22.0 stroke="var(--green-2)" />
                    {say}
                </div>
            }
            .into_any();
        }
        let Some(photo) = photo(&art, big, blind.into()) else {
            let round = if art == "sketch" { 0.0 } else { 14.0 };
            return view! { <Pic art=art height=of(t, |t| format!("{}px", t.h)) radius=round /> }.into_any();
        };
        view! {
            <div style="position: relative; width: 100%; height: 100%; overflow: hidden; border-radius: 14px">
                <div style=move || inner.get()>{photo}</div>
            </div>
        }
        .into_any()
    }
}

/// Cả tấm ảnh, lấp đầy chỗ chứa nó. `big` là cạnh dài của cả tấm trên board, `blind` là chưa biết khung có đúng tỉ lệ không.
/// Trả về `None` khi đây là ảnh vẽ sẵn.
fn photo(art: &str, big: Signal<f64>, blind: Signal<bool>) -> Option<AnyView> {
    let url = picture_url(art, false)?;
    // Ảnh cất trong app chỉ có một cỡ, và có khi còn đang trên đường về từ máy khác.
    if art.starts_with("media:") {
        return Some(view! { <Photo src=art.to_owned() label=t!("Ảnh trên board") height="100%" radius=14.0 /> }.into_any());
    }
    // Bản thu nhỏ hiện trước cho nhanh, và là đủ khi ảnh nằm nhỏ trên board.
    let small = picture_url(art, true).filter(|s| *s != url);
    let layers = move || match &small {
        Some(small) if big.get() <= 260.0 => format!("url(\"{small}\")"),
        Some(small) => format!("url(\"{url}\"), url(\"{small}\")"),
        None => format!("url(\"{url}\")"),
    };
    // Chưa biết khung có đúng tỉ lệ không thì hiện trọn ảnh. Còn lại thì ảnh lấp đầy khung, nhất là các ô của mood board.
    let fill = move || if blind.get() { "contain; background-repeat: no-repeat" } else { "cover; background-color: var(--line)" };
    Some(view! { <div role="img" aria-label=t!("Ảnh trên board") style=move || format!("width: 100%; height: 100%; border-radius: 14px; background-image: {}; background-position: center; background-size: {}", layers(), fill())></div> }.into_any())
}

/// Đang cắt ảnh thì cả tấm hiện mờ quanh phần được giữ lại, để thấy còn nới ra được tới đâu.
#[component]
fn Uncut() -> impl IntoView {
    let b = Bench::here();
    let t = Memo::new(move |_| b.in_crop().and_then(|id| b.see(&id)));
    let art = Memo::new(move |_| of(t, |t| t.art()).get());
    let place = move || {
        let t = t.get()?;
        let (r, all) = (t.rect(), b.whole(&t)?);
        // Ảnh xoay quanh tâm của phần được giữ lại, không phải tâm của cả tấm.
        let (x, y) = (r.cx() - all.x, r.cy() - all.y);
        Some(format!("position: absolute; left: {}px; top: {}px; width: {}px; height: {}px; z-index: 1; opacity: .35; pointer-events: none; transform-origin: {x}px {y}px; transform: rotate({}deg)", all.x, all.y, all.w, all.h, t.turn()))
    };
    move || {
        let photo = photo(&art.get(), f64::MAX.into(), false.into())?;
        Some(view! { <div aria-hidden="true" style=move || place().unwrap_or_else(|| "display: none".into())>{photo}</div> })
    }
}
