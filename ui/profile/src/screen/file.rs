//! Xem một file ngay trong app. Chỉ xem: không có nút nào sửa, đổi tên hay xóa file gốc.
use crate::dom::near;
use crate::prelude::*;
use blitz_core::wire::FileKind;
use wasm_bindgen::JsCast;
use web_sys::HtmlMediaElement;

/// Dải ảnh nhỏ chỉ có những file gần file đang xem, để thư mục vài nghìn file vẫn mở nhanh.
const NEAR: usize = 40;
/// Vuốt ngang quá chừng này là sang file kế.
const SWIPE: f64 = 56.0;

/// Cách hiện file đang xem.
#[derive(Clone, Copy, PartialEq)]
enum Way {
    /// Ảnh vẽ sẵn của file mẫu.
    Drawn,
    Photo,
    Video,
    /// Trang PDF mẫu, và PDF thật.
    Sheet,
    Pdf,
    Note,
    Text,
    Sound,
    Other,
}

#[derive(Clone, PartialEq)]
struct Shown {
    item: Item,
    look: Look,
    way: Way,
    note: Note,
    /// Bề cao chia bề ngang.
    ratio: f64,
    at: usize,
    count: usize,
}

/// File đang xem. `None` khi không xem gì, hoặc file đó vừa biến mất.
fn shown(s: State) -> Option<Shown> {
    let key = s.file.get()?;
    let all = s.items(&s.place.get());
    let at = all.iter().position(|i| i.key == key)?;
    let count = all.len();
    let item = all.into_iter().nth(at)?;
    s.read_notes(std::iter::once(&item));
    let look = s.look(&item);
    let note = s.texts.with(|t| t.get(&note_key(&item)).cloned()).unwrap_or_default();
    let sample = !look.art.is_empty() || Look::drawn(&bridge::url(&format!("thumb/{}/{}", item.project, item.path().unwrap_or_default()))).is_some();
    let way = match item.kind {
        FileKind::Image | FileKind::Video if !look.art.is_empty() => Way::Drawn,
        FileKind::Image => Way::Photo,
        FileKind::Video => Way::Video,
        FileKind::Audio => Way::Sound,
        FileKind::Pdf if sample => Way::Sheet,
        // Trình duyệt của Android không tự vẽ được PDF.
        FileKind::Pdf if s.touch => Way::Other,
        FileKind::Pdf => Way::Pdf,
        FileKind::Text if !note.trouble.is_empty() => Way::Other,
        FileKind::Text if is_note(&item.ext) => Way::Note,
        FileKind::Text => Way::Text,
        FileKind::Other => Way::Other,
    };
    let ratio = match way {
        Way::Sheet => 297.0 / 210.0,
        _ => item.size.filter(|z| z.0 > 0 && z.1 > 0).map_or(0.7, |z| z.1 as f64 / z.0 as f64),
    };
    Some(Shown { item, look, way, note, ratio, at, count })
}

fn frame(ratio: f64, zoom: f64) -> String {
    let wide = (1000.0 / ratio).round() / 10.0;
    format!("width: calc(min(100cqw, {wide}cqh - 12px) * {}); aspect-ratio: {:.4}", zoom / 100.0, 1.0 / ratio)
}

/// "Mở bằng Figma"
fn out_label(s: State, i: &Item) -> String {
    t!("Mở bằng {}", app_of(&i.ext, s.touch))
}

fn where_text(s: State, i: &Item) -> String {
    match &i.from {
        Source::Board(_) => t!("Board trong app").into(),
        Source::Copy(..) => t!("Bản sao trong app").into(),
        Source::Disk(path) => s.app.paths.with(|p| p.get(&i.project).map(|base| join(base, path)).unwrap_or_default()),
    }
}

impl State {
    fn zoom_by(self, by: f64) {
        self.zoom.update(|z| *z = (*z + by).clamp(60.0, 200.0));
    }

