//! Từ WinsView.dc.html của bản vẽ. Cả trang Thành tích: kệ đang khoe, cái đang xem, rồi mọi huy hiệu theo nhóm.
use crate::prelude::*;

/// Một nhóm huy hiệu.
#[derive(Clone, Debug, PartialEq)]
pub struct WinGroup {
    pub title: &'static str,
    pub note: String,
    pub items: Vec<MedalLook>,
}

#[component]
pub fn WinsView(
    #[prop(into)] groups: Signal<Vec<WinGroup>>,
    #[prop(into)] shelf: Signal<Vec<MedalLook>>,
    /// Kệ có mấy chỗ.
    #[prop(into)]
    room: Signal<usize>,
    /// Cái đang xem. Điện thoại xem trong một tấm trượt, nên không vẽ ở đây.
    #[prop(into)]
    now: Signal<WinTold>,
    #[prop(into, optional)] swap: Signal<bool>,
    #[prop(optional)] phone: bool,
    #[prop(into, optional)] on_open: On<Id>,
    /// Bấm một cái trên kệ: để xem, hoặc để nhường chỗ khi `swap`.
    #[prop(into, optional)]
    on_shelf: On<Id>,
    #[prop(into, optional)] on_stop: On,
    #[prop(into, optional)] on_pin: On,
) -> impl IntoView {
    let (pad, gap, head, cols, size) = if phone { ("14px 14px 96px", 24, 23, 3, 72) } else { ("22px 28px 44px", 30, 26, 6, 88) };
    view! {
        <div>
            <div style=format!("width: 100%; box-sizing: border-box; padding: {pad}; color: var(--ink); font-family: Nunito, sans-serif")>
                <div style="display: flex; align-items: stretch; gap: 20px">
                    <div style="flex: 1; min-width: 0">
                        <WinShelf list=shelf room=room swap=swap phone=phone on_press=on_shelf on_stop={on_stop} {..} style="height: 100%" />
                    </div>
                    {(!phone).then(|| view! {
                        <section aria-label=t!("Thành tích đang xem") style="flex: none; width: 350px; box-sizing: border-box; padding: 20px 22px 22px; border: 2px solid var(--line); border-bottom-width: 7px; border-radius: 24px; background: var(--paper); display: flex; align-items: center">
                            <WinDetail x=now on_pin={on_pin} {..} style="width: 100%" />
                        </section>
                    })}
                </div>
                <Each list=groups key=|_, g| g.title let:g>
                    <section aria-label=g.with_untracked(|g| g.title) style=format!("margin-top: {gap}px")>
                        <div style="display: flex; flex-wrap: wrap; align-items: baseline; gap: 0 12px">
                            <h2 style=format!("margin: 0; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; font-size: {head}px; line-height: 1.25")>
                                {txt!(g.title)}
                            </h2>
                            <span style="font-size: 16px; line-height: 1.4; font-weight: 700; color: var(--ink-2)">{txt!(g.note)}</span>
                        </div>
                        <div style=format!("margin: 8px -6px 0; display: grid; grid-template-columns: repeat({cols}, minmax(0, 1fr)); gap: 6px 4px")>
                            <Each list=sig!(g.items) key=|_, x| x.id.clone() let:x>
                                <WinMedal x=x size=size on=calc(move || !phone && now.with(|n| x.with(|x| n.look.id == x.id))) on_press=move |_| on_open.call(x.with_untracked(|x| x.id.clone())) />
                            </Each>
                        </div>
                    </section>
                </Each>
            </div>
        </div>
    }
}
