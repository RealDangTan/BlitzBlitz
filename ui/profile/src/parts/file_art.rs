//! Từ FileArt.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn FileArt(
    #[prop(into)] f: Signal<Look>,
    #[prop(into, optional)] playing: Signal<bool>,
    #[prop(into, optional)] on_play: On,
) -> impl IntoView {
    let broken = RwSignal::new(String::new());
    let src = calc(move || f.with(|f| f.src.clone()));
    let has_src = calc(move || !src.get().is_empty() && src.get() != broken.get());
    let part = calc(move || if playing.get() { 72.0 } else { 40.0 });
    let bg = calc(move || f.with(|f| if f.bg.is_empty() { "var(--paper)".to_owned() } else { f.bg.clone() }));
    let bare = calc(move || !has_src.get() && f.with(|f| f.is_bare()));
    view! {
        <div>
            <Show when=yes!(f.art)>
                <Pic art=sig!(f.art) />
            </Show>
            <Show when=yes!(has_src)>
                <img alt="" src=at!(src) draggable="false" on:error=move |_| broken.set(src.get_untracked()) style="display: block; width: 100%; height: auto; max-height: 420px; object-fit: cover" />
            </Show>
            <Show when=yes!(f.md)>
                <NotePreview text=sig!(f.md) bg=bg />
            </Show>
            <Show when=yes!(f.colors)>
                <div style="height: 118px; display: flex">
                    <Each list=sig!(f.colors) key=|i, _| i let:c>
                        <span style=css!("flex: 1; background: {}", c) />
                    </Each>
                </div>
            </Show>
            <Show when=yes!(f.sound)>
                <div style="padding: 18px 16px; background: var(--leaf); display: flex; align-items: center; gap: 12px">
                    <span style="flex: none">
                        <PlayButton on=playing on_press=on_play />
                    </span>
                    <span style="flex: 1; min-width: 0">
                        <SoundWave part=part />
                    </span>
                </div>
            </Show>
            <Show when=yes!(f.page)>
                <div style="padding: 18px 26px 0; background: var(--sun)">
                    <div style="background: var(--paper); border: 2px solid #e0a800; border-bottom: 0; border-radius: 10px 10px 0 0; padding: 14px 14px 18px; display: flex; flex-direction: column; gap: 7px">
                        <div style="width: 56%; height: 12px; border-radius: 6px; background: var(--ink)" />
                        <div style="width: 38%; height: 7px; border-radius: 4px; background: #ff8a65" />
                        <div style="height: 6px" />
                        <div style="height: 6px; border-radius: 3px; background: var(--line-3)" />
                        <div style="height: 6px; border-radius: 3px; background: var(--line-3)" />
                        <div style="width: 72%; height: 6px; border-radius: 3px; background: var(--line-3)" />
                    </div>
                </div>
            </Show>
            <Show when=yes!(bare)>
                <div data-hue="gray" style="height: 118px; background: var(--tint); display: flex; align-items: center; justify-content: center">
                    <Icon icon="file" size=44.0 fill="#ffffff" stroke="var(--edge)" w=1.8 />
                </div>
            </Show>
        </div>
    }
}