    fn close_file(self) {
        self.go(Area::Files, None);
    }

    /// Điện thoại: vuốt ngang để sang file kế. Đang phóng to thì ngón tay dùng để dời ảnh.
    fn swipe(self, e: ev::PointerEvent) {
        if e.button() != 0 || self.zoom.get_untracked() > 100.0 || near(&e, "input, button").is_some() {
            return;
        }
        let from = (e.client_x() as f64, e.client_y() as f64);
        Drag::start(|_| {}, move |e: ev::PointerEvent| {
            let (dx, dy) = (e.client_x() as f64 - from.0, e.client_y() as f64 - from.1);
            if e.type_() == "pointercancel" || dx.abs() < SWIPE || dx.abs() < dy.abs() * 1.6 {
                return;
            }
            self.eat_click();
            self.step(if dx < 0.0 { 1 } else { -1 });
        });
    }
}

/// Mọi thứ hai cỡ màn cùng dùng.
#[derive(Clone, Copy)]
struct Viewer {
    s: State,
    v: Memo<Option<Shown>>,
}

impl Viewer {
    fn new(s: State) -> Viewer {
        let v = Memo::new(move |_| shown(s));
        // File vừa bị dời đi hay đổi tên ở ngoài app: quay về lưới.
        Effect::new(move |_| {
            let ready = s.trees.with(|t| s.place.with(|p| !matches!(t.get(&p.project), Some(Shelf::Loading))));
            if ready && s.file.with(Option::is_some) && v.with(Option::is_none) {
                s.file.set(None);
                s.stop_tape();
            }
        });
        // Ghi âm và video mẫu phát bằng một đoạn âm thanh không có mặt trên trang; video thật có thẻ riêng.
        let sound = Memo::new(move |_| v.with(|v| v.as_ref().filter(|v| v.way == Way::Sound || (v.way == Way::Drawn && v.item.kind == FileKind::Video)).map(|v| v.item.clone())));
        Effect::new(move |_| {
            if let Some(i) = sound.get() {
                s.load_sound(&i);
            }
        });
        Viewer { s, v }
    }

    fn get<T: Send + Sync + PartialEq + Clone + Default + 'static>(self, f: impl Fn(&Shown) -> T + Send + Sync + 'static) -> Signal<T> {
        let v = self.v;
        calc(move || v.with(|v| v.as_ref().map(&f).unwrap_or_default()))
    }

    fn is(self, way: Way) -> Signal<bool> {
        self.get(move |v| v.way == way)
    }

    fn item(self) -> Option<Item> {
        self.v.with_untracked(|v| v.as_ref().map(|v| v.item.clone()))
    }

    fn media(self) -> Signal<bool> {
        self.get(|v| matches!(v.item.kind, FileKind::Video | FileKind::Audio))
    }

    fn play(self) {
        if let Some(i) = self.item() {
            self.s.play_item(&i);
        }
    }

    fn out(self) {
        if let Some(i) = self.item() {
            self.s.open_out(&i);
        }
    }

    fn path(self) -> Signal<String> {
        let (s, v) = (self.s, self.v);
        calc(move || v.with(|v| v.as_ref().map(|v| where_text(s, &v.item)).unwrap_or_default()))
    }

    fn count(self) -> Signal<String> {
        self.get(|v| format!("{} / {}", v.at + 1, v.count))
    }

    fn zoomable(self) -> Signal<bool> {
        self.get(|v| v.item.kind == FileKind::Image || v.way == Way::Sheet)
    }
}

