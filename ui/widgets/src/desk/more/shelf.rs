//! D16. Kệ thả file: để tạm file ở đây, lúc cần thì mở hoặc kéo sang app khác. App giữ một bản chép, file gốc không bị
//! đụng tới.

use super::{Brief, Pinned};
use crate::desk::{State, Thing, place};
use crate::prelude::*;
use ::parts::{Attach, Kept, Photo, browse, files_in, keep_files, open_kept};
use blitz_core::wire::{Shelved, WidgetKind};
use web_sys::File;

const KIND: WidgetKind = WidgetKind::Shelf;
const ME: Thing = Thing::Widget(KIND);
/// Lúc kéo file, trình duyệt báo liên tục. Im chừng này mili giây tức là file đã đi khỏi kệ.
const QUIET: u64 = 600;

fn sign(a: &Attach) -> &'static str {
    match a.kind.as_str() {
        "MD" | "MARKDOWN" | "TXT" => "text-align-start",
        "MP3" | "M4A" | "WAV" | "OGG" | "OPUS" | "FLAC" | "AAC" => "mic",
        "PDF" => "file-user",
        "FIG" => "pencil",
        _ => "file",
    }
}

/// Đặt các file vừa cất lên đầu kệ, giữ đúng thứ tự lúc thả. File đã có sẵn thì chỉ được đưa lên đầu.
fn shelve(shelf: &mut Vec<Shelved>, kept: &[Attach], at: Millis) {
    for a in kept.iter().rev() {
        let Some(media) = a.src.strip_prefix("media:") else { continue };
        let name = if a.kind == "FILE" { a.label.clone() } else { format!("{}.{}", a.label, a.kind.to_lowercase()) };
        shelf.retain(|f| f.media != media);
        shelf.insert(0, Shelved { media: media.into(), name, at });
    }
}

/// File đang được kéo ngang qua bản này của kệ. Bản ngoài desktop thì kể cả thẻ con và cái tai của nó.
fn over_me(e: &ev::DragEvent, float: bool) -> bool {
    let me = if float { "[data-pin=\"shelf\"], [data-tab=\"shelf\"]" } else { "[data-in-bar=\"shelf\"]" };
    let files = e.data_transfer().is_some_and(|d| d.types().includes(&"Files".into(), 0));
    let under = || document().element_from_point(e.client_x() as f32, e.client_y() as f32);
    files && under().is_some_and(|el| el.closest(me).ok().flatten().is_some())
}

