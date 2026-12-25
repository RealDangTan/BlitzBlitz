//! Từ ResultsView.dc.html của bản vẽ. Mọi kết quả đã ghi. Desktop mở câu chuyện ngay bên phải (`children`), điện thoại
//! mở sang trang riêng.
use crate::prelude::*;

/// Một kết quả trong danh sách, sẵn để vẽ.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ResultLine {
    pub id: Id,
    pub text: String,
    /// Project và lúc làm xong.
    pub from: String,
    pub look: Look,
    pub cv: bool,
    /// Đang hiện trên Main.
    pub pin: bool,
}

#[component]
pub fn ResultsView(
    #[prop(into)] list: Signal<Vec<ResultLine>>,
    /// Chữ trên các tab, và tab đang mở.
    #[prop(into)]
    tabs: Signal<Vec<String>>,
    #[prop(into, optional)] tab: Signal<usize>,
    /// Kết quả đang mở ở bên phải.
    #[prop(into, optional)]
    open: Signal<Id>,
    /// Có câu chuyện để hiện ở bên phải.
    #[prop(into, optional)]
    side: Signal<bool>,
    #[prop(optional)] phone: bool,
    #[prop(into, optional)] on_tab: On<usize>,
    #[prop(into, optional)] on_open: On<Id>,
    children: ChildrenFn,
) -> impl IntoView {
    let (all, pad, left, scroll) = if phone { ("auto", "14px 12px 96px", "1", "") } else { ("100%", "18px 26px 24px", "0 0 456px", "flex: 1; min-height: 0; overflow: auto") };
    let children = StoredValue::new(children);
    let side = calc(move || !phone && side.get());
    view! {
        <div>
            <div style=format!("width: 100%; height: {all}; box-sizing: border-box; padding: {pad}; display: flex; gap: 20px; color: var(--ink); font-family: Nunito, sans-serif")>
                <div style=format!("flex: {left}; min-width: 0; min-height: 0; display: flex; flex-direction: column")>
                    <div style="flex: none; margin-bottom: 10px; display: flex; flex-wrap: wrap; gap: 7px">
                        <Each list=calc(move || tabs.get().into_iter().enumerate().collect::<Vec<_>>()) key=|i, _| i let:t>
                            <Chip label=calc(move || t.with(|t| t.1.clone())) icon="" on=calc(move || tab.get() == t.with(|t| t.0)) on_press=move |_| on_tab.call(t.with_untracked(|t| t.0)) />
                        </Each>
                    </div>
                    <div style=format!("{scroll}; display: flex; flex-direction: column; gap: 4px")>
                        <Each list=list key=|_, r| r.id.clone() let:r>
                            <ResultCard big=false text=sig!(r.text) from=sig!(r.from) look=sig!(r.look) cv=sig!(r.cv) pin=sig!(r.pin) on=calc(move || !phone && r.with(|r| open.with(|o| *o == r.id))) on_press=move |_| on_open.call(r.with_untracked(|r| r.id.clone())) />
                        </Each>
                        <div style="margin-top: 12px; padding: 12px 16px 12px 8px; border-radius: 18px; background: var(--sun); display: flex; align-items: center; gap: 10px; color: var(--sun-ink); font-size: 15px; line-height: 1.45; font-weight: 700">
                            <Zet size=58.0 mood="idle" />
                            <span style="flex: 1; min-width: 0">
                                {t!("Xong một việc từ nửa ngày trở lên, hoặc khép một project, mình sẽ hỏi bạn một câu rồi cất vào đây.")}
                            </span>
                        </div>
                    </div>
                </div>
                <Show when=yes!(side)>
                    <section aria-label=t!("Kết quả đang xem") style="flex: 1; min-width: 0; min-height: 0; box-sizing: border-box; padding: 20px 26px 18px; border: 2px solid var(--line); border-bottom-width: 7px; border-radius: 24px; background: var(--paper); overflow: auto">
                        {move || children.with_value(|c| c())}
                    </section>
                </Show>
            </div>
        </div>
    }
}
