//! D22. Nút nhạc: bài đang phát ở app nghe nhạc của máy, và ba nút lùi, phát, tới.

use super::{Brief, Pinned};
use crate::desk::State;
use crate::prelude::*;
use blitz_core::wire::{Dial, Song, WidgetKind};
use std::time::Duration;

const KIND: WidgetKind = WidgetKind::Music;
/// Windows không báo khi đổi bài, nên widget hỏi lại theo nhịp này.
const AGAIN: Duration = Duration::from_secs(3);
/// Vừa bấm nút xong thì đợi chừng này mili giây cho app nhạc kịp đổi rồi mới hỏi.
const SETTLE: u64 = 400;

#[component]
pub fn MusicPin() -> impl IntoView {
    let s = State::here();
    let song = RwSignal::new(None::<Song>);
    let busy = StoredValue::new(false);
    let ask = move || {
        // Lần hỏi trước chưa xong thì thôi, không xếp hàng thêm.
        if busy.try_get_value() != Some(false) {
            return;
        }
        busy.set_value(true);
        spawn_local(async move {
            let now = api::song().await.ok().flatten();
            // Widget có thể đã tắt trong lúc đợi.
            if busy.try_update_value(|b| *b = false).is_some() && song.with_untracked(|was| *was != now) {
                song.set(now);
            }
        });
    };
    // Màn hình nào cũng dựng widget này, nhưng chỉ nơi đang vẽ nó mới hỏi.
    let here = Memo::new(move |_| s.pin(KIND, 1).is_some());
    Effect::new(move |_| {
        if here.get() {
            ask();
            let beat = set_interval_with_handle(ask, AGAIN);
            on_cleanup(move || beat.iter().for_each(IntervalHandle::clear));
        }
    });
    let press = move |what: Dial| {
        move |_: ev::MouseEvent| {
            if what == Dial::Toggle {
                // Đổi hình ngay cho khỏi thấy trễ. App nhạc không nghe thì lần hỏi sau sửa lại.
                song.update(|n| n.iter_mut().for_each(|n| n.on = !n.on));
            }
            spawn_local(async move {
                if let Err(e) = api::dial(what).await {
                    s.app.say(e.0);
                }
                if !s.gone() {
                    s.later("song", SETTLE, ask);
                }
            });
        }
    };

    let of = move |f: fn(&Song) -> String| Memo::new(move |_| song.with(|n| n.as_ref().map(f).unwrap_or_default()));
    let (title, artist, cover) = (of(|n| n.title.clone()), of(|n| n.artist.clone()), of(|n| n.cover.clone()));
    let can = move |f: fn(&Song) -> bool| calc(move || song.with(|n| n.as_ref().is_some_and(f)));
    let (shown, on) = (can(|_| true), can(|n| n.on));
    let (no_prev, no_next) = (can(|n| !n.can_prev), can(|n| !n.can_next));
    let bare = calc(move || cover.with(String::is_empty));
    let act = calc(move || if on.get() { t!("Tạm dừng nhạc") } else { t!("Phát nhạc") });
    let sign = calc(move || if on.get() { "pause" } else { "play" }.to_owned());
    let brief = calc(move || Brief { text: title.get(), ..Brief::of(KIND) });
    let head = s.head(KIND);
    let grab = head.grab;
    let step = move |icon: &'static str, label: &'static str, what: Dial, off: Signal<bool>| {
        let dim = calc(move || if off.get() { "opacity: .35; cursor: default" } else { "cursor: pointer" });
        view! {
            <button type="button" on:click=press(what) aria-label=label title=label prop:disabled=move || off.get() style=css!("margin: 0; padding: 0; border: 0; background: transparent; width: 40px; height: 40px; display: flex; align-items: center; justify-content: center; {}", dim)>
                <Icon icon=icon size=22.0 fill="none" stroke="var(--ink-2)" w=3.0 />
            </button>
        }
    };
    view! {
        <Pinned kind=KIND brief=brief shown=shown>
            <section data-widget=KIND.label() data-hue="pink" title=t!("Kéo để dời chỗ") on:pointerdown=fire!(grab) style="width: 100%; box-sizing: border-box; padding: 12px; background: var(--paper); border: 2px solid var(--line-2); border-bottom: 6px solid var(--line-2); border-radius: 22px; display: flex; align-items: center; gap: 13px; color: var(--ink); cursor: grab; touch-action: none">
                <span style="flex: none; width: 84px; height: 84px; border-radius: 16px; overflow: hidden; background: var(--light); display: flex; align-items: center; justify-content: center">
                    <Show when=yes!(bare)>
                        <Icon icon="eighth-notes" size=38.0 fill="var(--fill)" stroke="var(--tink)" w=2.0 />
                    </Show>
                    <Show when=yes!(cover)>
                        <img src=at!(cover) alt="" draggable="false" style="display: block; width: 100%; height: 100%; object-fit: cover" />
                    </Show>
                </span>
                <div style="flex: 1; min-width: 0">
                    <div style="white-space: nowrap; overflow: hidden; text-overflow: ellipsis; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; font-size: 18px; line-height: 1.15">
                        <span>{txt!(title)}</span>
                    </div>
                    <Show when=yes!(artist)>
                        <div style="white-space: nowrap; overflow: hidden; text-overflow: ellipsis; font: 800 14px/19px Nunito, sans-serif; color: var(--ink-3)">
                            <span>{txt!(artist)}</span>
                        </div>
                    </Show>
                    <div style="margin-top: 5px; display: flex; align-items: center; gap: 6px">
                        {step("chevron-left", t!("Bài trước"), Dial::Prev, no_prev)}
                        <button type="button" on:click=press(Dial::Toggle) aria-label=at!(act) title=at!(act) style="margin: 0; width: 44px; height: 44px; padding: 0; box-sizing: border-box; border: 2px solid var(--edge); border-bottom-width: 5px; border-radius: 15px; background: var(--face); display: flex; align-items: center; justify-content: center; cursor: pointer">
                            <Icon icon=sign size=21.0 fill="var(--hink)" stroke="var(--hink)" w=2.0 />
                        </button>
                        {step("chevron-right", t!("Bài sau"), Dial::Next, no_next)}
                        <span style="flex: 1" />
                        <IconButton icon="minus" label=t!("Thu nhỏ {}", KIND.label()) kind="plain" size=36.0 glyph=18.0 w=2.6 on_press=head.fold />
                        <IconButton icon="x" label=t!("Bỏ ghim {}", KIND.label()) kind="plain" size=36.0 glyph=18.0 w=2.4 on_press=head.off />
                    </div>
                </div>
            </section>
        </Pinned>
    }
}
