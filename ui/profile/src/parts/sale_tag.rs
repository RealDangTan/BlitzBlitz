//! Từ SaleTag.dc.html của bản vẽ. Miếng dán bớt giá.
use crate::prelude::*;

/// Hình bông hoa mười sáu cánh, dùng cho miếng dán bớt giá và cho huy hiệu.
pub(super) const SEAL: &str = include_str!("art/seal.txt");

#[component]
pub fn SaleTag(#[prop(into)] text: Signal<String>, #[prop(default = 64)] size: u32) -> impl IntoView {
    view! {
        <span style=format!("position: relative; display: flex; align-items: center; justify-content: center; width: {size}px; height: {size}px; color: #4a3500; font: 800 {}px/1 'Baloo 2', Nunito, sans-serif", size * 32 / 100)>
            <svg aria-hidden="true" width="100%" height="100%" viewBox="0 0 100 106" style="position: absolute; inset: 0; overflow: visible">
                <path d={SEAL} transform="translate(0 6)" fill="#e0a800" />
                <path d={SEAL} fill="#ffd21f" stroke="#ffffff" stroke-width="3" />
            </svg>
            <span style="position: relative; padding-top: 2px">{txt!(text)}</span>
        </span>
    }
}
