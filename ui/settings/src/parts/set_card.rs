//! Từ SetCard.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn SetCard(
    #[prop(into)] title: Signal<String>,
    #[prop(into, optional)] rows: Signal<Vec<Line>>,
    /// Phía trên đã có thứ khác, nên dòng đầu cũng cần đường kẻ.
    #[prop(into, optional)] follow: Signal<bool>,
    #[prop(into, optional)] phone: Signal<bool>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let side = calc(move || if phone.get() { 14 } else { 20 });
    let has_title = calc(move || !title.with(String::is_empty));
    let list = calc(move || {
        let ruled = |(i, r): (usize, Line)| Line { line: i > 0 || follow.get(), ..r };
        rows.get().into_iter().enumerate().map(ruled).collect::<Vec<_>>()
    });
    view! {
        <div>
            <section style="width: 100%">
                <Show when=yes!(has_title)>
                    <h3 style="margin: 0 0 10px; font-size: 20px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.15; color: var(--ink)">
                        <span>{txt!(title)}</span>
                    </h3>
                </Show>
                <div style=css!("box-sizing: border-box; background: var(--paper); border: 2px solid var(--line); border-bottom: 5px solid var(--line); border-radius: 22px; padding: 4px {}px", side)>
                    {children.map(|c| c())}
                    <Each list=list key=|i, _| i let:r>
                        <SetRow row=r phone=phone />
                    </Each>
                </div>
            </section>
        </div>
    }
}
