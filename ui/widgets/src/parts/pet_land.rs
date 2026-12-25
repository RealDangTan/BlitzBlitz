//! Từ PetLand.dc.html của bản vẽ. Bản 0.1 chỉ có Đồng Lá Non, vẽ thành dải ngang dính vào mép phải.
use crate::prelude::*;
use blitz_core::isle::MEADOW_NAME;

#[component]
pub fn PetLand(#[prop(into, default = 120.0.into())] h: Signal<f64>) -> impl IntoView {
    view! {
        <div>
            <svg role="img" aria-label=t!(MEADOW_NAME) viewBox="0 0 260 120" preserveAspectRatio="xMaxYMax meet" width="100%" height=at!(h) style="display: block; border-radius: 14px; background: #d8f3ff" inner_html=include_str!("art/pet-land.svg") />
        </div>
    }
}
