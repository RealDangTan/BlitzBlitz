//! Từ InkRow.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn InkRow(
    #[prop(into, default = "#23284a".into())] ink: Signal<String>,
    #[prop(into, optional)] on_pick: On<String>,
    #[prop(into, optional)] phone: Signal<bool>,
) -> impl IntoView {
    // Trên điện thoại các chấm chia đều bề ngang, nên máy hẹp thì chúng sít lại chứ không tràn.
    let fill = calc(move || if phone.get() { "width: 100%" } else { "" });
    let cell = calc(move || if phone.get() { "flex: 1 1 0; min-width: 0; display: flex; justify-content: center" } else { "display: flex" });
    // Mực của app, như màu có sẵn của mũi tên, thì không phải là màu tự chọn.
    let ready = |i: &str| INKS.iter().any(|(c, _)| *c == i) || crate::thing::pen(i) != i;
    let own = calc(move || ink.with(|i| if ready(i) { String::new() } else { i.clone() }));
    let from = calc(move || ink.with(|i| if i.is_empty() { INKS[0].0.to_owned() } else { i.clone() }));
    view! {
        <div>
            <span role="group" aria-label=t!("Màu mực") style=css!("display: flex; {}", fill)>
                {INKS.map(|(c, _)| view! { <span style=at!(cell)><InkDot ink=c on=calc(move || ink.with(|i| i == c)) on_press=move |_| on_pick.call(c.to_owned()) phone=phone /></span> })}
                <span style=at!(cell)><FreeColor own=own from=from on_pick=on_pick dot=true phone=phone /></span>
            </span>
        </div>
    }
}
