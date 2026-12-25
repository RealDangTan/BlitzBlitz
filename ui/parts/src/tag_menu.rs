//! Từ TagMenu.dc.html của bản vẽ.
use crate::dom::{self, nfc};
use crate::prelude::*;
use blitz_core::fmt::fold;
use blitz_core::{Id, Tag};

#[component]
pub fn TagMenu(
    #[prop(into)] tags: Signal<Vec<Tag>>,
    /// Các tag việc này đang mang.
    #[prop(into)]
    picked: Signal<Vec<Id>>,
    /// Chữ có sẵn trong ô tìm.
    #[prop(into, optional)]
    q: String,
    /// Gắn hoặc gỡ một tag.
    #[prop(into, optional)]
    on_toggle: On<Id>,
    /// Tag mới, `id` còn trống. Nơi nhận lưu nó rồi gắn luôn vào việc.
    #[prop(into, optional)]
    on_make: On<Tag>,
    /// Tag cũ với tên, icon hoặc màu mới.
    #[prop(into, optional)]
    on_save: On<Tag>,
    /// Xóa hẳn tag.
    #[prop(into, optional)]
    on_drop: On<Id>,
    #[prop(into, optional)] phone: Signal<bool>,
) -> impl IntoView {
    let q = RwSignal::new(q);
    let icon = RwSignal::new("tag".to_owned());
    let chosen = RwSignal::new(None::<Hue>);
    let id = RwSignal::new(String::new());
    let input_ref = NodeRef::<html::Input>::new();
    let body_ref = NodeRef::<html::Div>::new();
    // Điện thoại: không tự mở bàn phím khi chưa chạm vào ô chữ.
    let hold = move || {
        if let Some(el) = input_ref.get_untracked()
            && (!phone.get_untracked() || document().active_element().as_ref() == Some(el.as_ref()))
        {
            dom::focus(&el);
        }
    };
    Effect::new(move |_| {
        if let Some(el) = input_ref.get()
            && !phone.get_untracked()
        {
            dom::focus(&el);
        }
    });

    let title = Memo::new(move |_| q.with(|q| nfc(&q.split_whitespace().collect::<Vec<_>>().join(" "))));
    let editing = calc(move || id.with(|id| !id.is_empty()));
    let twin = Memo::new(move |_| {
        let (id, title) = (id.get(), title.get().to_lowercase());
        tags.with(|all| all.iter().find(|g| g.id != id && g.name.to_lowercase() == title).map(|g| g.id.clone()))
    });
    let seen = Memo::new(move |_| {
        let key = title.with(|t| fold(t));
        tags.with(|all| all.iter().filter(|g| fold(&g.name).contains(&key)).cloned().collect::<Vec<_>>())
    });
    let listing = calc(move || !editing.get() && seen.with(|s| !s.is_empty()));
    let forming = calc(move || editing.get() || (title.with(|t| !t.is_empty()) && twin.with(Option::is_none)));
    let blank = calc(move || !editing.get() && tags.with(Vec::is_empty) && title.with(String::is_empty));
    // Chưa chọn màu thì lấy màu chưa tag nào dùng.
    let hue = calc(move || {
        let free = |all: &Vec<Tag>| Hue::PICK.into_iter().find(|h| all.iter().all(|g| g.hue != *h)).unwrap_or(Hue::PICK[all.len() % 6]);
        chosen.get().unwrap_or_else(|| tags.with(free))
    });
    let hue_word = calc(move || hue.get().as_str());

    let home = move || {
        q.set(String::new());
        icon.set("tag".into());
        chosen.set(None);
        id.set(String::new());
        hold();
    };
    let edit = move |g: &Tag| {
        id.set(g.id.clone());
        q.set(g.name.clone());
        icon.set(g.icon.clone());
        chosen.set(Some(g.hue));
        if let Some(b) = body_ref.get_untracked() {
            b.set_scroll_top(0);
        }
        hold();
    };
    let go = move || {
        let name = title.get_untracked();
        if name.is_empty() {
            return;
        }
        let (own, twin) = (id.get_untracked(), twin.get_untracked());
        let look = Tag { name, icon: icon.get_untracked(), hue: hue.get_untracked(), ..Tag::default() };
        if !own.is_empty() {
            let old = tags.with_untracked(|all| all.iter().find(|g| g.id == own).cloned());
            if let Some(old) = old.filter(|_| twin.is_none()) {
                on_save.call(Tag { name: look.name, icon: look.icon, hue: look.hue, ..old });
                home();
            }
            return;
        }
        if let Some(twin) = twin {
            if picked.with_untracked(|p| !p.contains(&twin)) {
                on_toggle.call(twin);
            }
            home();
            return;
        }
        on_make.call(look);
        home();
        // Tag mới nằm cuối danh sách.
        let down = move || {
            if let Some(b) = body_ref.try_get_untracked().flatten() {
                b.set_scroll_top(b.scroll_height());
            }
        };
        set_timeout(down, std::time::Duration::from_millis(30));
    };

    let shell = calc(move || if phone.get() { "" } else { "max-height: 100%; background: var(--paper); border: 2px solid var(--line-2); border-bottom: 6px solid var(--line-2); border-radius: 20px; overflow: hidden" });
    let flow = calc(move || if phone.get() { "overflow: visible" } else { "overflow: auto; overscroll-behavior: contain; scrollbar-width: thin; scrollbar-color: var(--dash) transparent" });
    let foot = calc(move || if phone.get() { "position: sticky; bottom: 0; z-index: 1; background: var(--paper); padding: 10px 14px 14px" } else { "flex: none; padding: 10px 14px 12px" });
    let top_pad = calc(move || match (phone.get(), editing.get()) {
        (true, _) => 4,
        (_, true) => 6,
        _ => 14,
    });
    let end_pad = calc(move || match (forming.get(), phone.get()) {
        (true, _) => 12,
        (_, true) => 24,
        _ => 8,
    });
    let form_look = calc(move || if listing.get() { "margin-top: 6px; padding-top: 12px; border-top: 2px solid var(--line)" } else { "padding-top: 2px" });
    let sample = calc(move || if title.with(String::is_empty) { t!("Tên tag").to_owned() } else { title.get() });
    let clash = calc(move || if editing.get() && twin.with(Option::is_some) { t!("Đã có tag tên này") } else { "" });
    let go_say = calc(move || if editing.get() { t!("Lưu").to_owned() } else { t!("Tạo “{}”", title.get()) });
    let go_icon = calc(move || if editing.get() { "" } else { "plus" }.to_owned());
    let on_enter = move |e: ev::KeyboardEvent| {
        if e.key() == "Enter" && !e.is_composing() && e.key_code() != 229 {
            e.prevent_default();
            go();
        }
    };
    let on_key = move |e: ev::KeyboardEvent| {
        if e.key() == "Escape" && editing.get_untracked() {
            e.stop_propagation();
            home();
        }
    };
    let on_text = move |e: ev::Event| q.set(event_target_value(&e));
    let on_icon = move |i: String| icon.set(i);
    let on_hue = move |h: &'static str| chosen.set(Hue::parse(h));
    let on_go = move |_: ev::MouseEvent| go();
    let on_back = move |_: ev::MouseEvent| home();
    let drop = move |_: ev::MouseEvent| {
        on_drop.call(id.get_untracked());
        home();
    };
    view! {
        <div>
            <div role="group" aria-label=t!("Chọn tag") on:keydown=on_key style=css!("width: 100%; box-sizing: border-box; {}; display: flex; flex-direction: column", shell)>
                <Show when=yes!(editing)>
                    <div style="flex: none; padding: 8px 14px 0 8px; display: flex; align-items: center; gap: 2px; color: var(--ink); font: 800 16px/1.2 Nunito, sans-serif">
                        <IconButton icon="chevron-left" label=t!("Quay lại") kind="plain" size=38.0 glyph=20.0 w=3.0 on_press=on_back />
                        {t!("Sửa tag")}
                    </div>
                </Show>
                <div style=css!("flex: none; padding: {}px 14px 10px", top_pad)>
                    <input node_ref=input_ref aria-label=t!("Tên tag") placeholder=t!("Tìm hoặc đặt tên tag") maxlength="24" spellcheck="false" autocomplete="off" prop:value=txt!(q) on:input=on_text on:keydown=on_enter style="width: 100%; height: 46px; box-sizing: border-box; padding: 0 14px; border: 2px solid var(--line); border-bottom-width: 5px; border-radius: 14px; outline-color: var(--blue); background: var(--paper); color: var(--ink); font: 700 16px Nunito, sans-serif" />
                </div>
                <div node_ref=body_ref style=css!("flex: 0 1 auto; min-height: 0; {}; padding: 0 14px {}px", flow, end_pad)>
                    <Show when=yes!(listing)>
                        <div style="margin: 0 -6px; display: flex; flex-direction: column">
                            <Each list=seen key=|_, g| g.id.clone() let:g>
                                {
                                let on = calc(move || g.with(|g| picked.with(|p| p.contains(&g.id))));
                                let rim = calc(move || if on.get() { "#1a3fa8" } else { "var(--line-2)" });
                                let fill = calc(move || if on.get() { "#2560f0" } else { "var(--paper)" });
                                let edit_say = calc(move || g.with(|g| t!("Sửa tag {}", g.name)));
                                view! {
                                <div style="display: flex; align-items: center">
                                    <button type="button" role="checkbox" aria-checked=at!(on) aria-label=at!(g.name) on:click=move |_| on_toggle.call(g.with_untracked(|g| g.id.clone())) style="flex: 1; min-width: 0; height: 46px; padding: 0 6px; border: 0; border-radius: 12px; background: transparent; display: flex; align-items: center; gap: 10px; cursor: pointer">
                                        <span aria-hidden="true" style=css!("flex: none; width: 24px; height: 24px; box-sizing: border-box; border: 2px solid {}; border-bottom-width: 3px; border-radius: 8px; background: {}; display: flex; align-items: center; justify-content: center", rim, fill)>
                                            <Show when=yes!(on)>
                                                <Icon icon="check" size=15.0 fill="none" stroke="#ffffff" w=4.0 />
                                            </Show>
                                        </span>
                                        <span style="min-width: 0">
                                            <TagChip label=sig!(g.name) icon=sig!(g.icon) hue=calc(move || g.with(|g| g.hue.as_str())) clear=false />
                                        </span>
                                    </button>
                                    <IconButton icon="pencil" label=edit_say kind="plain" size=40.0 glyph=18.0 on_press=move |_| g.with_untracked(edit) />
                                </div>
                                }}
                            </Each>
                        </div>
                    </Show>
                    <Show when=yes!(blank)>
                        <p style="margin: 2px 0 0; color: var(--ink-3); font: 700 15px/1.4 Nunito, sans-serif">
                            {t!("Chưa có tag nào. Gõ tên để tạo tag đầu tiên.")}
                        </p>
                    </Show>
                    <Show when=yes!(forming)>
                        <div style=css!("{}; display: flex; flex-direction: column; gap: 12px", form_look)>
                            <div style="display: flex; align-items: center; justify-content: space-between; gap: 10px">
                                <div style="min-width: 0">
                                    <TagChip label=sample icon=icon hue=hue_word clear=false />
                                </div>
                                <div style="flex: none">
                                    <ColorPick hue=hue_word on_pick=on_hue />
                                </div>
                            </div>
                            <IconPick icon=icon hue=hue_word on_pick=on_icon />
                        </div>
                    </Show>
                </div>
                <Show when=yes!(forming)>
                    <div style=css!("{}; border-top: 2px solid var(--line); display: flex; align-items: center; gap: 10px", foot)>
                        <Show when=yes!(editing)>
                            <button type="button" on:click=drop style="height: 44px; margin-left: -8px; padding: 0 8px; border: 0; border-radius: 12px; background: transparent; display: flex; align-items: center; gap: 7px; color: var(--red); font: 800 15px/1 Nunito, sans-serif; white-space: nowrap; cursor: pointer">
                                <Icon icon="trash-2" size=19.0 fill="none" stroke="var(--red)" w=2.4 />
                                {t!("Xóa tag")}
                            </button>
                        </Show>
                        <span style="flex: 1; min-width: 0; color: var(--ink-3); font: 700 14px/1.3 Nunito, sans-serif">
                            <span>{txt!(clash)}</span>
                        </span>
                        <Button label=go_say icon=go_icon on_press=on_go />
                    </div>
                </Show>
            </div>
        </div>
    }
}
