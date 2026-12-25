//! Từ TagList.dc.html của bản vẽ.
use crate::prelude::*;
use blitz_core::Tag;

#[component]
pub fn TagList(
    #[prop(into, optional)] tags: Signal<Vec<Tag>>,
    #[prop(into, default = 2.0.into())] max: Signal<f64>,
    /// Màu chữ, khi các tag nằm trên giấy màu.
    #[prop(into, default = "var(--ink-3)".into())]
    ink: Signal<&'static str>,
) -> impl IntoView {
    let few = calc(move || tags.with(|t| t.iter().take(max.get() as usize).cloned().collect::<Vec<_>>()));
    let more = calc(move || match tags.with(Vec::len).saturating_sub(max.get() as usize) {
        0 => String::new(),
        rest => format!("+{rest}"),
    });
    let say = calc(move || tags.with(|t| format!("Tag: {}", t.iter().map(|g| g.name.as_str()).collect::<Vec<_>>().join(", "))));
    view! {
        <div>
            <span aria-label=at!(say) style=css!("min-width: 0; max-width: 100%; display: flex; align-items: center; gap: 10px; color: {}; font-weight: 800; font-size: 13px; line-height: 1.2", ink)>
                <Each list=few key=|_, g| g.id.clone() let:g>
                    <span data-hue=at!(g.hue) style="flex: 0 1 auto; min-width: 34px; display: flex; align-items: center; gap: 4px">
                        <Icon icon=sig!(g.icon) size=14.0 fill="var(--fill)" stroke="var(--tink)" w=2.2 />
                        <span style="min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap">
                            <span>{txt!(g.name)}</span>
                        </span>
                    </span>
                </Each>
                <Show when=yes!(more)>
                    <span style="flex: none">
                        <span>{txt!(more)}</span>
                    </span>
                </Show>
            </span>
        </div>
    }
}