#[component]
pub fn ShelfPin() -> impl IntoView {
    let s = State::here();
    let head = s.head(KIND);
    let quiet = head.timer("shelf", "shelf-bar");
    let files = Memo::new(move |_| s.app.local.with(|l| l.shelf.clone()));
    let count = calc(move || files.with(Vec::len));
    let hot = RwSignal::new(false);
    // Kệ tự mở vì có file tới gần. Đây là chỗ đứng cũ của thẻ con, để file đi mất thì trả nó về.
    let was = StoredValue::new(None);

    let open = move || {
        let w = untrack(|| s.widget(KIND));
        if w.edge.is_some() && s.out.with_untracked(|o| *o != Some(ME)) {
            s.stop("tuck");
            s.out.set(Some(ME));
        }
        if w.fold {
            was.set_value(Some(w.at));
            let stage = s.stage.get_untracked();
            s.tune(KIND, |w| {
                w.fold = false;
                w.at = w.at.map(|at| stage.whole(at, place::wide(KIND, false)));
            });
        }
    };
    let cool = move || {
        hot.set(false);
        if let Some(at) = was.try_update_value(Option::take).flatten() {
            s.tune(KIND, |w| (w.fold, w.at) = (true, at));
        }
    };
    let take = move |list: Vec<File>| {
        if list.is_empty() {
            return;
        }
        spawn_local(async move {
            let Kept { all, trouble } = keep_files(s.app, list).await;
            if !all.is_empty() {
                let at = s.app.now().now;
                s.app.set_local(|l| shelve(&mut l.shelf, &all, at));
            }
            if let Some(why) = trouble {
                s.app.say(why);
            }
        });
    };
    // Nghe ở cả cửa sổ, vì lúc nhỏ thì thẻ con và cái tai không nằm trong file này. App chặn mọi file thả trượt ra ngoài;
    // chỗ nghe đó đăng ký trước, nên câu "nhận" ở đây là câu nói sau cùng.
    let dragged = window_event_listener(ev::dragover, move |e| {
        if s.giving.get_value() || !over_me(&e, head.float) {
            return;
        }
        e.prevent_default();
        if let Some(d) = e.data_transfer() {
            d.set_drop_effect("copy");
        }
        if !hot.get_untracked() {
            hot.set(true);
            if head.float {
                open();
            }
        }
        s.later(quiet, QUIET, cool);
    });
    let dropped = window_event_listener(ev::drop, move |e| {
        if !s.giving.get_value() && over_me(&e, head.float) {
            e.prevent_default();
            s.stop(quiet);
            hot.set(false);
            // Đã nhận file thì để kệ mở, cho người dùng thấy nó nằm đó.
            was.set_value(None);
            take(files_in(e.data_transfer().and_then(|d| d.files())));
        }
    });
    on_cleanup(move || {
        s.stop(quiet);
        dragged.remove();
        dropped.remove();
    });

    // Trình duyệt không tự kéo được file ra khỏi app, nên nhờ Windows.
    let carry = move |e: ev::DragEvent, media: Id| {
        e.prevent_default();
        s.giving.set_value(true);
        spawn_local(async move {
            let went = api::drag_out(&media).await;
            s.giving.try_set_value(false);
            if let Err(e) = went {
                s.app.say(e.0);
            }
        });
    };
    let remove = move |file: Shelved| {
        let Some(nth) = files.with_untracked(|l| l.iter().position(|f| f.media == file.media)) else { return };
        s.app.set_local(|l| l.shelf.retain(|f| f.media != file.media));
        s.offer_undo(t!("Đã bỏ “{}” khỏi kệ", file.name), move || {
            let file = file.clone();
            s.app.set_local(|l| {
                if l.shelf.iter().all(|f| f.media != file.media) {
                    l.shelf.insert(nth.min(l.shelf.len()), file);
                }
            });
        });
    };
    let cell = move |f: Signal<Shelved>| {
        let a = calc(move || f.with(|f| Attach::kept(&f.name, "", &f.media)));
        let name = sig!(f.name);
        let film = calc(move || a.with(Attach::is_video));
        let pic = calc(move || a.with(|a| a.is_image() || a.is_video()));
        let plain = calc(move || !pic.get());
        let (hue, icon) = (calc(move || a.with(|a| file_hue(&a.kind))), calc(move || a.with(sign)));
        view! {
            <div style="position: relative; min-width: 0">
                <button type="button" draggable="true" on:dragstart=move |e| carry(e, f.with_untracked(|f| f.media.clone())) on:click=move |_: ev::MouseEvent| open_kept(s.app, &f.with_untracked(|f| f.media.clone())) aria-label=move || t!("Mở {}", name.get()) title=move || t!("{}. Bấm để mở, hoặc kéo sang app khác", name.get()) style="margin: 0; padding: 0; border: 0; background: transparent; display: block; width: 100%; color: var(--ink-2); text-align: left; cursor: pointer">
                    <span data-hue=at!(hue) style="display: block; height: 78px; box-sizing: border-box; border: 2px solid var(--line-2); border-bottom-width: 4px; border-radius: 13px; overflow: hidden; background: var(--tint)">
                        <Show when=yes!(pic)>
                            <Photo src=sig!(a.src) label=name height="72px" video=film />
                        </Show>
                        <Show when=yes!(plain)>
                            <span style="height: 100%; display: flex; align-items: center; justify-content: center">
                                <Icon icon=icon size=28.0 fill="var(--fill)" stroke="var(--tink)" w=2.0 />
                            </span>
                        </Show>
                    </span>
                    <span style="display: block; margin-top: 4px; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; font: 800 13px/17px Nunito, sans-serif">{txt!(name)}</span>
                </button>
                <button type="button" on:click=move |_: ev::MouseEvent| remove(f.get_untracked()) aria-label=move || t!("Bỏ {} khỏi kệ", name.get()) title=move || t!("Bỏ {} khỏi kệ", name.get()) style="position: absolute; top: -6px; right: -6px; margin: 0; padding: 0; width: 32px; height: 32px; box-sizing: border-box; border: 2px solid var(--line-2); border-radius: 50%; background: var(--paper); display: flex; align-items: center; justify-content: center; cursor: pointer">
                    <Icon icon="x" size=14.0 fill="none" stroke="var(--ink-3)" w=3.0 />
                </button>
            </div>
        }
    };

    let drop_here = calc(move || hot.get() || count.get() == 0);
    let ask = calc(move || if hot.get() { t!("Thả vào đây") } else { t!("Thả file vào đây để giữ tạm") });
    let (edge, bg, ink) = (
        calc(move || if hot.get() { "var(--blue)" } else { "var(--line-2)" }),
        calc(move || if hot.get() { "var(--tint)" } else { "transparent" }),
        calc(move || if hot.get() { "var(--tink)" } else { "var(--ink-3)" }),
    );
    let span = calc(move || if count.get() == 0 { "1 / -1" } else { "auto" });
    let brief = calc(move || match count.get() {
        0 => Brief { text: t!("Kệ đang trống").into(), ..Brief::of(KIND) },
        n => Brief { text: t!("{n} file", n), short: n.to_string(), ..Brief::of(KIND) },
    });
    view! {
        <Pinned kind=KIND brief=brief>
            <WidgetBox title=KIND.label() icon="package" hue="sky" float=head.float pinned=head.pinned on_pin=head.off on_fold=head.fold on_grab=head.grab>
                <div style="max-height: 330px; padding: 7px 7px 0 0; margin: -3px -7px 0 0; overflow-y: auto; scrollbar-width: thin; display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 10px">
                    <Show when=yes!(drop_here)>
                        <button type="button" on:click=move |_: ev::MouseEvent| browse(false, take) style=css!("margin: 0; padding: 0 8px; grid-column: {}; height: 78px; box-sizing: border-box; border: 3px dashed {}; border-radius: 13px; background: {}; font: 800 14px/20px Nunito, sans-serif; color: {}; cursor: pointer", span, edge, bg, ink)>{txt!(ask)}</button>
                    </Show>
                    <Each list=files key=|_, f| f.media.clone() let:f>
                        {cell(f)}
                    </Each>
                </div>
            </WidgetBox>
        </Pinned>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_files_come_first_and_the_same_file_is_never_there_twice() {
        let mut shelf = Vec::new();
        let kept = |name: &str, media: &str| Attach::kept(name, "", media);
        shelve(&mut shelf, &[kept("hop-dong.pdf", "a"), kept("ly-gom.jpg", "b")], 1);
        shelve(&mut shelf, &[kept("LICENSE", "c"), kept("ly-gom.jpg", "b")], 2);
        let names: Vec<&str> = shelf.iter().map(|f| f.name.as_str()).collect();
        assert_eq!(names, ["LICENSE", "ly-gom.jpg", "hop-dong.pdf"]);
        assert_eq!(shelf[1].at, 2);
    }

    #[test]
    fn a_name_on_the_shelf_still_tells_the_kind_of_file() {
        let mut shelf = Vec::new();
        shelve(&mut shelf, &[Attach::kept("quán.v2.JPEG", "image/jpeg", "a")], 1);
        let again = Attach::kept(&shelf[0].name, "", &shelf[0].media);
        assert_eq!((again.label.as_str(), again.is_image()), ("quán.v2", true));
    }
}
