//! Từ MeSection.dc.html của bản vẽ. Ruột của một khối người dùng viết, vẽ theo kiểu của nó.
use crate::prelude::*;
use blitz_core::{Block, BlockKind};

/// Một ô sở thích, sẵn để vẽ.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HobbyLook {
    pub id: Id,
    pub name: String,
    pub icon: String,
    pub hue: &'static str,
    /// Habit đang nối tới, và số ngày đã làm trong tháng này.
    pub habit: Option<(Id, String, u32)>,
}

const TILTS: [f64; 6] = [-3.0, 2.0, -2.0, 3.0, -2.0, 2.0];

/// Chữ nằm giữa hai cặp dấu ** thì in đậm.
#[component]
fn Bold(#[prop(into)] text: Signal<String>) -> impl IntoView {
    move || {
        let text = text.get();
        let parts = text.split("**").enumerate().filter(|(_, t)| !t.is_empty());
        parts.map(|(i, t)| view! { <span style=if i % 2 == 1 { "font-weight: 800" } else { "" }>{t.to_owned()}</span> }).collect_view()
    }
}

fn lines(text: &str) -> Vec<String> {
    text.lines().filter(|l| !l.trim().is_empty()).map(str::to_owned).collect()
}

#[component]
pub fn MeSection(#[prop(into)] block: Signal<Block>, #[prop(into, optional)] tiles: Signal<Vec<HobbyLook>>, #[prop(into, optional)] on_hobby: On<(HobbyLook, ev::MouseEvent)>) -> impl IntoView {
    let kind = Memo::new(move |_| block.with(|b| b.kind));
    let is = move |k: BlockKind| move || kind.get() == k;
    let text = Memo::new(move |_| block.with(|b| lines(&b.text)));
    let stops = Memo::new(move |_| block.with(|b| b.stops.clone()));
    let pairs = Memo::new(move |_| block.with(|b| b.pairs.clone()));
    let tied = calc(move || tiles.with(|t| t.iter().any(|t| t.habit.is_some())));
    let tilt = move |h: Signal<HobbyLook>| calc(move || tiles.with(|t| h.with(|h| TILTS[t.iter().position(|x| x.id == h.id).unwrap_or(0) % TILTS.len()])));
    view! {
        <div>
            <div style="width: 100%; color: var(--ink); font: 600 16px/1.5 Nunito, sans-serif; overflow-wrap: anywhere">
                <Show when=is(BlockKind::Text)>
                    <div style="display: flex; flex-direction: column; gap: 10px; max-width: 640px">
                        <Each list=text key=|i, _| i let:l>
                            <p style="margin: 0; font-size: 17px; line-height: 1.55; text-wrap: pretty">
                                <Bold text=l />
                            </p>
                        </Each>
                    </div>
                </Show>
                <Show when=is(BlockKind::Stops)>
                    <ol style="list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column">
                        <Each list=calc(move || (0..stops.with(Vec::len)).collect::<Vec<_>>()) key=|_, i| *i let:i>
                            {
                                let at = i.get_untracked();
                                let x = Memo::new(move |_| stops.with(|s| s.get(at).cloned().unwrap_or_default()));
                                let more = calc(move || at + 1 < stops.with(Vec::len));
                                let gap = calc(move || if more.get() { 18 } else { 0 });
                                // Chưa ghi vị trí thì nơi làm đứng làm tên của mốc.
                                let head = calc(move || x.with(|x| if x.title.is_empty() { x.place.clone() } else { x.title.clone() }));
                                let place = calc(move || x.with(|x| if x.title.is_empty() { String::new() } else { x.place.clone() }));
                                let did = Memo::new(move |_| x.with(|x| lines(&x.text)));
                                view! {
                                    <li style=css!("position: relative; display: flex; gap: 14px; padding-bottom: {}px", gap)>
                                        <Show when=yes!(more)>
                                            <span aria-hidden="true" style="position: absolute; left: 8px; top: 14px; bottom: -8px; width: 4px; border-radius: 2px; background: var(--light)" />
                                        </Show>
                                        <span aria-hidden="true" style="position: relative; flex: none; width: 20px; height: 20px; margin-top: 3px; box-sizing: border-box; border: 3px solid var(--edge); border-bottom-width: 5px; border-radius: 50%; background: var(--face)" />
                                        <div style="flex: 1; min-width: 0">
                                            <div style="display: flex; flex-wrap: wrap; align-items: baseline; justify-content: space-between; gap: 0 14px">
                                                <Show when=yes!(head)>
                                                    <h3 style="margin: 0; font: 800 18px/1.35 Nunito, sans-serif; text-wrap: pretty">
                                                        {txt!(head)}
                                                    </h3>
                                                </Show>
                                                <span style="font-size: 14px; font-weight: 800; color: var(--ink-2)">
                                                    {txt!(x.when)}
                                                </span>
                                            </div>
                                            <Show when=yes!(place)>
                                                <div style="font-size: 15px; font-weight: 700; color: var(--ink-2)">
                                                    {txt!(place)}
                                                </div>
                                            </Show>
                                            <Show when=yes!(did)>
                                                <ul style="list-style: disc; margin: 6px 0 0; padding: 0 0 0 18px; display: flex; flex-direction: column; gap: 3px">
                                                    <Each list=did key=|i, _| i let:l>
                                                        <li style="font-size: 16px; line-height: 1.45; text-wrap: pretty">
                                                            <Bold text=l />
                                                        </li>
                                                    </Each>
                                                </ul>
                                            </Show>
                                        </div>
                                    </li>
                                }
                            }
                        </Each>
                    </ol>
                </Show>
                <Show when=is(BlockKind::Chips)>
                    <div style="display: flex; flex-direction: column; gap: 14px">
                        <Each list=pairs key=|i, _| i let:r>
                            <div>
                                <Show when=yes!(r.name)>
                                    <div style="margin-bottom: 7px; font-size: 14px; font-weight: 800; color: var(--ink-2)">
                                        {txt!(r.name)}
                                    </div>
                                </Show>
                                <div style="display: flex; flex-wrap: wrap; gap: 7px">
                                    <Each list=calc(move || r.with(|r| r.text.split(',').map(str::trim).filter(|c| !c.is_empty()).map(str::to_owned).collect::<Vec<_>>())) key=|i, _| i let:c>
                                        <span style="padding: 6px 12px 7px; border-radius: 11px; background: var(--halo); color: var(--tink); font: 800 15px/1.25 Nunito, sans-serif">
                                            {txt!(c)}
                                        </span>
                                    </Each>
                                </div>
                            </div>
                        </Each>
                    </div>
                </Show>
                <Show when=is(BlockKind::Pairs)>
                    <dl style="margin: -4px 0; display: flex; flex-direction: column">
                        <Each list=pairs key=|i, _| i let:r>
                            <div style="padding: 8px 0; display: flex; flex-wrap: wrap; justify-content: space-between; gap: 0 14px">
                                <dt style="font-weight: 800">
                                    {txt!(r.name)}
                                </dt>
                                <dd style="margin: 0; font-weight: 700; color: var(--ink-2)">
                                    {txt!(r.text)}
                                </dd>
                            </div>
                        </Each>
                    </dl>
                </Show>
                <Show when=is(BlockKind::Tiles)>
                    <div style="padding: 3px 0; display: grid; grid-template-columns: repeat(auto-fill, minmax(84px, 1fr)); gap: 14px 10px">
                        <Each list=tiles key=|_, h| h.id.clone() let:h>
                            {
                                let days = calc(move || h.with(|h| h.habit.as_ref().map(|h| h.2)));
                                let note = calc(move || days.get().map(|n| t!("{n} ngày", n)).unwrap_or_default());
                                let say = calc(move || h.with(|h| match &h.habit {
                                    Some((_, habit, n)) => t!("Mở habit {habit}, tháng này {n} ngày", habit, n),
                                    None => t!("Tạo habit cho {}", h.name),
                                }));
                                view! {
                                    <HobbyTile label=sig!(h.name) icon=sig!(h.icon) hue=sig!(h.hue) tilt=tilt(h) note=note say=say on_press=move |e| on_hobby.call((h.get_untracked(), e)) />
                                }
                            }
                        </Each>
                    </div>
                    <Show when=yes!(tied)>
                        <p style="margin: 10px 0 0; font-size: 14px; line-height: 1.4; font-weight: 700; color: var(--ink-2)">
                            {t!("Số ngày đã làm trong tháng này, lấy từ Habit.")}
                        </p>
                    </Show>
                </Show>
            </div>
        </div>
    }
}
