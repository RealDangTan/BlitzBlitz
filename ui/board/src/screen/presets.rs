//! Thư viện mẫu: tìm hoặc lọc theo nhóm, bấm một mẫu là nó nằm trên board.

use super::bench::{Bench, focus_when_shown};
use crate::prelude::*;
use crate::preset::{Group, Preset, find};

#[component]
pub fn PresetLayer() -> impl IntoView {
    let open = Bench::here().presets;
    view! {
        <Show when=yes!(open)>
            <Library />
        </Show>
    }
}

/// Điện thoại thì là tấm kéo lên từ đáy, máy tính thì là bảng giữa màn.
#[component]
fn Library() -> impl IntoView {
    let b = Bench::here();
    let title = t!("Mẫu board");
    let close = On::from(move |_: ev::MouseEvent| b.presets.set(false));
    if b.phone {
        return view! {
            <Sheet title=title tall="calc(100% - var(--kb, 0px) - 44px)" on_close=close>
                <Shelves />
            </Sheet>
        }
        .into_any();
    }
    back_closes(move |()| b.presets.set(false));
    view! {
        <div style="position: absolute; inset: 0; z-index: 45; padding: 22px; box-sizing: border-box; display: flex; align-items: center; justify-content: center">
            <button type="button" data-cover tabindex="-1" aria-label=t!("Đóng") on:click=fire!(close) style="position: absolute; inset: 0; width: 100%; padding: 0; border: 0; background: var(--shade); cursor: default; animation: bz-fade .18s ease" />
            // Bề cao giữ nguyên khi đổi nhóm, để hàng nút không nhảy khỏi con trỏ.
            <section role="dialog" aria-label=title style="position: relative; width: min(1080px, 100%); height: min(760px, 100%); box-sizing: border-box; background: var(--paper); border: 2px solid var(--line-2); border-bottom: 6px solid var(--line-2); border-radius: 22px; display: flex; flex-direction: column; overflow: hidden; animation: bz-rise .22s ease">
                <div style="flex: none; min-height: 60px; box-sizing: border-box; padding: 6px 10px 4px 22px; display: flex; align-items: center; gap: 8px">
                    <h2 style="margin: 0; flex: 1; min-width: 0; font-size: 22px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.15">{title}</h2>
                    <IconButton icon="x" label=t!("Đóng") kind="plain" size=40.0 glyph=20.0 w=2.8 on_press=close />
                </div>
                <div data-scroll style="flex: 1; min-height: 0; overflow: auto; overscroll-behavior: contain; scrollbar-width: thin; scrollbar-color: var(--line-2) transparent; box-sizing: border-box; padding: 0 22px 22px">
                    <Shelves />
                </div>
            </section>
        </div>
    }
    .into_any()
}

/// Ô tìm và hàng nhóm luôn nằm trên cùng, bên dưới là các mẫu.
#[component]
fn Shelves() -> impl IntoView {
    let b = Bench::here();
    let phone = b.phone;
    // `None` là những mẫu hay dùng.
    let (q, group) = (RwSignal::new(String::new()), RwSignal::new(None::<Group>));
    let list = calc(move || q.with(|q| find(q, group.get())));
    let none = calc(move || list.with(Vec::is_empty));
    let input = NodeRef::<html::Input>::new();
    // Trên điện thoại thì để yên, kẻo bàn phím che mất các mẫu.
    if !b.touch {
        focus_when_shown(input);
    }
    let chip = move |g: Option<Group>, label: &'static str, icon: &'static str, hue: &'static str| {
        // Đang tìm thì tìm trong mọi mẫu, nên không nhóm nào sáng.
        let on = calc(move || group.get() == g && q.with(|q| q.trim().is_empty()));
        let pick = move |_: ev::MouseEvent| {
            q.set(String::new());
            group.set(g);
        };
        view! { <Chip label=label icon=icon hue=hue on=on on_press={pick} {..} style="flex: none" /> }
    };
    let groups = Group::ALL.into_iter().map(|(g, name, icon, hue)| chip(Some(g), t!(name), icon, hue)).collect_view();
    let (side, row) = if phone { (16, "overflow-x: auto; scrollbar-width: none") } else { (22, "flex-wrap: wrap") };
    let grid = if phone { "repeat(2, minmax(0, 1fr)); gap: 10px" } else { "repeat(auto-fill, minmax(210px, 1fr)); gap: 16px" };
    view! {
        <div style=format!("position: sticky; top: 0; z-index: 1; margin: 0 -{side}px; padding: 2px 0 14px; background: var(--paper); display: flex; flex-direction: column; gap: 12px")>
            <div style=format!("padding: 0 {side}px")>
                <SearchField hint=t!("Tìm mẫu: persona, roadmap, họp...") value=q input_ref=input on_text=move |s: String| q.set(s) />
            </div>
            <div style=format!("padding: 0 {side}px; display: flex; gap: 8px; {row}")>{chip(None, t!("Hay dùng"), "star", "yellow")} {groups}</div>
        </div>
        <div style=format!("display: grid; grid-template-columns: {grid}")>
            <Each list=list key=|_, p| p.id let:p>
                <PresetCard preset=p.get_untracked() small=phone />
            </Each>
        </div>
        <Show when=yes!(none)>
            <div role="status" style="padding: 48px 12px; text-align: center; color: var(--ink-2)">
                <div style="font-size: 19px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800">{t!("Chưa có mẫu nào như vậy")}</div>
                <div style="margin-top: 4px; font-size: 15px">{t!("Thử từ khác, hoặc chọn một nhóm ở trên")}</div>
            </div>
        </Show>
    }
}

/// Thẻ của một mẫu. Bấm vào là đặt mẫu lên board. `bare` thì bỏ câu giới thiệu.
#[component]
pub fn PresetCard(preset: &'static Preset, #[prop(into)] small: Signal<bool>, #[prop(optional)] bare: bool) -> impl IntoView {
    let b = Bench::here();
    let hint = if bare { String::new() } else { preset.hint.clone() };
    view! { <PresetTile label=preset.name.clone() hint=hint hue=preset.group.hue() items=preset.face() on_press=move |_| b.use_preset(preset) phone={small} {..} style="height: 100%" /> }
}