#[component]
pub fn FileDesk() -> impl IntoView {
    let s = State::here();
    let w = Viewer::new(s);
    let v = w.v;
    let on = calc(move || v.with(Option::is_some));
    let media = w.media();
    let stage = calc(move || if media.get() { "inset: 24px 88px 100px" } else { "inset: 24px 88px 22px" });
    let zoomable = w.zoomable();
    let place = move |_: ev::MouseEvent| match w.item() {
        Some(i) if i.path().is_some() => s.reveal(&i),
        _ => w.out(),
    };
    let place_say = w.get(|v| if v.item.path().is_some() { t!("Hiện trong File Explorer") } else { t!("Mở") });
    view! {
        <Show when=yes!(on)>
            <section aria-label=t!("Xem file") style="position: absolute; inset: 0; display: flex; flex-direction: column; animation: bz-rise .2s ease">
                <header style="flex: none; min-height: 86px; box-sizing: border-box; padding: 12px 16px 12px 26px; border-bottom: 2px solid var(--line); background: var(--paper); display: flex; align-items: center; gap: 10px">
                    <div style="flex: 1; min-width: 0">
                        <div style="display: flex; align-items: center; gap: 12px">
                            <h2 style="margin: 0; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; font-size: 27px; line-height: 1.2">
                                <span>{let t = w.get(|v| v.item.title.clone()); txt!(t)}</span>
                            </h2>
                            <FileTag kind=w.get(|v| v.item.ext.clone()) />
                        </div>
                        <button type="button" on:click=place title=at!(place_say) style="max-width: 100%; min-height: 32px; margin-left: -6px; padding: 0 6px; border: 0; border-radius: 9px; background: transparent; display: flex; align-items: center; gap: 7px; color: var(--ink-2); font: 700 15px/1.3 Nunito, sans-serif; text-align: left; cursor: pointer">
                            <Icon icon="folder" size=18.0 fill="#ffe270" stroke="#4a3500" w=2.0 />
                            <span style="min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap">
                                <span>{let p = w.path(); txt!(p)}</span>
                            </span>
                        </button>
                    </div>
                    <Button label=t!("Mở bằng phần mềm gốc") kind="soft" icon="maximize-2" on_press=move |_| w.out() />
                    <IconButton icon="x" label=t!("Đóng") kind="plain" size=46.0 glyph=25.0 w=2.8 on_press=move |_| s.close_file() />
                </header>
                <div style="flex: 1; min-height: 0; position: relative; background: var(--dock)">
                    <div style=css!("position: absolute; {}; container-type: size; display: flex; overflow: auto", stage)>
                        <Stage w=w />
                    </div>
                    <div style="position: absolute; left: 20px; top: 50%; margin-top: -27px">
                        <IconButton icon="chevron-left" label=t!("File trước") size=54.0 glyph=26.0 w=3.4 on_press=move |_| s.step(-1) />
                    </div>
                    <div style="position: absolute; right: 20px; top: 50%; margin-top: -27px">
                        <IconButton icon="chevron-right" label=t!("File sau") size=54.0 glyph=26.0 w=3.4 on_press=move |_| s.step(1) />
                    </div>
                    <Show when=yes!(media)>
                        <div style="position: absolute; left: 50%; bottom: 20px; width: min(620px, calc(100% - 180px)); transform: translateX(-50%)">
                            <Bar w=w />
                        </div>
                    </Show>
                </div>
                <footer style="flex: none; height: 104px; box-sizing: border-box; padding: 0 20px 0 26px; border-top: 2px solid var(--line); background: var(--paper); display: flex; align-items: center; gap: 18px">
                    <span style="flex: none; min-width: 52px; font-size: 16px; font-weight: 800; color: var(--ink-2); font-variant-numeric: tabular-nums">
                        <span>{let c = w.count(); txt!(c)}</span>
                    </span>
                    <div data-strip style="flex: 1; min-width: 0; height: 84px; position: relative; padding: 0 6px; display: flex; align-items: center; gap: 10px; overflow-x: auto; overflow-y: hidden; scrollbar-width: none">
                        <Strip w=w />
                    </div>
                    <Show when=yes!(zoomable)>
                        <ZoomControl zoom=s.zoom on_in=move |_| s.zoom_by(20.0) on_out=move |_| s.zoom_by(-20.0) />
                    </Show>
                </footer>
            </section>
        </Show>
    }
}

