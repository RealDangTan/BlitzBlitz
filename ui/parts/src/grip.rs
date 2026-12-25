//! Từ Grip.dc.html của bản vẽ: sáu chấm ở đầu một Section, để biết là cầm vào đó dời được.
use crate::prelude::*;

#[component]
pub fn Grip(#[prop(into)] label: Signal<String>) -> impl IntoView {
    view! {
        <div>
            <span role="img" data-grip aria-label=at!(label) title=at!(label) style="display: block; width: 10px; height: 18px">
                <svg aria-hidden="true" width="10" height="18" viewBox="0 0 10 18" style="display: block; fill: currentColor; opacity: .62">
                    <path d={"M.3 3a1.7 1.7 0 1 0 3.4 0 1.7 1.7 0 1 0-3.4 0zM6.3 3a1.7 1.7 0 1 0 3.4 0 1.7 1.7 0 1 0-3.4 0zM.3 9a1.7 1.7 0 1 0 3.4 0 1.7 1.7 0 1 0-3.4 0zM6.3 9a1.7 1.7 0 1 0 3.4 0 1.7 1.7 0 1 0-3.4 0zM.3 15a1.7 1.7 0 1 0 3.4 0 1.7 1.7 0 1 0-3.4 0zM6.3 15a1.7 1.7 0 1 0 3.4 0 1.7 1.7 0 1 0-3.4 0z"} />
                </svg>
            </span>
        </div>
    }
}
