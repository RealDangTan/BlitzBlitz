//! Từ ZetTalk.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn ZetTalk(
    #[prop(into, optional)] compact: Signal<bool>,
    #[prop(into, optional)] lift: Signal<bool>,
    #[prop(into, default = "idle".into())] mood: Signal<&'static str>, // ["idle","happy","wave","think"]
    #[prop(into, default = 356.into())] bubble: Signal<i32>,
    #[prop(into, optional)] on_zet: On,
    #[prop(into, optional)] phone: Signal<bool>,
    children: ChildrenFn,
) -> impl IntoView {
    let pick = move |on_phone: i32, small: i32, big: i32| {
        calc(move || match (phone.get(), compact.get()) {
            (true, _) => on_phone,
            (_, true) => small,
            _ => big,
        })
    };
    let near = calc(move || if phone.get() { 5 } else { 6 });
    let span = calc(move || if phone.get() { "calc(100cqw - 20px)".to_owned() } else { format!("{}px", bubble.get()) });
    let (out, size) = (pick(-76, -90, -253), pick(164, 200, 506));
    let w = calc(move || if compact.get() { 124 } else { 253 });
    let zet = calc(move || if phone.get() { 60.0 } else if compact.get() { 70.0 } else { 138.0 });
    let right = pick(10, 20, 88);
    let bottom = calc(move || match (phone.get(), compact.get()) {
        (true, _) => if lift.get() { 164 } else { 102 },
        (_, true) => if lift.get() { 160 } else { 104 },
        _ => 164,
    });
    view! {
        <div>
            <div style=css!("position: absolute; right: 0; bottom: 0; width: {}px; height: 0", w)>
                <div style=css!("position: absolute; right: {}px; bottom: {}px; width: {}px; height: {}px; box-sizing: border-box; border-radius: 50%; background: var(--sun); border: 3px solid #ffd21f; pointer-events: auto", out, out, size, size) />
                <button type="button" on:click=fire!(on_zet) aria-label=t!("Zét") style=css!("position: absolute; right: {}px; bottom: {}px; padding: 0; background: transparent; border: 0; cursor: pointer; pointer-events: auto", near, near)>
                    <Zet size=zet mood=mood />
                </button>
                <div style=css!("position: absolute; right: {}px; bottom: {}px; width: {}; pointer-events: auto; animation: bz-rise .22s ease", right, bottom, span)>
                    {children()}
                </div>
            </div>
        </div>
    }
}