#[component]
pub fn FilePage() -> impl IntoView {
    let s = State::here();
    let w = Viewer::new(s);
    let v = w.v;
    let on = calc(move || v.with(Option::is_some));
    let media = w.media();
    let stage = calc(move || if media.get() { "inset: 14px 0 94px" } else { "inset: 14px 0 12px" });
    let touch = calc(move || if s.zoom.get() > 100.0 { "auto" } else { "pan-y pinch-zoom" });
    let zoomable = w.zoomable();
    view! {
        <Show when=yes!(on)>
            <Page title=w.get(|v| v.item.title.clone()) bare=true on_back=move |_| s.close_file()>
                <header style="flex: none; height: 62px; box-sizing: border-box; padding: 0 8px 0 4px; border-bottom: 2px solid var(--line); display: flex; align-items: center; gap: 4px">
                    <IconButton icon="chevron-left" label=t!("Quay lại") kind="plain" size=44.0 glyph=26.0 w=2.8 on_press=move |_| s.close_file() />
                    <div style="flex: 1; min-width: 0">
                        <div style="display: flex; align-items: center; gap: 9px">
                            <h2 style="margin: 0; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; font-size: 21px; line-height: 1.25">
                                <span>{let t = w.get(|v| v.item.title.clone()); txt!(t)}</span>
                            </h2>
                            <FileTag kind=w.get(|v| v.item.ext.clone()) />
                        </div>
                        <div style="overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-size: 13px; line-height: 1.3; color: var(--ink-2)">
                            <span>{let p = w.path(); txt!(p)}</span>
                        </div>
                    </div>
                    <IconButton icon="maximize-2" label=w.get(move |v| out_label(s, &v.item)) kind="plain" size=44.0 glyph=22.0 w=2.6 on_press=move |_| w.out() />
                </header>
                <div on:pointerdown=move |e| s.swipe(e) style=css!("flex: 1; min-height: 0; position: relative; background: var(--dock); touch-action: {}", touch)>
                    <div style=css!("position: absolute; box-sizing: border-box; padding: 0 12px; {}; container-type: size; display: flex; overflow: auto; scrollbar-width: none", stage)>
                        <Stage w=w />
                    </div>
                    <Show when=yes!(media)>
                        <div style="position: absolute; left: 12px; right: 12px; bottom: 14px">
                            <Bar w=w />
                        </div>
                    </Show>
                </div>
                <footer style="flex: none; height: 152px; margin-bottom: calc(-1 * min(var(--kb, 0px), 152px)); box-sizing: border-box; padding: 9px 0 0; border-top: 2px solid var(--line); background: var(--paper); display: flex; flex-direction: column; gap: 4px">
                    <div style="padding: 0 12px; display: flex; align-items: center">
                        <IconButton icon="chevron-left" label=t!("File trước") size=46.0 glyph=22.0 w=3.4 on_press=move |_| s.step(-1) />
                        <span style="flex: none; min-width: 74px; text-align: center; font-size: 16px; font-weight: 800; color: var(--ink-2); font-variant-numeric: tabular-nums">
                            <span>{let c = w.count(); txt!(c)}</span>
                        </span>
                        <IconButton icon="chevron-right" label=t!("File sau") size=46.0 glyph=22.0 w=3.4 on_press=move |_| s.step(1) />
                        <span style="flex: 1" />
                        <Show when=yes!(zoomable)>
                            <ZoomControl zoom=s.zoom on_in=move |_| s.zoom_by(20.0) on_out=move |_| s.zoom_by(-20.0) />
                        </Show>
                    </div>
                    <div data-strip style="height: 74px; position: relative; padding: 0 12px; display: flex; align-items: center; gap: 8px; overflow-x: auto; overflow-y: hidden; scrollbar-width: none">
                        <Strip w=w />
                    </div>
                </footer>
            </Page>
        </Show>
    }
}

