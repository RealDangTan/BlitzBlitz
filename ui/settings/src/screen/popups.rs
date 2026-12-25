//! Những lớp nổi trên trang: menu, bảng tùy chỉnh widget, tấm trượt của điện thoại, lời báo.

use super::panels::PanelBody;
use super::ui::Ui;
use super::widgets::title;
use crate::prelude::*;
use std::time::Duration;

/// Cửa sổ thấp thì bảng nổi cuộn bên trong thay vì chui ra ngoài màn.
const FIT: &str = ".set-pop{max-height:calc(100% - 20px);overflow:auto;scrollbar-width:thin}";

#[component]
pub fn DeskPopups(u: Ui) -> impl IntoView {
    let st = u.st;
    let menu = Memo::new(move |_| st.menu.get().unwrap_or_default());
    let has_menu = calc(move || st.menu.with(|m| m.as_ref().is_some_and(|m| !m.sheet)));
    let at = sig!(menu.at);
    let has_setup = calc(move || st.setup.with(Option::is_some));
    let setup = Setup::new(u);
    let spot = setup.spot;
    let name = setup.title;
    view! {
        <style>{FIT}</style>
        <Show when=yes!(has_setup)>
            <button type="button" data-cover tabindex="-1" aria-label=t!("Đóng tùy chỉnh") on:click=move |_| st.setup.set(None) style="position: absolute; inset: 0; z-index: 40; width: 100%; padding: 0; border: 0; background: transparent; cursor: default" />
            <div class="set-pop" role="dialog" aria-label=move || t!("Tùy chỉnh {}", name.get()) style=css!("position: absolute; left: {}px; top: {}px; z-index: 41; width: {}px; box-sizing: border-box; background: var(--paper); border: 2px solid var(--line-2); border-bottom: 6px solid var(--line-2); border-radius: 22px; padding: 10px 12px 8px 20px; animation: bz-drop .16s ease", spot.x, spot.y, spot.w)>
                <div style="display: flex; align-items: center; gap: 8px">
                    <h3 style="margin: 0; flex: 1; font-size: 19px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.15">
                        <span>{txt!(name)}</span>
                    </h3>
                    <IconButton icon="x" label=t!("Đóng") kind="plain" size=40.0 glyph=18.0 w=3.0 on_press=On::from(move |_| st.setup.set(None)) />
                </div>
                <div style="padding-right: 8px">
                    <Each list=setup.rows key=|i, _| i let:r>
                        <SetRow row=r />
                    </Each>
                </div>
            </div>
        </Show>
        <Show when=yes!(has_menu)>
            <button type="button" data-cover tabindex="-1" aria-label=t!("Đóng menu") on:click=move |_| st.menu.set(None) style="position: absolute; inset: 0; z-index: 40; width: 100%; padding: 0; border: 0; background: transparent; cursor: default" />
            <div class="set-pop" style=css!("position: absolute; left: {}px; top: {}px; z-index: 42; width: {}px; animation: bz-drop .16s ease", at.x, at.y, at.w)>
                <Menu label=sig!(menu.label) items=sig!(menu.items) />
            </div>
        </Show>
    }
}

#[component]
pub fn PhoneSheets(u: Ui) -> impl IntoView {
    let st = u.st;
    let ask = Memo::new(move |_| st.ask.get().unwrap_or_default());
    let has_ask = calc(move || st.ask.with(Option::is_some));
    let keep = On::from(move |_| st.ask.set(None));
    let panel = Memo::new(move |_| st.panel.get());
    let shut = On::from(move |_| st.panel.set(None));
    let setup = Setup::new(u);
    let has_setup = calc(move || st.setup.with(Option::is_some));
    let menu = Memo::new(move |_| st.menu.get().unwrap_or_default());
    let has_choice = calc(move || st.menu.with(|m| m.as_ref().is_some_and(|m| m.sheet)));
    let has_menu = calc(move || st.menu.with(|m| m.as_ref().is_some_and(|m| !m.sheet)));
    let at = sig!(menu.at);
    let items = calc(move || menu.with(|m| m.items.iter().map(Pick::new).collect::<Vec<_>>()));
    view! {
        <style>{FIT}</style>
        <Show when=yes!(has_ask)>
            <Sheet title=sig!(ask.title) on_close=keep>
                <p style="margin: 0 4px 18px; font: 700 16px/1.45 Nunito, sans-serif; color: var(--ink-2)">
                    <span>{txt!(ask.text)}</span>
                </p>
                <div style="display: flex; justify-content: flex-end; gap: 10px">
                    <Button label=t!("Giữ lại") kind="soft" on_press=keep />
                    <Button label=sig!(ask.yes) kind="color" hue="coral" icon=sig!(ask.icon) on_press=On::from(move |_| u.agree()) />
                </div>
            </Sheet>
        </Show>
        {move || panel.get().map(|p| view! {
            <Sheet title=p.title() on_close=shut>
                <PanelBody u=u panel=p />
            </Sheet>
        })}
        <Show when=yes!(has_setup)>
            <Sheet title=setup.title on_close=On::from(move |_| st.setup.set(None))>
                <div style="padding: 0 4px">
                    <Each list=setup.rows key=|i, _| i let:r>
                        <SetRow row=r phone=true />
                    </Each>
                </div>
            </Sheet>
        </Show>
        <Show when=yes!(has_choice)>
            <Sheet title=sig!(menu.label) pad="0 10px 28px" on_close=On::from(move |_| st.menu.set(None))>
                <div role="menu" aria-label=at!(menu.label) style="display: flex; flex-direction: column">
                    <Each list=items key=|i, _| i let:m>
                        <button type="button" role="menuitemradio" aria-checked=at!(m.it.on) data-hue=at!(m.hue) on:click=fire!(m.it.press) style=css!("width: 100%; min-height: 48px; padding: 4px 12px; border: 0; border-radius: 14px; background: {}; display: flex; align-items: center; gap: 10px; color: {}; font: 800 16px/1.25 Nunito, sans-serif; text-align: left; cursor: pointer", m.back, m.ink)>
                            <span style="flex: 1; min-width: 0">
                                <span>{txt!(m.it.label)}</span>
                            </span>
                            <Show when=yes!(m.it.on)>
                                <Icon icon="check" size=20.0 fill="none" stroke="var(--blue)" w=3.6 />
                            </Show>
                        </button>
                    </Each>
                </div>
            </Sheet>
        </Show>
        <Show when=yes!(has_menu)>
            <button type="button" data-cover tabindex="-1" aria-label=t!("Đóng menu") on:click=move |_| st.menu.set(None) style="position: absolute; inset: 0; z-index: 40; width: 100%; padding: 0; border: 0; background: transparent; cursor: default" />
            <div class="set-pop" style=css!("position: absolute; left: {}px; top: {}px; z-index: 42; width: {}px; animation: bz-drop .16s ease", at.x, at.y, at.w)>
                <Menu label=sig!(menu.label) items=sig!(menu.items) />
            </div>
        </Show>
    }
}

