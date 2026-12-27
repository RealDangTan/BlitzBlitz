//! Từ ToolArt.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn ToolArt(
    #[prop(into, default = "pen".into())] art: Signal<&'static str>, // ["select","pen","note","shape","text","arrow","stamp","image","task","habit","section"]
) -> impl IntoView {
    view! {
        <div>
            <div style="height: 62px">
                <Show when=move || art.get() == "select">
                    <svg aria-hidden="true" width="46" height="62" viewBox="0 0 46 62" style="display: block; overflow: visible">
                        <path d={"M9 7v42l10.5-9 7 15 8-3.8-7-14.7H42z"} fill="#1a3fa8" transform="translate(0 5)" />
                        <path d={"M9 7v42l10.5-9 7 15 8-3.8-7-14.7H42z"} fill="var(--blue)" />
                    </svg>
                </Show>
                <Show when=move || art.get() == "pen">
                    <svg aria-hidden="true" width="34" height="62" viewBox="0 0 34 62" style="display: block; overflow: visible" inner_html=include_str!("art/tool-art-is-pen.svg") />
                </Show>
                <Show when=move || art.get() == "note">
                    <svg aria-hidden="true" width="62" height="62" viewBox="0 0 62 62" style="display: block; overflow: visible" inner_html=include_str!("art/tool-art-is-note.svg") />
                </Show>
                <Show when=move || art.get() == "shape">
                    <svg aria-hidden="true" width="62" height="62" viewBox="0 0 62 62" style="display: block; overflow: visible" inner_html=include_str!("art/tool-art-is-shape.svg") />
                </Show>
                <Show when=move || art.get() == "text">
                    <svg aria-hidden="true" width="54" height="62" viewBox="0 0 54 62" style="display: block; overflow: visible">
                        <text x={"27"} y="53" text-anchor="middle" font-family="'Baloo 2', sans-serif" font-weight="800" font-size="48" fill="var(--line-2)">
                            "Aa"
                        </text>
                        <text x={"27"} y="49" text-anchor="middle" font-family="'Baloo 2', sans-serif" font-weight="800" font-size="48" fill="var(--ink)">
                            "Aa"
                        </text>
                    </svg>
                </Show>
                <Show when=move || art.get() == "arrow">
                    <svg aria-hidden="true" width="56" height="62" viewBox="0 0 56 62" style="display: block; overflow: visible" inner_html=include_str!("art/tool-art-is-arrow.svg") />
                </Show>
                <Show when=move || art.get() == "stamp">
                    <svg aria-hidden="true" width="62" height="62" viewBox="0 0 62 62" style="display: block; overflow: visible" inner_html=include_str!("art/tool-art-is-stamp.svg") />
                </Show>
                <Show when=move || art.get() == "image">
                    <svg aria-hidden="true" width="60" height="62" viewBox="0 0 60 62" style="display: block; overflow: visible" inner_html=include_str!("art/tool-art-is-image.svg") />
                </Show>
                <Show when=move || art.get() == "task">
                    <svg aria-hidden="true" width="66" height="62" viewBox="0 0 66 62" style="display: block; overflow: visible" inner_html=include_str!("art/tool-art-is-task.svg") />
                </Show>
                <Show when=move || art.get() == "habit">
                    <svg aria-hidden="true" width="62" height="62" viewBox="0 0 62 62" style="display: block; overflow: visible" inner_html=include_str!("art/tool-art-is-habit.svg") />
                </Show>
                <Show when=move || art.get() == "section">
                    <svg aria-hidden="true" width="66" height="62" viewBox="0 0 66 62" style="display: block; overflow: visible" inner_html=include_str!("art/tool-art-is-section.svg") />
                </Show>
            </div>
        </div>
    }
}