/// Phần nội dung ở giữa.
#[component]
fn Stage(w: Viewer) -> impl IntoView {
    let s = w.s;
    let phone = s.phone;
    let drop = if phone { 6 } else { 7 };
    let shadow = format!("box-shadow: 0 {drop}px 0 var(--axis)");
    let css = {
        let shadow = shadow.clone();
        move |rest: &str| format!("{rest}; {shadow}")
    };
    let framed = move || w.v.with(|v| v.as_ref().map(|v| frame(v.ratio, s.zoom.get())).unwrap_or_default());
    let (drawn, photo, video, sheet, pdf) = (w.is(Way::Drawn), w.is(Way::Photo), w.is(Way::Video), w.is(Way::Sheet), w.is(Way::Pdf));
    let (note, text, sound, other) = (w.is(Way::Note), w.is(Way::Text), w.is(Way::Sound), w.is(Way::Other));
    // Ảnh mà trình duyệt không đọc được, như HEIC, thì mời mở bằng app khác thay vì để một khung trống.
    let unread = RwSignal::new(String::new());
    let url = w.get(|v| if matches!(v.way, Way::Photo | Way::Pdf | Way::Video) { file_url(&v.item) } else { String::new() });
    let dark = calc(move || photo.get() && url.with(|u| unread.with(|x| x == u)));
    let photo = calc(move || photo.get() && !dark.get());
    let other = calc(move || other.get() || dark.get());
    let title = w.get(|v| v.item.title.clone());
    let video_ref = NodeRef::<html::Video>::new();
    Effect::new(move |_| {
        if let Some(el) = video_ref.get() {
            s.load_tape(el.unchecked_into::<HtmlMediaElement>());
        }
    });
    let tap = move |_: ev::MouseEvent| {
        if w.media().get_untracked() && !s.skip.get_value() {
            w.play();
        }
    };
    let art_look = { let css = css.clone(); move || css(&format!("{}; flex: none; margin: auto; border-radius: 18px; overflow: hidden; background: var(--paper)", framed())) };
    let photo_look = move || format!("margin: auto; max-width: 100%; max-height: 98%; border-radius: 18px; {shadow}; zoom: {}%", s.zoom.get());
    let video_look = css("margin: auto; max-width: 100%; max-height: 98%; border-radius: 18px; background: var(--ink)");
    let inline = if phone { "container-type: inline-size; " } else { "" };
    let sheet_look = { let css = css.clone(); move || css(&format!("{}; {inline}flex: none; margin: auto; border-radius: 10px; overflow: hidden", framed())) };
    let pdf_look = css("width: min(100%, 980px); height: calc(100% - 10px); margin: 0 auto; border: 0; border-radius: 10px; background: var(--paper)");
    let paper = css(if phone {
        "width: 100%; max-height: calc(100% - 6px); box-sizing: border-box; padding: 20px 18px 24px; border-radius: 18px; background: var(--paper)"
    } else {
        "width: min(100%, 720px); max-height: calc(100% - 10px); margin: 0 auto; box-sizing: border-box; padding: 34px 44px 40px; border-radius: 18px; background: var(--paper)"
    }) + "; overflow: auto; align-self: flex-start";
    let paper = StoredValue::new(paper);
    let sound_look = if phone {
        "width: 100%; margin: auto; box-sizing: border-box; padding: 34px 26px; border-radius: 24px; background: var(--leaf); box-shadow: 0 6px 0 var(--leaf-2)"
    } else {
        "width: min(100%, 640px); margin: auto; box-sizing: border-box; padding: 46px 50px; border-radius: 28px; background: var(--leaf); box-shadow: 0 7px 0 var(--leaf-2)"
    };
    let (other_look, thumb_high) = if phone {
        ("width: 100%; margin: auto; display: flex; flex-direction: column; align-items: center; gap: 18px; text-align: center", 240)
    } else {
        ("width: min(100%, 460px); margin: auto; display: flex; flex-direction: column; align-items: center; gap: 20px; text-align: center", 280)
    };
    let thumb_look = css(&format!("width: 100%; height: {thumb_high}px; border-radius: 22px; overflow: hidden"));
    let why = w.get(|v| if v.note.trouble.is_empty() { t!("App chưa đọc được loại file này.").to_owned() } else { v.note.trouble.clone() });
    let cut = w.get(|v| v.note.cut);
    let (drawn_view, sheet_view) = (StoredValue::new(art_look), StoredValue::new(sheet_look));
    let (photo_view, others) = (StoredValue::new(photo_look), StoredValue::new((video_look, pdf_look, thumb_look)));
    view! {
        <Show when=yes!(drawn)>
            <div on:click=tap style=move || drawn_view.with_value(|f| f())>
                <Pic art=w.get(|v| v.look.art.clone()) height="100%" {..} style="height: 100%" />
            </div>
        </Show>
        <Show when=yes!(photo)>
            <img alt="" src=at!(url) on:error=move |_| unread.set(url.get_untracked()) style=move || photo_view.with_value(|f| f()) />
        </Show>
        <Show when=yes!(video)>
            <video node_ref=video_ref src=at!(url) preload="metadata" playsinline on:click=tap style=others.with_value(|o| o.0.clone()) />
        </Show>
        <Show when=yes!(sheet)>
            <div style=move || sheet_view.with_value(|f| f())>
                <PageSheet phone=phone title=title />
            </div>
        </Show>
        <Show when=yes!(pdf)>
            <iframe title=at!(title) src=at!(url) style=others.with_value(|o| o.1.clone()) />
        </Show>
        <Show when=yes!(note)>
            <div data-scroll style=paper.get_value()>
                <Reading w=w />
                <Show when=yes!(cut)>
                    <Rest w=w />
                </Show>
            </div>
        </Show>
        <Show when=yes!(text)>
            <div data-scroll style=paper.get_value()>
                <pre style="margin: 0; white-space: pre-wrap; overflow-wrap: anywhere; font: 600 15px/1.6 Consolas, 'Cascadia Mono', monospace; user-select: text; -webkit-user-select: text">{let t = w.get(|v| v.note.text.clone()); txt!(t)}</pre>
                <Show when=yes!(cut)>
                    <Rest w=w />
                </Show>
            </div>
        </Show>
        <Show when=yes!(sound)>
            <div style=sound_look>
                <SoundWave part=s.part height=if phone { 150.0 } else { 190.0 } fit="none" />
            </div>
        </Show>
        <Show when=yes!(other)>
            <div style=other_look>
                <div style=others.with_value(|o| o.2.clone())>
                    <FileThumb f=w.get(|v| v.look.clone()) mark=96.0 {..} style="height: 100%" />
                </div>
                <div style="font-size: 16px; color: var(--ink-2)">{txt!(why)}</div>
                <Button label=w.get(move |v| out_label(s, &v.item)) icon="maximize-2" on_press=move |_| w.out() />
            </div>
        </Show>
    }
}