/// Một dòng của tấm trượt chọn một.
#[derive(Clone)]
struct Pick {
    it: MenuItem,
    back: &'static str,
    ink: &'static str,
    hue: Option<&'static str>,
}

impl Pick {
    fn new(it: &MenuItem) -> Pick {
        let (ink, hue) = if it.danger { ("var(--tink)", Some("coral")) } else { ("var(--ink)", None) };
        Pick { back: if it.on { "var(--pick)" } else { "transparent" }, ink, hue, it: it.clone() }
    }
}

/// Bảng tùy chỉnh của widget đang mở.
#[derive(Clone, Copy)]
struct Setup {
    title: Signal<String>,
    rows: Memo<Vec<Line>>,
    spot: Signal<Spot>,
}

impl Setup {
    fn new(u: Ui) -> Setup {
        let st = u.st;
        Setup {
            title: calc(move || st.setup.get().map(|(kind, _)| title(kind, u.phone).to_owned()).unwrap_or_default()),
            rows: Memo::new(move |_| st.setup.get().map(|(kind, _)| u.options(kind)).unwrap_or_default()),
            spot: calc(move || st.setup.get().map(|(_, at)| at).unwrap_or_default()),
        }
    }
}

/// Lời báo ở đáy màn, tự ẩn sau bảy giây.
#[component]
pub fn SaidToast(u: Ui) -> impl IntoView {
    let said = u.app.said;
    let no = Memo::new(move |_| said.with(|s| s.as_ref().map(|s| s.no)));
    let timer = StoredValue::new(None::<TimeoutHandle>);
    let stop = move || {
        timer.try_update_value(|t| {
            if let Some(t) = t.take() {
                t.clear();
            }
        });
    };
    Effect::new(move |_| {
        stop();
        if no.get().is_some() {
            timer.set_value(set_timeout_with_handle(move || said.set(None), Duration::from_secs(7)).ok());
        }
    });
    on_cleanup(stop);
    let has = calc(move || no.get().is_some());
    let text = calc(move || said.with(|s| s.as_ref().map(|s| s.text.clone())).unwrap_or_default());
    let can = calc(move || said.with(|s| s.as_ref().is_some_and(|s| s.button.is_some())));
    let undo = On::from(move |_| {
        let button = said.with_untracked(|s| s.as_ref().and_then(|s| s.button.clone()));
        said.set(None);
        if let Some((_, press)) = button {
            press.call(());
        }
    });
    let close = On::from(move |_| said.set(None));
    let toast = move || view! { <Toast text=text undo=can on_undo=undo on_close=close /> };
    view! {
        <Show when=yes!(has)>
            {if u.phone {
                view! {
                    <div style="position: absolute; left: 12px; right: 12px; bottom: 14px; z-index: 60; display: flex; justify-content: center; pointer-events: none">
                        <div style="max-width: 100%; pointer-events: auto; animation: bz-rise .2s ease">{toast()}</div>
                    </div>
                }
                .into_any()
            } else {
                view! {
                    <div style="position: absolute; left: 50%; bottom: 24px; z-index: 5; transform: translateX(-50%); width: max-content; max-width: 90%">
                        <div style="animation: bz-rise .2s ease">{toast()}</div>
                    </div>
                }
                .into_any()
            }}
        </Show>
    }
}
