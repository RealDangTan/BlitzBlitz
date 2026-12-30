//! Màn chào trên điện thoại: phần màu ở trên, câu hỏi ở dưới và luôn nằm trên bàn phím.

use super::{Bars, Hello, JoinStep, KeepPick, LangButton, NameField, Step, Trouble};
use crate::prelude::*;

const H1: &str = "margin: 0; font-size: 32px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.15; letter-spacing: -.01em; text-wrap: balance";
/// Nút chính, đứng cạnh nút Quay lại.
const GO: &str = "flex: 1; min-width: 0; box-sizing: border-box; height: 58px; padding: 0 20px; background: #2560f0; border: 2px solid #1a3fa8; border-bottom: 7px solid #1a3fa8; border-radius: 18px; color: #ffffff; font: 800 18px/1 Nunito, sans-serif; white-space: nowrap; cursor: pointer";

/// Màu nền sau thanh trạng thái, cùng màu với phần trên.
fn cap(hue: &str) -> &'static str {
    match hue {
        "yellow" => "#ffd21f",
        "coral" => "#ff8a65",
        "grape" => "#c794ff",
        "mint" => "#5fdd9d",
        "pink" => "#ff8fc0",
        _ => "#4cc3ff",
    }
}

#[component]
pub fn Phone(h: Hello) -> impl IntoView {
    let (me, hop) = (h.me, h.hop);
    let hello = calc(move || h.step.get() != Step::Face);
    let naming = calc(move || h.step.get() == Step::Name);
    let joining = calc(move || h.step.get() == Step::Join);
    let face = calc(move || h.step.get() == Step::Face);
    let keeping = calc(move || h.step.get() == Step::Keep);
    let go = calc(move || if h.joined.get() { t!("Vào BlitzBlitz") } else { t!("Tiếp") }.to_owned());
    let hue = calc(move || if hello.get() { "yellow" } else { me.with(|m| m.hue) });
    let back_color = calc(move || cap(hue.get()).to_owned());
    let shown = calc(move || h.shown());
    let stage = calc(move || if hello.get() { t!("Zét").to_owned() } else { t!("Avatar của {}", h.shown()) });
    let name_size = calc(move || if h.long() { 28 } else { 38 });
    let drawn = calc(move || me.with(|m| m.photo.is_empty()));
    let shot = calc(move || !drawn.get());
    let zet = calc(move || h.room.get().zet());
    let arc1 = calc(move || h.room.get().arcs(hello.get()).0);
    let arc2 = calc(move || h.room.get().arcs(hello.get()).1);
    let big = calc(move || h.room.get().avatar());
    let snap = calc(move || h.room.get().photo());
    let tile = calc(move || h.room.get().tile());
    let mood = calc(move || super::mood(h));
    let inside = calc(move || h.step.get() != Step::Name);
    let on_key = move |e: ev::KeyboardEvent| {
        if e.key() == "Escape" && h.step.get_untracked() != Step::Name {
            h.back();
        }
    };
    view! {
        <Show when=yes!(inside)>
            <BackStep h=h />
        </Show>
        <Screen tab="" tabs=false cap=back_color root=h.root on_key=on_key>
            <div style="flex: 1; min-width: 0; display: flex; flex-direction: column">
                <section node_ref=h.stage data-hue=at!(hue) aria-label=at!(stage) style="position: relative; flex: 1 1 0; min-height: 0; box-sizing: border-box; border-bottom: 8px solid var(--edge); background: var(--face); overflow: hidden; transition: background .2s ease; color-scheme: light">
                    <span aria-hidden="true" style=css!("position: absolute; left: 50%; top: {}px; width: 600px; height: 600px; margin-left: -300px; border-radius: 50%; background: var(--light)", arc1) />
                    <span aria-hidden="true" style=css!("position: absolute; left: 50%; top: {}px; width: 440px; height: 440px; margin-left: -220px; border-radius: 50%; background: var(--halo)", arc2) />
                    <Show when=yes!(hello)>
                        <button type="button" aria-label=t!("Chào Zét") on:click=move |_| h.react(h.mood, true) style=css!("position: absolute; left: 50%; top: 50%; width: {}px; height: {}px; transform: translate(-50%, -48%); padding: 0; border: 0; background: transparent; cursor: pointer", zet, zet)>
                            <Zet size=zet mood=mood />
                        </button>
                    </Show>
                    <Show when=yes!(face)>
                        <div style=css!("position: absolute; left: 16px; right: 16px; top: 10px; z-index: 1; text-align: center; font-size: {}px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.15; color: var(--hink); overflow-wrap: anywhere", name_size)>
                            <span>{txt!(shown)}</span>
                        </div>
                        <Show when=yes!(drawn)>
                            <div style=css!("position: absolute; left: 50%; bottom: -4px; width: {}px; height: {}px; transform: translateX(-50%)", big, big)>
                                <div data-mood=at!(hop) style="width: 100%; height: 100%">
                                    <Avatar who=sig!(me.who) size=big bare=true />
                                </div>
                            </div>
                        </Show>
                        <Show when=yes!(shot)>
                            <div style="position: absolute; left: 50%; bottom: 20px; transform: translateX(-50%)">
                                <div data-mood=at!(hop)>
                                    <Avatar who=sig!(me.who) hue=sig!(me.hue) photo=sig!(me.photo) size=snap />
                                </div>
                            </div>
                        </Show>
                    </Show>
                    <Show when=yes!(naming)>
                        <div style="position: absolute; left: 12px; right: 12px; top: 12px; z-index: 2; display: flex; flex-wrap: wrap; justify-content: space-between; gap: 8px">
                            <LangButton h=h kind="soft" />
                            <Button label=t!("Nối với PC") kind="soft" icon="link" on_press=On::from(move |_| h.step.set(Step::Join)) />
                        </div>
                    </Show>
                </section>
                <main class="hello-floor" style="flex: none; box-sizing: border-box; padding: 22px 20px calc(28px - min(var(--kb, 0px), 14px))">
                    <Show when=move || !joining.get()>
                        <Bars h=h gap=16 />
                    </Show>
                    <Show when=yes!(naming)>
                        <div style="animation: bz-rise .24s ease">
                            <h1 style=H1>
                                {t!("Mình là Zét.")}
                                <br />
                                {t!("Bạn tên là gì?")}
                            </h1>
                            <NameField h=h look="width: 100%; height: 64px; margin-top: 16px; box-sizing: border-box; padding: 0 18px; background: var(--paper); border: 3px solid {}; border-bottom-width: 7px; border-radius: 20px; outline-color: var(--blue); color: var(--ink); font-size: 24px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.15"
                                tip_look="margin: 8px 4px 0; min-height: 22px; font-size: 15px; line-height: 1.4; font-weight: 700" />
                            <Trouble h=h />
                            <button type="button" on:click=move |_| h.next() style="display: block; width: 100%; margin-top: 14px; box-sizing: border-box; height: 58px; padding: 0 20px; background: #2560f0; border: 2px solid #1a3fa8; border-bottom: 7px solid #1a3fa8; border-radius: 18px; color: #ffffff; font: 800 18px/1 Nunito, sans-serif; white-space: nowrap; cursor: pointer">
                                {t!("Tiếp")}
                            </button>
                        </div>
                    </Show>
                    <Show when=yes!(face)>
                        <div style="animation: bz-rise .24s ease">
                            <h1 style=H1>
                                {t!("Chọn avatar cho bạn")}
                            </h1>
                            <div style="margin-top: 16px">
                                <AvatarPick phone=true who=sig!(me.who) hue=sig!(me.hue) photo=sig!(me.photo) tile=tile on_pick=move |f| h.pick(f) />
                            </div>
                            <div style="margin-top: 20px; display: flex; align-items: center; gap: 12px">
                                <Button label=t!("Quay lại") kind="plain" icon="chevron-left" on_press=On::from(move |_| h.back()) />
                                <button type="button" on:click=move |_| h.faced() style=GO>
                                    <span>{txt!(go)}</span>
                                </button>
                            </div>
                            <Trouble h=h />
                        </div>
                    </Show>
                    <Show when=yes!(keeping)>
                        <div style="animation: bz-rise .24s ease">
                            <h1 style=H1>
                                {t!("Dữ liệu ở trên máy bạn")}
                            </h1>
                            <div style="margin-top: 10px">
                                <KeepPick h=h small=true />
                            </div>
                            <div style="margin-top: 16px; display: flex; align-items: center; gap: 12px">
                                <Button label=t!("Quay lại") kind="plain" icon="chevron-left" on_press=On::from(move |_| h.back()) />
                                <button type="button" on:click=move |_| h.finish() style=GO>
                                    {t!("Vào BlitzBlitz")}
                                </button>
                            </div>
                            <Trouble h=h />
                        </div>
                    </Show>
                    <Show when=yes!(joining)>
                        <div style="animation: bz-rise .24s ease">
                            <h1 style=H1>
                                {t!("Nối với PC")}
                            </h1>
                            <div style="margin-top: 14px">
                                <JoinStep h=h />
                            </div>
                        </div>
                    </Show>
                </main>
            </div>
        </Screen>
    }
}

/// Nút Back của Android đưa về bước trước.
#[component]
fn BackStep(h: Hello) -> impl IntoView {
    back_closes(move |()| h.back());
}