/// File chữ dài: nói rằng còn nữa, thay vì để người đọc tưởng đã hết.
#[component]
fn Rest(w: Viewer) -> impl IntoView {
    let s = w.s;
    view! {
        <div style="margin-top: 18px; padding-top: 14px; border-top: 2px solid var(--line); display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 10px; color: var(--ink-2)">
            <span>{t!("File này còn dài, đây chỉ là phần đầu.")}</span>
            <Button label=w.get(move |v| out_label(s, &v.item)) kind="soft" icon="maximize-2" on_press=move |_| w.out() />
        </div>
    }
}

/// Trang Markdown chỉ để đọc. `MarkdownDoc` vốn bấm vào là gõ được, nên mọi cú bấm bị chặn lại trước khi tới nó,
/// chỉ link là còn mở được và ảnh là còn xem to được.
#[component]
fn Reading(w: Viewer) -> impl IntoView {
    let one = Memo::new(move |_| w.v.with(|v| v.as_ref().map(|v| (note_key(&v.item), v.note.text.clone(), v.item.project.clone(), v.item.path().unwrap_or_default().to_owned()))));
    let hush = move |e: ev::MouseEvent| {
        // Ảnh và khung xem ảnh không sửa gì trong trang, nên để nguyên cú bấm.
        if near(&e, "[data-pic], dialog").is_some() {
            return;
        }
        e.stop_propagation();
        e.prevent_default();
        let Some(run) = near(&e, "[data-at]") else { return };
        let looks = run.get_attribute("style").unwrap_or_default();
        let label = run.text_content().unwrap_or_default();
        let href = one.with_untracked(|o| o.as_ref().and_then(|o| link_in(&o.1, label.trim())));
        if let Some(href) = href.filter(|_| looks.contains("underline")) {
            let _ = window().open_with_url_and_target(&href, "_blank");
        }
    };
    move || {
        one.get().map(|(_, text, project, path)| {
            let text = note_with_pics(&text, &project, &path);
            view! {
                <div on:click:capture=hush>
                    <MarkdownDoc phone=w.s.phone text=text tail=0.0 />
                </div>
            }
        })
    }
}

