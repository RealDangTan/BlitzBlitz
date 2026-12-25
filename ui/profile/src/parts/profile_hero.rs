//! Từ ProfileHero.dc.html của bản vẽ.
use crate::prelude::*;
use blitz_core::{Cover, Pair, fmt};

#[component]
pub fn ProfileHero(
    #[prop(optional)] phone: bool,
    #[prop(into)] title: Signal<String>,
    #[prop(into, optional)] intro: Signal<String>,
    #[prop(into, optional)] face: Signal<Face>,
    /// Email, web, nơi ở. Icon đoán theo tên.
    #[prop(into, optional)]
    links: Signal<Vec<Pair>>,
    /// Con số và chữ đi sau nó: ("46", "việc đã xong").
    #[prop(into, optional)]
    stats: Signal<Vec<(String, String)>>,
    #[prop(into, optional)] cover: Signal<Cover>,
    /// Ảnh bìa đang kéo lên xuống được.
    #[prop(into, optional)]
    grab: Signal<bool>,
    #[prop(into, default = "happy".into())] mood: Signal<&'static str>,
    #[prop(into, optional)] can_arrange: Signal<bool>,
    #[prop(into, optional)] on_zet: On,
    #[prop(into, optional)] on_banner: On,
    #[prop(into, optional)] on_cover: On<ev::PointerEvent>,
    #[prop(into, optional)] on_face: On,
    #[prop(into, optional)] on_edit: On,
    #[prop(into, optional)] on_file: On,
    #[prop(into, optional)] on_arrange: On,
) -> impl IntoView {
    let zet = calc(move || cover.with(|k| k.zet));
    let slide = calc(move || if grab.get() { "cursor: ns-resize; touch-action: none" } else { "" });
    let press = move |e: ev::PointerEvent| {
        if grab.get_untracked() && crate::dom::near(&e, "button").is_none() {
            on_cover.call(e);
        }
    };
    let greet = move |size: f64| {
        view! {
            <button type="button" on:click=fire!(on_zet) aria-label=t!("Chào Zét") style=format!("position: absolute; left: 26px; bottom: -9px; width: {size}px; height: {size}px; padding: 0; border: 0; background: transparent; pointer-events: auto; cursor: pointer")>
                <Zet size=size mood=mood />
            </button>
        }
    };
    let avatar = move |size: f64| view! { <Avatar who=sig!(face.who) hue=sig!(face.hue) photo=sig!(face.photo) size=size /> };
    let (intro_size, word, num, gap, name) = if phone { (16, 15, 23, 16, 30) } else { (18, 16, 28, 26, 40) };
    let about = move || {
        view! {
            <div style="display: flex; align-items: center; gap: 4px">
                <h1 style=format!("margin: 0; min-width: 0; overflow-wrap: anywhere; font-size: {name}px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.1; letter-spacing: -.01em")>
                    {txt!(title)}
                </h1>
                <IconButton icon="pencil" label=t!("Sửa phần đầu trang") kind="plain" size=44.0 glyph=21.0 on_press=on_edit />
            </div>
            <Show when=yes!(intro)>
                <p style=format!("margin: 2px 0 0; font-size: {intro_size}px; line-height: 1.4; font-weight: 700; color: var(--ink-2); text-wrap: pretty")>
                    {txt!(intro)}
                </p>
            </Show>
            <Show when=yes!(links)>
                <ul style="list-style: none; margin: 10px 0 0; padding: 0; display: flex; flex-wrap: wrap; gap: 6px 18px">
                    <Each list=links key=|i, _| i let:l>
                        <li title=at!(l.name) style="display: flex; align-items: center; gap: 7px; font: 800 15px/1.4 Nunito, sans-serif; color: var(--ink); overflow-wrap: anywhere">
                            <Icon icon=calc(move || l.with(|l| link_icon(&l.name)).to_owned()) size=20.0 fill="var(--sky)" stroke="var(--sky-ink)" w=2.0 />
                            {move || l.with(|l| if l.text.is_empty() { l.name.clone() } else { l.text.clone() })}
                        </li>
                    </Each>
                </ul>
            </Show>
            <dl style=format!("margin: 14px 0 0; display: flex; flex-wrap: wrap; gap: 4px {gap}px")>
                <Each list=stats key=|i, _| i let:n>
                    <div style="display: flex; align-items: baseline; gap: 6px">
                        <dt style=format!("order: 1; font: 700 {word}px/1.2 Nunito, sans-serif; color: var(--ink-2)")>{move || n.with(|n| n.1.clone())}</dt>
                        <dd style=format!("margin: 0; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; font-size: {num}px; line-height: 1.1")>{move || n.with(|n| n.0.clone())}</dd>
                    </div>
                </Each>
            </dl>
        }
    };
    let arrange = move || {
        view! {
            <Button label="MYSELF.md" icon="file-text" kind="soft" on_press=on_file />
            <Show when=yes!(can_arrange)>
                <Button label=t!("Sắp khối") icon="toy-brick" kind="color" hue="yellow" on_press=on_arrange />
            </Show>
        }
    };
    let body = if phone {
        view! {
            <div on:pointerdown=press style=css!("position: relative; height: 132px; overflow: hidden; {}", slide)>
                <Banner look={cover} {..} style="display: block; height: 100%" />
                <Show when=yes!(zet)>
                    <div style="position: absolute; right: 42px; bottom: 7px; width: 156px; height: 125px; overflow: hidden; pointer-events: none">
                        {greet(104.0)}
                    </div>
                </Show>
                <button type="button" aria-label=t!("Đổi ảnh bìa") title=t!("Đổi ảnh bìa") on:click=fire!(on_banner) style="position: absolute; right: 12px; top: 12px; width: 44px; height: 44px; padding: 0; box-sizing: border-box; background: rgba(255, 255, 255, .94); border: 2px solid rgba(35, 40, 74, .22); border-bottom-width: 5px; border-radius: 14px; color: #23284a; cursor: pointer; display: flex; align-items: center; justify-content: center">
                    <Icon icon="image" size=20.0 fill="none" stroke="#23284a" w=2.4 />
                </button>
            </div>
            <div style="position: relative; padding: 0 16px 18px">
                <button type="button" aria-label=t!("Đổi avatar") on:click=fire!(on_face) style="display: block; margin: -54px 0 6px -4px; padding: 5px; border: 0; border-radius: 36px; background: var(--paper); cursor: pointer">
                    {avatar(98.0)}
                </button>
                {about()}
                <div style="margin-top: 16px; display: flex; flex-wrap: wrap; gap: 8px">
                    {arrange()}
                </div>
            </div>
        }
        .into_any()
    } else {
        view! {
            <div on:pointerdown=press style=css!("position: relative; height: 176px; overflow: hidden; {}", slide)>
                <Banner look={cover} {..} style="display: block; height: 100%" />
                <Show when=yes!(zet)>
                    <div style="position: absolute; right: 188px; bottom: 7px; width: 200px; height: 169px; overflow: hidden; pointer-events: none">
                        {greet(148.0)}
                    </div>
                </Show>
                <button type="button" on:click=fire!(on_banner) style="position: absolute; right: 22px; top: 18px; height: 44px; padding: 0 15px; box-sizing: border-box; background: rgba(255, 255, 255, .94); border: 2px solid rgba(35, 40, 74, .22); border-bottom-width: 5px; border-radius: 14px; color: #23284a; cursor: pointer; display: flex; align-items: center; gap: 8px; font: 800 15px/1 Nunito, sans-serif">
                    <Icon icon="image" size=19.0 fill="none" stroke="#23284a" w=2.4 />
                    {t!("Đổi ảnh bìa")}
                </button>
            </div>
            <div style="position: relative; padding: 0 30px 24px; display: flex; align-items: flex-start; gap: 22px">
                <button type="button" aria-label=t!("Đổi avatar") title=t!("Đổi avatar") on:click=fire!(on_face) style="flex: none; margin-top: -72px; padding: 6px; border: 0; border-radius: 48px; background: var(--paper); cursor: pointer">
                    {avatar(136.0)}
                </button>
                <div style="flex: 1; min-width: 0; padding-top: 14px">
                    {about()}
                </div>
                <div style="flex: none; padding-top: 18px; display: flex; gap: 8px">
                    {arrange()}
                </div>
            </div>
        }
        .into_any()
    };
    view! {
        <div>
            <header style="position: relative; width: 100%; background: var(--paper); border-bottom: 2px solid var(--line); color: var(--ink)">
                {body}
            </header>
        </div>
    }
}

fn link_icon(name: &str) -> &'static str {
    match fmt::fold(name.trim()).as_str() {
        "email" | "mail" => "mail",
        "noi o" | "dia chi" | "location" | "address" => "map-pin",
        "dien thoai" | "phone" => "phone",
        "web" | "website" => "globe",
        _ => "link",
    }
}
