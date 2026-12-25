//! Từ ProfileHero.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn ProfileHero(
    #[prop(into)] title: Signal<String>,
    #[prop(into, optional)] intro: Signal<String>,
    #[prop(into, default = "idle".into())] mood: Signal<&'static str>,
    #[prop(into)] done: Signal<String>,
    #[prop(into)] done_text: Signal<String>,
    #[prop(into)] projects: Signal<String>,
    #[prop(into)] projects_text: Signal<String>,
    #[prop(into)] habits: Signal<String>,
    #[prop(into)] habits_text: Signal<String>,
    /// "Level 5" và "còn 240 XP tới Level 6". Bản vẽ chưa có ô này; trống thì không hiện.
    #[prop(into, optional)]
    level: Signal<String>,
    #[prop(into, optional)] level_text: Signal<String>,
    /// Đang sửa tên và lời giới thiệu.
    #[prop(into, optional)]
    editing: Signal<bool>,
    #[prop(into, optional)] input_ref: NodeRef<html::Input>,
    #[prop(into, optional)] on_zet: On,
    #[prop(into, optional)] on_edit: On,
    #[prop(into, optional)] on_title: On<String>,
    #[prop(into, optional)] on_intro: On<String>,
    #[prop(into, optional)] on_key: On<ev::KeyboardEvent>,
    #[prop(into, optional)] on_save: On,
    #[prop(into, optional)] phone: Signal<bool>,
) -> impl IntoView {
    let desk = calc(move || !phone.get());
    let still = calc(move || !editing.get());
    view! {
        <div>
            <Show when=yes!(desk)>
                <header style="position: relative; width: 100%; min-height: 254px; box-sizing: border-box; padding: 34px 300px 30px 30px; overflow: hidden; color-scheme: light; background: #ffd21f; border-bottom: 8px solid #e0a800; color: var(--ink); display: flex; flex-direction: column; justify-content: center; gap: 10px">
                    <span aria-hidden="true" style="position: absolute; right: -70px; bottom: -190px; width: 470px; height: 470px; border-radius: 50%; background: #ffe270" />
                    <span aria-hidden="true" style="position: absolute; right: 0; bottom: -120px; width: 330px; height: 330px; border-radius: 50%; background: var(--sun-2)" />
                    <button type="button" on:click=fire!(on_zet) aria-label=t!("Chào Zét") style="position: absolute; right: 62px; bottom: -10px; width: 210px; height: 210px; padding: 0; border: 0; background: transparent; cursor: pointer">
                        <Zet size=206.0 mood=mood />
                    </button>
                    <Show when=yes!(still)>
                        <div style="display: flex; align-items: center; gap: 8px">
                            <h2 style="margin: 0; min-width: 0; font-size: 50px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.08; letter-spacing: -.01em">
                                <span>{txt!(title)}</span>
                            </h2>
                            <IconButton icon="pencil" label=t!("Sửa tên và giới thiệu") kind="plain" size=44.0 glyph=23.0 on_press=on_edit />
                        </div>
                        <p style="margin: 0 0 12px; max-width: 560px; font-size: 19px; line-height: 1.4; font-weight: 700; color: var(--sun-ink); text-wrap: pretty">
                            <span>{txt!(intro)}</span>
                        </p>
                    </Show>
                    <Show when=yes!(editing)>
                        <div style="max-width: 560px; display: flex; flex-direction: column; gap: 8px; margin-bottom: 6px">
                            <input aria-label=t!("Tên của bạn") node_ref=input_ref prop:value=txt!(title) on:input=fire!(on_title) on:keydown=fire!(on_key) style="width: 100%; height: 46px; box-sizing: border-box; padding: 0 14px; border: 2px solid var(--line); border-bottom-width: 5px; border-radius: 14px; outline-color: var(--blue); background: var(--paper); color: var(--ink); font: 700 16px Nunito, sans-serif; height: 56px; border-color: #e0a800; font-size: 28px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.15" />
                            <div style="display: flex; gap: 8px">
                                <input aria-label=t!("Giới thiệu một dòng") prop:value=txt!(intro) on:input=fire!(on_intro) on:keydown=fire!(on_key) style="width: 100%; height: 46px; box-sizing: border-box; padding: 0 14px; border: 2px solid var(--line); border-bottom-width: 5px; border-radius: 14px; outline-color: var(--blue); background: var(--paper); color: var(--ink); font: 700 16px Nunito, sans-serif; border-color: #e0a800" />
                                <Button label=t!("Xong") on_press=on_save />
                            </div>
                        </div>
                    </Show>
                    <div style="position: relative; display: flex; flex-wrap: wrap; gap: 10px">
                        <span style="box-sizing: border-box; background: var(--paper); border: 2px solid #e0a800; border-bottom: 5px solid #e0a800; border-radius: 16px; height: 50px; padding: 0 16px 0 12px; display: flex; align-items: center; gap: 9px; color: var(--ink); font: 800 16px/1.2 Nunito, sans-serif">
                            <Icon icon="square-check" size=24.0 fill="#ffd21f" stroke="#4a3500" w=2.0 />
                            <span>
                                <span style="font-size: 23px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.15">
                                    <span>{txt!(done)}</span>
                                </span>
                                " "
                                <span>{txt!(done_text)}</span>
                            </span>
                        </span>
                        <span style="box-sizing: border-box; background: var(--paper); border: 2px solid #e0a800; border-bottom: 5px solid #e0a800; border-radius: 16px; height: 50px; padding: 0 16px 0 12px; display: flex; align-items: center; gap: 9px; color: var(--ink); font: 800 16px/1.2 Nunito, sans-serif">
                            <Icon icon="folder" size=24.0 fill="#ffd21f" stroke="#4a3500" w=2.0 />
                            <span>
                                <span style="font-size: 23px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.15">
                                    <span>{txt!(projects)}</span>
                                </span>
                                " "
                                <span>{txt!(projects_text)}</span>
                            </span>
                        </span>
                        <span style="box-sizing: border-box; background: var(--paper); border: 2px solid #e0a800; border-bottom: 5px solid #e0a800; border-radius: 16px; height: 50px; padding: 0 16px 0 12px; display: flex; align-items: center; gap: 9px; color: var(--ink); font: 800 16px/1.2 Nunito, sans-serif">
                            <Icon icon="flame" size=24.0 fill="#ffd21f" stroke="#4a3500" w=2.0 />
                            <span>
                                <span style="font-size: 23px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.15">
                                    <span>{txt!(habits)}</span>
                                </span>
                                " "
                                <span>{txt!(habits_text)}</span>
                            </span>
                        </span>
                        <Show when=yes!(level)>
                            <span style="box-sizing: border-box; background: var(--paper); border: 2px solid #e0a800; border-bottom: 5px solid #e0a800; border-radius: 16px; height: 50px; padding: 0 16px 0 12px; display: flex; align-items: center; gap: 9px; color: var(--ink); font: 800 16px/1.2 Nunito, sans-serif">
                                <Icon icon="zap" size=24.0 fill="#ffd21f" stroke="#4a3500" w=2.0 />
                                <span>
                                    <span style="font-size: 23px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.15">
                                        <span>{txt!(level)}</span>
                                    </span>
                                    ", "
                                    <span>{txt!(level_text)}</span>
                                </span>
                            </span>
                        </Show>
                    </div>
                </header>
            </Show>
            <Show when=yes!(phone)>
                <header style="position: relative; width: 100%; box-sizing: border-box; padding: 16px 14px 16px 16px; overflow: hidden; color-scheme: light; background: #ffd21f; border-bottom: 7px solid #e0a800; color: var(--ink); display: flex; flex-direction: column; gap: 14px">
                    <span aria-hidden="true" style="position: absolute; right: -78px; top: -46px; width: 290px; height: 290px; border-radius: 50%; background: #ffe270" />
                    <span aria-hidden="true" style="position: absolute; right: -32px; top: -2px; width: 198px; height: 198px; border-radius: 50%; background: var(--sun-2)" />
                    <Show when=yes!(still)>
                        <button type="button" on:click=fire!(on_zet) aria-label=t!("Chào Zét") style="position: absolute; right: 6px; top: 6px; width: 122px; height: 122px; padding: 0; border: 0; background: transparent; cursor: pointer">
                            <Zet size=118.0 mood=mood />
                        </button>
                        <div style="position: relative; min-height: 98px; margin-right: 114px; display: flex; flex-direction: column; justify-content: center; gap: 2px">
                            <div style="display: flex; align-items: center; gap: 2px">
                                <h2 style="margin: 0; min-width: 0; overflow-wrap: anywhere; font-size: 29px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.1; letter-spacing: -.01em">
                                    <span>{txt!(title)}</span>
                                </h2>
                                <IconButton icon="pencil" label=t!("Sửa tên và giới thiệu") kind="plain" size=44.0 glyph=21.0 on_press=on_edit />
                            </div>
                            <p style="margin: 0; font-size: 16px; line-height: 1.4; font-weight: 700; color: var(--sun-ink); text-wrap: pretty">
                                <span>{txt!(intro)}</span>
                            </p>
                        </div>
                    </Show>
                    <Show when=yes!(editing)>
                        <div style="position: relative; display: flex; flex-direction: column; gap: 8px">
                            <input aria-label=t!("Tên của bạn") node_ref=input_ref prop:value=txt!(title) on:input=fire!(on_title) on:keydown=fire!(on_key) style="width: 100%; box-sizing: border-box; padding: 0 14px; border: 2px solid #e0a800; border-bottom-width: 5px; border-radius: 14px; outline-color: var(--blue); background: var(--paper); color: var(--ink); height: 54px; font-size: 25px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800" />
                            <input aria-label=t!("Giới thiệu một dòng") prop:value=txt!(intro) on:input=fire!(on_intro) on:keydown=fire!(on_key) style="width: 100%; box-sizing: border-box; padding: 0 14px; border: 2px solid #e0a800; border-bottom-width: 5px; border-radius: 14px; outline-color: var(--blue); background: var(--paper); color: var(--ink); height: 46px; font: 700 16px Nunito, sans-serif" />
                            <div style="align-self: flex-end">
                                <Button label=t!("Xong") on_press=on_save />
                            </div>
                        </div>
                    </Show>
                    <div style="position: relative; display: flex; gap: 8px">
                        <span style="flex: 1 1 auto; box-sizing: border-box; background: var(--paper); border: 2px solid #e0a800; border-bottom: 5px solid #e0a800; border-radius: 16px; padding: 6px 10px 7px; display: flex; flex-direction: column; gap: 1px; font: 800 13px/1.25 Nunito, sans-serif">
                            <span style="display: flex; align-items: center; gap: 6px">
                                <Icon icon="square-check" size=22.0 fill="#ffd21f" stroke="#4a3500" w=2.0 />
                                <span style="font-size: 23px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.15">
                                    <span>{txt!(done)}</span>
                                </span>
                            </span>
                            <span>
                                <span>{txt!(done_text)}</span>
                            </span>
                        </span>
                        <span style="flex: 1 1 auto; box-sizing: border-box; background: var(--paper); border: 2px solid #e0a800; border-bottom: 5px solid #e0a800; border-radius: 16px; padding: 6px 10px 7px; display: flex; flex-direction: column; gap: 1px; font: 800 13px/1.25 Nunito, sans-serif">
                            <span style="display: flex; align-items: center; gap: 6px">
                                <Icon icon="folder" size=22.0 fill="#ffd21f" stroke="#4a3500" w=2.0 />
                                <span style="font-size: 23px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.15">
                                    <span>{txt!(projects)}</span>
                                </span>
                            </span>
                            <span>
                                <span>{txt!(projects_text)}</span>
                            </span>
                        </span>
                        <span style="flex: 1 1 auto; box-sizing: border-box; background: var(--paper); border: 2px solid #e0a800; border-bottom: 5px solid #e0a800; border-radius: 16px; padding: 6px 10px 7px; display: flex; flex-direction: column; gap: 1px; font: 800 13px/1.25 Nunito, sans-serif">
                            <span style="display: flex; align-items: center; gap: 6px">
                                <Icon icon="flame" size=22.0 fill="#ffd21f" stroke="#4a3500" w=2.0 />
                                <span style="font-size: 23px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.15">
                                    <span>{txt!(habits)}</span>
                                </span>
                            </span>
                            <span>
                                <span>{txt!(habits_text)}</span>
                            </span>
                        </span>
                    </div>
                    <Show when=yes!(level)>
                        <div style="position: relative; margin-top: -6px; box-sizing: border-box; background: var(--paper); border: 2px solid #e0a800; border-bottom: 5px solid #e0a800; border-radius: 16px; min-height: 44px; padding: 4px 12px; display: flex; align-items: center; gap: 8px; font: 800 14px/1.25 Nunito, sans-serif">
                            <Icon icon="zap" size=22.0 fill="#ffd21f" stroke="#4a3500" w=2.0 />
                            <span style="font-size: 20px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.15">
                                <span>{txt!(level)}</span>
                            </span>
                            <span>
                                <span>{txt!(level_text)}</span>
                            </span>
                        </div>
                    </Show>
                </header>
            </Show>
        </div>
    }
}
