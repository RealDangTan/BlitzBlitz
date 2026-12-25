//! `OnboardScreen`: hỏi tên, chọn avatar rồi vào app. Máy thứ hai trở đi thì nối luôn với dữ liệu đang có.

mod desk;
mod phone;
mod stage;

use crate::prelude::*;
use desk::Desk;
use phone::Phone;
use stage::Room;
use std::time::Duration;
use wasm_bindgen::{JsCast, prelude::Closure};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Step {
    Name,
    Face,
    /// Nối với máy đang có dữ liệu.
    Join,
}

#[derive(Clone, Copy)]
struct Hello {
    app: App,
    step: RwSignal<Step>,
    name: RwSignal<String>,
    /// Bấm Tiếp mà chưa có tên.
    ask: RwSignal<bool>,
    me: RwSignal<Face>,
    /// Zét đang làm gì, và avatar đang nảy kiểu nào.
    mood: RwSignal<&'static str>,
    hop: RwSignal<&'static str>,
    room: RwSignal<Room>,
    saving: RwSignal<bool>,
    trouble: RwSignal<String>,
    /// Đã nối với máy khác, đang chờ dữ liệu về.
    joined: RwSignal<bool>,
    root: NodeRef<html::Div>,
    stage: NodeRef<html::Section>,
    input: NodeRef<html::Input>,
    beat: StoredValue<bool>,
}

impl Hello {
    fn new(app: App, phone: bool, first: Step) -> Hello {
        Hello {
            app,
            step: RwSignal::new(first),
            name: RwSignal::new(String::new()),
            ask: RwSignal::new(false),
            me: RwSignal::new(Face { who: "meo".into(), hue: "sky", photo: String::new() }),
            mood: RwSignal::new("idle"),
            hop: RwSignal::new("idle"),
            room: RwSignal::new(if phone { Room { w: 412.0, h: 400.0 } } else { Room { w: 648.0, h: 900.0 } }),
            saving: RwSignal::new(false),
            trouble: RwSignal::new(String::new()),
            joined: RwSignal::new(false),
            root: NodeRef::new(),
            stage: NodeRef::new(),
            input: NodeRef::new(),
            beat: StoredValue::new(false),
        }
    }

    /// Cho hình nhúc nhích một lúc rồi đứng yên. Hai kiểu nảy thay phiên nhau, để bấm liền tay vẫn thấy nảy lại.
    fn react(self, what: RwSignal<&'static str>, wave: bool) {
        self.beat.update_value(|b| *b = !*b);
        let kind = match (wave, self.beat.get_value()) {
            (true, _) => "wave",
            (_, true) => "jump-a",
            (_, false) => "jump-b",
        };
        what.set(kind);
        let still = move || {
            // Người dùng có thể đã qua màn khác, hoặc vừa bấm thêm lần nữa.
            if what.try_get_untracked() == Some(kind) {
                what.set("idle");
            }
        };
        set_timeout(still, Duration::from_millis(if wave { 2300 } else { 760 }));
    }

    fn focus_name(self) {
        let go = move || {
            if let Some(input) = self.input.try_get_untracked().flatten() {
                focus(&input);
            }
        };
        set_timeout(go, Duration::from_millis(60));
    }

    fn next(self) {
        if self.name.with_untracked(|n| n.trim().is_empty()) {
            self.ask.set(true);
            self.react(self.mood, true);
            self.focus_name();
            return;
        }
        self.ask.set(false);
        self.step.set(Step::Face);
        // Đưa bàn phím khỏi ô tên vừa biến mất, để Esc vẫn quay lại được.
        let go = move || {
            if let Some(root) = self.root.try_get_untracked().flatten() {
                focus(&root);
            }
        };
        set_timeout(go, Duration::from_millis(60));
    }

    fn back(self) {
        self.trouble.set(String::new());
        self.step.set(Step::Name);
        self.focus_name();
    }

    fn pick(self, me: Face) {
        self.trouble.set(String::new());
        self.me.set(me);
        self.react(self.hop, false);
    }

    fn finish(self) {
        if self.saving.get_untracked() {
            return;
        }
        self.saving.set(true);
        self.trouble.set(String::new());
        let me = self.me.get_untracked();
        let name = self.name.with_untracked(|n| n.trim().to_owned());
        // Máy đã nối thì dữ liệu thật đang về, không trộn việc mẫu vào.
        let samples = !self.joined.get_untracked();
        spawn_local(async move {
            let done = async {
                let photo = if me.photo.is_empty() { None } else { Some(keep_photo(&me.photo).await?) };
                let hue = Hue::parse(me.hue).unwrap_or_default();
                self.app.act(Action::Welcome { name, face: me.who, hue, photo, samples }).await
            };
            if let Err(e) = done.await {
                self.saving.set(false);
                self.trouble.set(e.0);
            }
        });
    }

