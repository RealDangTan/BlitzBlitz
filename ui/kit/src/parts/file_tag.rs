//! Từ FileTag.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn FileTag(
    #[prop(into, default = "JPG".into())] kind: Signal<String>, // ["JPG","PNG","FIG","MD","MP4","M4A","PDF","SVG","BOARD"]
) -> impl IntoView {
    let hue = calc(move || file_hue(&kind.get()));
    view! {
        <div>
            <span data-hue=at!(hue) style="display: block; width: max-content; padding: 4px 8px; border-radius: 8px; background: var(--face); color: var(--hink); font-size: 12px; line-height: 1; font-weight: 800">
                <span>{txt!(kind)}</span>
            </span>
        </div>
    }
}

/// Màu của một loại file, viết hoa như trên nhãn: `JPG`, `MD`, `BOARD`...
pub fn file_hue(kind: &str) -> &'static str {
    match kind {
        "JPG" | "PNG" => "coral",
        "FIG" | "SVG" => "grape",
        "MP4" => "pink",
        "M4A" | "BOARD" => "mint",
        "PDF" => "yellow",
        _ => "sky",
    }
}
