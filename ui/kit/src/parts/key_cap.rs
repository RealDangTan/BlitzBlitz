//! Từ KeyCap.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn KeyCap(
    #[prop(into)] label: Signal<String>,
    /// Phím nhỏ và nhạt, để nhắc bên cạnh thứ khác.
    #[prop(into, optional)] small: Signal<bool>,
) -> impl IntoView {
    let look = move || {
        if small.get() {
            "display: block; min-width: 24px; height: 25px; box-sizing: border-box; padding: 0 6px; border: 2px solid var(--line); border-bottom-width: 4px; border-radius: 8px; background: var(--page); color: var(--ink-3); font: 800 13px/19px Nunito, sans-serif; text-align: center; white-space: nowrap"
        } else {
            "display: block; min-width: 36px; height: 36px; box-sizing: border-box; padding: 0 10px; border: 2px solid var(--line-2); border-bottom-width: 5px; border-radius: 10px; background: var(--paper); color: var(--ink); font: 800 14px/29px Nunito, sans-serif; text-align: center; white-space: nowrap"
        }
    };
    view! {
        <div>
            <kbd style=look>
                <span>{move || label.with(|l| crate::keys::cap(l).to_owned())}</span>
            </kbd>
        </div>
    }
}