    fn on_join(self) {
        self.joined.set(true);
        self.trouble.set(String::new());
    }

    /// Tên hiện trên phần màu.
    fn shown(self) -> String {
        self.name.with(|n| if n.trim().is_empty() { t!("Tên của bạn").to_owned() } else { n.trim().to_owned() })
    }

    fn long(self) -> bool {
        self.shown().encode_utf16().count() > 14
    }
}

/// Có tên rồi thì Zét vui.
fn mood(h: Hello) -> &'static str {
    match h.mood.get() {
        "idle" if h.name.with(|n| !n.trim().is_empty()) => "happy",
        mood => mood,
    }
}

fn focus(el: &web_sys::HtmlElement) {
    let how = web_sys::FocusOptions::new();
    how.set_prevent_scroll(true);
    let _ = el.focus_with_options(&how);
}

/// Cất ảnh người dùng chọn. Ảnh đang ở dạng `data:`; chính sách bảo mật của app chặn `fetch` trên loại đó nên tự giải mã.
async fn keep_photo(data: &str) -> Result<Id, blitz_core::wire::Oops> {
    let broken = || blitz_core::wire::Oops(t!("Không đọc được ảnh này. Bạn chọn ảnh khác nhé.").into());
    let (head, body) = data.split_once(',').ok_or_else(broken)?;
    let kind = head.trim_start_matches("data:").split(';').next().unwrap_or_default();
    let bytes: Vec<u8> = window().atob(body).map_err(|_| broken())?.chars().map(|c| c as u8).collect();
    let parts = js_sys::Array::of1(&js_sys::Uint8Array::from(bytes.as_slice()));
    let how = web_sys::BlobPropertyBag::new();
    how.set_type(kind);
    let photo = web_sys::Blob::new_with_u8_array_sequence_and_options(&parts, &how).map_err(|_| broken())?;
    api::media_add(&photo, t!("Ảnh đại diện")).await
}

/// Theo dõi cỡ của phần màu.
fn watch(h: Hello) {
    let live = StoredValue::new_local(None::<(web_sys::ResizeObserver, Closure<dyn FnMut()>)>);
    let stop = move || {
        live.try_update_value(|l| {
            if let Some((o, _)) = l.take() {
                o.disconnect();
            }
        });
    };
    Effect::new(move |_| {
        let Some(el) = h.stage.get() else { return };
        // Xoay tablet thì phần màu là một thẻ khác, phải thôi theo dõi thẻ cũ trước.
        stop();
        let measure = move || {
            let Some(el) = h.stage.try_get_untracked().flatten() else { return };
            let now = Room { w: f64::from(el.offset_width()), h: f64::from(el.offset_height()) };
            if now.w > 0.0 && now.h > 0.0 && h.room.get_untracked() != now {
                h.room.set(now);
            }
        };
        let run = Closure::<dyn FnMut()>::new(measure);
        if let Ok(o) = web_sys::ResizeObserver::new(run.as_ref().unchecked_ref()) {
            o.observe(&el);
            live.set_value(Some((o, run)));
        }
    });
    on_cleanup(stop);
}

#[component]
pub fn OnboardScreen(
    /// Mở thẳng ở bước chọn avatar, để so bước đó với bản vẽ.
    #[prop(optional)]
    faces: bool,
    /// Bố cục điện thoại, đổi theo khi xoay tablet. Không đưa thì theo khung.
    #[prop(optional)]
    layout: Option<Signal<bool>>,
) -> impl IntoView {
    let frame = Frame::here();
    let layout = layout.unwrap_or(Signal::stored(frame.phone));
    let phone = layout.get_untracked();
    let h = Hello::new(App::here(), phone, if faces { Step::Face } else { Step::Name });
    watch(h);
    // Zét vẫy tay chào khi vừa mở. Trên điện thoại bàn phím mở luôn, như bản vẽ.
    if h.step.get_untracked() == Step::Name {
        let hi = move || {
            if h.mood.try_get_untracked().is_some() {
                h.react(h.mood, true);
            }
        };
        set_timeout(hi, Duration::from_millis(400));
        if phone {
            h.focus_name();
        }
    }
    view! {
        <style>{SMALL}</style>
        // Dựng lại khi xoay máy. Tên đã gõ và avatar đã chọn nằm trong `h` nên không mất.
        {move || {
            let phone = layout.get();
            provide_context(Frame { phone, ..frame });
            if phone { view! { <Phone h=h /> }.into_any() } else { view! { <Desk h=h /> }.into_any() }
        }}
    }
}

