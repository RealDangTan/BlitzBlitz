//! Một habit nói trọn trong một câu: "Mình sẽ đọc 1 trang sách, sau khi pha cà phê, để trở thành người đọc sách mỗi ngày."
//! Học từ app Atoms: tạo habit là điền từng chỗ trống của câu này, và muốn sửa chỗ nào thì bấm vào chỗ đó.
use super::FormStep;
use crate::prelude::*;

#[component]
pub fn HabitSentence(
    #[prop(into)] what: Signal<String>,
    /// "lúc 7:00", "sau khi pha cà phê".
    #[prop(into)]
    when: Signal<String>,
    /// "đọc sách mỗi ngày", đứng sau "Mình là người".
    #[prop(into)]
    who: Signal<String>,
    #[prop(into)] hue: Signal<&'static str>,
    /// Chỗ đang điền.
    #[prop(into, optional)]
    at: Signal<Option<FormStep>>,
    /// Bấm vào một chỗ. Không đưa vào thì câu chỉ để đọc, và chỗ nào còn trống thì bỏ khỏi câu.
    #[prop(into, optional)]
    on_pick: On<FormStep>,
) -> impl IntoView {
    let what = calc(move || what.with(|w| mid(w.trim())));
    let gaps = on_pick.is_set();
    let has_when = calc(move || gaps || when.with(|t| !t.trim().is_empty()));
    let has_who = calc(move || gaps || who.with(|t| !t.trim().is_empty()));
    view! {
        <div>
            <p data-hue=at!(hue) style="margin: 0; color: var(--ink); font: 800 20px/1.55 'Baloo 2', Nunito, sans-serif; text-wrap: pretty; overflow-wrap: anywhere">
                {t!("Mình sẽ")}
                " "
                <Blank text=what gap=t!("việc gì") step=FormStep::What at=at on_pick=on_pick />
                <Show when=yes!(has_when)>
                    ", "
                    <Blank text=when gap=t!("khi nào") step=FormStep::When at=at on_pick=on_pick />
                </Show>
                <Show when=yes!(has_who)>
                    ", "
                    {t!("để trở thành người")}
                    " "
                    <Blank text=who gap=t!("thế nào") step=FormStep::Who at=at on_pick=on_pick />
                </Show>
                "."
            </p>
        </div>
    }
}

/// Một chỗ trong câu. Không dùng thẻ `<button>`: nút không chịu xuống dòng giữa chừng như chữ.
#[component]
fn Blank(text: Signal<String>, gap: &'static str, step: FormStep, at: Signal<Option<FormStep>>, on_pick: On<FormStep>) -> impl IntoView {
    let empty = calc(move || text.with(|t| t.trim().is_empty()));
    let shown = calc(move || if empty.get() { gap.to_owned() } else { text.with(|t| t.trim().to_owned()) });
    let on = calc(move || at.get() == Some(step));
    let look = calc(move || {
        let ink = if empty.get() { "color: var(--ink-3); text-decoration: underline dotted 3px var(--line-2)" } else { "color: var(--tink); text-decoration: underline 3px var(--face)" };
        let back = if on.get() { "var(--tint)" } else { "transparent" };
        format!("{ink}; text-underline-offset: 5px; background: {back}; border-radius: 8px; padding: 2px 4px; margin: 0 -4px; -webkit-box-decoration-break: clone; box-decoration-break: clone")
    });
    if !on_pick.is_set() {
        return view! { <span style=at!(look)>{txt!(shown)}</span> }.into_any();
    }
    let key = move |e: ev::KeyboardEvent| {
        if matches!(e.key().as_str(), "Enter" | " ") {
            e.prevent_default();
            on_pick.call(step);
        }
    };
    let current = calc(move || on.get().then_some("step"));
    view! {
        <span role="button" tabindex="0" aria-current=at!(current) on:click=move |_| on_pick.call(step) on:keydown=key style=move || look.get() + "; cursor: pointer; outline-color: var(--blue)">
            {txt!(shown)}
        </span>
    }
    .into_any()
}

/// Tên đứng giữa câu thì chữ đầu viết thường, trừ tên viết tắt như "IELTS".
pub(crate) fn mid(name: &str) -> String {
    let mut all = name.chars();
    let Some(first) = all.next() else { return String::new() };
    if all.clone().next().is_some_and(char::is_uppercase) { name.to_owned() } else { first.to_lowercase().chain(all).collect() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_fits_in_the_middle_of_a_sentence() {
        assert_eq!(mid("Đọc 1 trang sách"), "đọc 1 trang sách");
        assert_eq!(mid("IELTS 10 phút"), "IELTS 10 phút");
        assert_eq!(mid(""), "");
    }
}
