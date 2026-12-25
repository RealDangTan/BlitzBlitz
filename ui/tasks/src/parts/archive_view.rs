//! Từ ArchiveView.dc.html của bản vẽ.
use crate::prelude::*;

/// Một việc đã xong.
#[derive(Clone, Debug, Default, PartialEq, serde::Deserialize)]
#[serde(default)]
pub struct DoneLine {
    pub id: Id,
    pub title: String,
    pub result: String,
    pub art: String,
    pub place: String,
    /// Chỉ có ở nhóm "Trước đó", nơi các việc xong ở nhiều ngày khác nhau.
    pub day: String,
    #[serde(deserialize_with = "kit::view::word")]
    pub hue: Word,
    /// Việc lớn mà chưa có kết quả thì có nút mời ghi.
    pub big: bool,
}

/// Các việc xong trong cùng một ngày, đã chia sẵn vào từng cột.
#[derive(Clone, Debug, Default, PartialEq, serde::Deserialize)]
#[serde(default)]
pub struct DoneGroup {
    pub id: String,
    /// Trống là nhóm "Trước đó".
    pub day: String,
    pub wd: String,
    pub title: String,
    pub count: String,
    #[serde(deserialize_with = "kit::view::word")]
    pub hue: Word,
    pub cols: Vec<Vec<DoneLine>>,
    /// Còn nhóm khác bên dưới, để đường nối chạy tiếp.
    pub more: bool,
}