/// Bản vẽ máy tính rộng 1440, cao 900. Cửa sổ nhỏ hơn thì chữ và khoảng cách bớt lại; vẫn không đủ thì phần nhập cuộn.
const SMALL: &str = "[data-screen]:not([data-phone]){min-width:0!important;min-height:0!important}\
.hello-main{overflow:auto;justify-content:safe center!important;scrollbar-width:thin}\
.hello-floor{--floor:calc(28px - min(var(--kb,0px),14px));padding-bottom:max(var(--floor),calc(env(safe-area-inset-bottom,0px) + 12px))!important}\
@media (max-width:1240px),(max-height:760px){.hello-main .hello-h1{font-size:40px!important}\
.hello-main .hello-bars{margin-bottom:22px!important}.hello-main .hello-gap{margin-top:22px!important}}";

/// Hai vạch cho biết đang ở bước nào.
#[component]
fn Bars(h: Hello, gap: u8) -> impl IntoView {
    let second = calc(move || if h.step.get() == Step::Face { "var(--blue)" } else { "var(--line)" });
    let text = calc(move || t!("Bước {} trên 2", if h.step.get() == Step::Face { 2 } else { 1 }));
    view! {
        <div class="hello-bars" role="img" aria-label=at!(text) style=format!("display: flex; gap: 8px; margin-bottom: {gap}px")>
            <span style="width: 68px; height: 12px; border-radius: 6px; background: #2560f0; transition: background .2s ease" />
            <span style=css!("width: 68px; height: 12px; border-radius: 6px; background: {}; transition: background .2s ease", second) />
        </div>
    }
}

/// Ô nhập tên và lời nhắn dưới nó.
#[component]
fn NameField(h: Hello, look: &'static str, tip_look: &'static str) -> impl IntoView {
    let edge = calc(move || if h.ask.get() { "var(--blue)" } else { "var(--line-3)" });
    let tip = calc(move || if h.ask.get() { t!("Cho mình xin một cái tên nhé, biệt danh cũng được.") } else { t!("Đổi lúc nào cũng được trong Profile.") });
    let ink = calc(move || if h.ask.get() { "var(--blue-2)" } else { "var(--ink-2)" });
    let name = h.name;
    let typed = move |e: ev::Event| {
        name.set(event_target_value(&e));
        h.ask.set(false);
    };
    let enter = move |e: ev::KeyboardEvent| {
        if e.key() == "Enter" && !e.is_composing() {
            e.prevent_default();
            h.next();
        }
    };
    let (head, tail) = look.split_once("{}").unwrap_or((look, ""));
    view! {
        <input data-name aria-label=t!("Tên của bạn") placeholder=t!("Tên của bạn") maxlength="24" node_ref=h.input prop:value=txt!(name) on:input=typed on:keydown=enter style=move || format!("{head}{}{tail}", edge.get()) />
        <p aria-live="polite" style=move || format!("{tip_look}; color: {}", ink.get())>
            <span>{txt!(tip)}</span>
        </p>
    }
}

/// Lỗi khi lưu, chỉ hiện khi có.
#[component]
fn Trouble(h: Hello) -> impl IntoView {
    let trouble = h.trouble;
    view! {
        <Show when=yes!(trouble)>
            <p role="alert" style="margin: 14px 4px 0; font-size: 16px; line-height: 1.4; font-weight: 700; color: var(--blue-2)">
                <span>{txt!(trouble)}</span>
            </p>
        </Show>
    }
}

/// Bước dành cho máy thứ hai trở đi.
#[component]
fn JoinStep(h: Hello) -> impl IntoView {
    let joined = h.joined;
    let state = calc(move || match h.app.sync.get() {
        SyncState::Offline => t!("Đã nối. Có mạng thì dữ liệu từ máy kia sẽ về.").to_owned(),
        SyncState::Failed(why) => why,
        SyncState::Synced(_) => t!("Đã nối, nhưng máy kia chưa có tên của bạn. Bấm Quay lại để nhập tên nhé.").to_owned(),
        SyncState::Off | SyncState::Working => t!("Đã nối. Dữ liệu từ máy kia đang về…").to_owned(),
    });
    view! {
        <Show when=move || !joined.get()>
            <JoinBody h=h />
        </Show>
        <Show when=yes!(joined)>
            <p aria-live="polite" style="margin: 0; font: 700 17px/1.5 Nunito, sans-serif; color: var(--ink-2)">
                <span>{txt!(state)}</span>
            </p>
        </Show>
        <div style="margin-top: 18px; margin-left: -12px; display: flex">
            <Button label=t!("Quay lại") kind="plain" icon="chevron-left" on_press=On::from(move |_| h.back()) />
        </div>
    }
}

#[component]
fn JoinBody(h: Hello) -> impl IntoView {
    view! { <crate::join::JoinForm on_join=move |()| h.on_join() /> }
}