#[component]
fn Bar(w: Viewer) -> impl IntoView {
    let s = w.s;
    let on = calc(move || s.play.with(|p| w.v.with(|v| p.is_some() && p.as_ref() == v.as_ref().map(|v| &v.item.key))));
    let time = calc(move || {
        let secs = s.secs.get();
        format!("{} / {}", clock(s.part.get() / 100.0 * secs), if secs > 0.0 { clock(secs) } else { "--:--".into() })
    });
    let hue = w.get(|v| if v.item.kind == FileKind::Audio { "mint" } else { "pink" });
    view! { <MediaBar on=on part=s.part time=time hue=hue on_play=move |_| w.play() on_seek=move |p| s.seek(p) /> }
}

#[derive(Clone, PartialEq)]
struct Small {
    key: String,
    title: String,
    look: Look,
}

#[component]
fn Strip(w: Viewer) -> impl IntoView {
    let s = w.s;
    let (size, round) = if s.phone { (60, 15) } else { (66, 16) };
    let desk = !s.phone;
    let list = Memo::new(move |_| {
        let at = w.v.with(|v| v.as_ref().map_or(0, |v| v.at));
        let some: Vec<Item> = s.items(&s.place.get()).into_iter().skip(at.saturating_sub(NEAR)).take(NEAR * 2 + 1).collect();
        some.into_iter().map(|i| Small { look: s.look(&i), key: i.key, title: i.title }).collect::<Vec<_>>()
    });
    view! {
        <Each list=list key=|_, x| x.key.clone() let:x>
            {
                let now = calc(move || s.file.with(|f| x.with(|x| f.as_ref() == Some(&x.key))));
                let aria = move || x.with(|x| t!("Xem {}", x.title));
                let look = calc(move || if now.get() { "border-color: var(--blue); box-shadow: 0 0 0 2px var(--blue)" } else { "border-color: var(--paper)" });
                view! {
                    <button type="button" aria-label=aria title=move || desk.then(|| x.with(|x| x.title.clone())) aria-current=move || now.get().to_string() on:click=move |_| s.show_file(x.with_untracked(|x| x.key.clone())) style=move || format!("flex: none; width: {size}px; height: {size}px; padding: 0; box-sizing: border-box; border: 3px solid var(--paper); border-radius: {round}px; overflow: hidden; background: var(--paper); cursor: pointer; {}", look.get())>
                        <FileThumb f=sig!(x.look) {..} style="height: 100%" />
                    </button>
                }
            }
        </Each>
    }
}