#[component]
pub fn ArchiveView(
    /// Trống thì không hiện dòng đầu.
    #[prop(into)]
    title: Signal<String>,
    #[prop(into)] filters: Signal<Vec<FilterChip>>,
    #[prop(into)] groups: Signal<Vec<DoneGroup>>,
    #[prop(into, optional)] empty_title: Signal<String>,
    #[prop(into, optional)] empty_text: Signal<String>,
    #[prop(into, optional)] on_filter: On<String>,
    #[prop(into, optional)] on_toggle: On<Id>,
    #[prop(into, optional)] on_open: On<Id>,
    #[prop(into, optional)] on_ask: On<Id>,
    #[prop(into, optional)] phone: Signal<bool>,
) -> impl IntoView {
    let desk = calc(move || !phone.get());
    let pad = calc(move || if phone.get() { "14px 12px 48px" } else { "20px 22px 60px" });
    let empty = calc(move || groups.with(Vec::is_empty));
    let path = |g: Signal<DoneGroup>| calc(move || if g.with(|g| g.more) { "var(--line)" } else { "transparent" });
    let card = move |t: Signal<DoneLine>| {
        view! {
            <div data-task=at!(t.id)>
                <DoneCard title=sig!(t.title) result=sig!(t.result) art=sig!(t.art) place=sig!(t.place) day=sig!(t.day) hue=sig!(t.hue) big=sig!(t.big)
                    on_toggle=row_on(on_toggle, t, |t| &t.id) on_open=row_on(on_open, t, |t| &t.id) on_ask=row_on(on_ask, t, |t| &t.id) />
            </div>
        }
    };
    view! {
        <div>
            <div data-scroll style="position: absolute; inset: 0; overflow: auto; box-sizing: border-box; background: var(--page)">
                <div style=css!("box-sizing: border-box; padding: {}", pad)>
                    <div style="min-height: 44px; display: flex; flex-wrap: wrap; align-items: center; gap: 8px 14px; margin-bottom: 18px">
                        <div style="flex: 1; min-width: 200px; font-size: 21px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.15">
                            <span>{txt!(title)}</span>
                        </div>
                        <div data-chips role="group" aria-label=t!("Lọc") style="display: flex; gap: 6px">
                            <Each list=filters key=|_, f| f.key.clone() let:f>
                                <Chip label=sig!(f.label) icon=sig!(f.icon) hue="mint" on=sig!(f.on) on_press=row_on(on_filter, f, |f| &f.key) />
                            </Each>
                        </div>
                    </div>
                    <Show when=yes!(phone)>
                        <Each list=groups key=|_, g| g.id.clone() let:g>
                            {let line = path(g);
                            view! {
                            <section data-sec=at!(g.id) data-hue=at!(g.hue) style="position: relative; display: flex; align-items: flex-start; gap: 12px; padding-bottom: 22px">
                                <span aria-hidden="true" style=css!("position: absolute; left: 22px; top: 26px; bottom: -26px; width: 4px; border-radius: 2px; background: {}", line) />
                                <span style="position: sticky; top: 12px; flex: none; width: 48px; height: 50px; box-sizing: border-box; background: var(--face); border: 2px solid var(--edge); border-bottom: 5px solid var(--edge); border-radius: 14px; display: flex; flex-direction: column; align-items: center; justify-content: center; color: var(--hink)">
                                    <Show when=yes!(g.day)>
                                        <span style="font-size: 13px; line-height: 1; font-weight: 800">
                                            <span>{txt!(g.wd)}</span>
                                        </span>
                                        <span style="margin-top: 1px; font-size: 20px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1">
                                            <span>{txt!(g.day)}</span>
                                        </span>
                                    </Show>
                                    <Show when=move || g.with(|g| g.day.is_empty())>
                                        <Icon icon="archive" size=24.0 fill="none" stroke="var(--hink)" w=2.3 />
                                    </Show>
                                </span>
                                <div style="flex: 1; min-width: 0; display: flex; flex-direction: column; gap: 12px">
                                    <div style="height: 50px; display: flex; align-items: center; gap: 10px">
                                        <h2 style="margin: 0; font-size: 20px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.15">
                                            <span>{txt!(g.title)}</span>
                                        </h2>
                                        <span style="font-size: 14px; font-weight: 700; color: var(--ink-3)">
                                            <span>{txt!(g.count)}</span>
                                        </span>
                                    </div>
                                    <Each list=sig!(g.cols) key=|i, _| i let:c>
                                        <Each list=c key=|_, t| t.id.clone() let:t>
                                            {card(t)}
                                        </Each>
                                    </Each>
                                </div>
                            </section>
                            }}
                        </Each>
                    </Show>
                    <Show when=yes!(desk)>
                        <Each list=groups key=|_, g| g.id.clone() let:g>
                            {let line = path(g);
                            view! {
                            <section data-sec=at!(g.id) data-hue=at!(g.hue) style="position: relative; display: flex; align-items: flex-start; gap: 18px; padding-bottom: 26px">
                                <span aria-hidden="true" style=css!("position: absolute; left: 30px; top: 34px; bottom: -34px; width: 4px; border-radius: 2px; background: {}", line) />
                                <div style="position: sticky; top: 14px; flex: none; width: 118px">
                                    <span style="position: relative; width: 64px; height: 64px; box-sizing: border-box; background: var(--face); border: 2px solid var(--edge); border-bottom: 6px solid var(--edge); border-radius: 18px; display: flex; flex-direction: column; align-items: center; justify-content: center; color: var(--hink)">
                                        <Show when=yes!(g.day)>
                                            <span style="font-size: 13px; line-height: 1; font-weight: 800">
                                                <span>{txt!(g.wd)}</span>
                                            </span>
                                            <span style="margin-top: 2px; font-size: 26px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.15; line-height: 1">
                                                <span>{txt!(g.day)}</span>
                                            </span>
                                        </Show>
                                        <Show when=move || g.with(|g| g.day.is_empty())>
                                            <Icon icon="archive" size=28.0 fill="none" stroke="var(--hink)" w=2.3 />
                                        </Show>
                                    </span>
                                    <h2 style="position: relative; width: max-content; margin: 8px 0 0; padding: 2px 0; background: var(--page); font-size: 18px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.15">
                                        <span>{txt!(g.title)}</span>
                                    </h2>
                                    <div style="position: relative; width: max-content; padding-bottom: 4px; background: var(--page); font-size: 14px; font-weight: 700; color: var(--ink-3)">
                                        <span>{txt!(g.count)}</span>
                                    </div>
                                </div>
                                <div style="flex: 1; min-width: 0; display: flex; align-items: flex-start; gap: 14px">
                                    <Each list=sig!(g.cols) key=|i, _| i let:c>
                                        <div style="flex: 1; min-width: 0; display: flex; flex-direction: column; gap: 14px">
                                            <Each list=c key=|_, t| t.id.clone() let:t>
                                                {card(t)}
                                            </Each>
                                        </div>
                                    </Each>
                                </div>
                            </section>
                            }}
                        </Each>
                    </Show>
                    <Show when=yes!(empty)>
                        <div style="padding: 60px 20px; display: flex; flex-direction: column; align-items: center; gap: 14px; text-align: center">
                            <Zet size=96.0 />
                            <div style="font-size: 20px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.15">
                                <span>{txt!(empty_title)}</span>
                            </div>
                            <div style="max-width: 340px; color: var(--ink-2)">
                                <span>{txt!(empty_text)}</span>
                            </div>
                        </div>
                    </Show>
                </div>
            </div>
        </div>
    }
}
