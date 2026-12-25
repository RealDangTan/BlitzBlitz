//! Từ FileThumb.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn FileThumb(
    #[prop(into)] f: Signal<Look>,
    #[prop(into, default = 28.0.into())] mark: Signal<f64>,
) -> impl IntoView {
    let broken = RwSignal::new(String::new());
    let src = calc(move || f.with(|f| f.src.clone()));
    let has_src = calc(move || !src.get().is_empty() && src.get() != broken.get());
    let hue = calc(move || f.with(|f| kind_hue(&f.kind)));
    let sign = calc(move || {
        if has_src.get() || f.with(|f| !f.art.is_empty() || !f.colors.is_empty() || f.page) { "" } else { f.with(|f| kind_icon(&f.kind)) }
    });
    view! {
        <div>
            <div data-hue=at!(hue) style="width: 100%; height: 100%; overflow: hidden; background: var(--tint)">
                <Show when=yes!(f.art)>
                    <Pic art=sig!(f.art) height="100%" {..} style="height: 100%" />
                </Show>
                <Show when=yes!(has_src)>
                    <img alt="" src=at!(src) draggable="false" on:error=move |_| broken.set(src.get_untracked()) style="display: block; width: 100%; height: 100%; object-fit: cover" />
                </Show>
                <Show when=yes!(f.colors)>
                    <div style="height: 100%; display: flex">
                        <Each list=sig!(f.colors) key=|i, _| i let:c>
                            <span style=css!("flex: 1; background: {}", c) />
                        </Each>
                    </div>
                </Show>
                <Show when=yes!(f.page)>
                    <div style="height: 100%; box-sizing: border-box; padding: 16% 20% 0">
                        <div style="height: 100%; box-sizing: border-box; border: 2px solid #e0a800; border-bottom: 0; border-radius: 7px 7px 0 0; background: var(--paper); padding: 14% 12% 0; display: flex; flex-direction: column; gap: 9%">
                            <span style="width: 62%; height: 9%; max-height: 10px; border-radius: 5px; background: var(--ink)" />
                            <span style="width: 42%; height: 6%; max-height: 7px; border-radius: 4px; background: #ff8a65" />
                            <span style="height: 5%; max-height: 6px; border-radius: 3px; background: var(--line-3)" />
                            <span style="height: 5%; max-height: 6px; border-radius: 3px; background: var(--line-3)" />
                        </div>
                    </div>
                </Show>
                <Show when=yes!(sign)>
                    <div style="height: 100%; display: flex; align-items: center; justify-content: center">
                        <Icon icon=sign size=mark fill="var(--fill)" stroke="var(--tink)" w=2.0 />
                    </div>
                </Show>
            </div>
        </div>
    }
}
