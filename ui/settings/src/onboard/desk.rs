//! Màn chào trên máy tính: phần màu bên trái, câu hỏi bên phải.

use super::{Bars, Hello, JoinStep, KeepPick, LangButton, NameField, Step, Trouble};
use crate::prelude::*;

/// Nút chính, to hơn nút thường.
const GO: &str = "box-sizing: border-box; height: 60px; padding: 0 34px; background: #2560f0; border: 2px solid #1a3fa8; border-bottom: 7px solid #1a3fa8; border-radius: 18px; color: #ffffff; font: 800 19px/1 Nunito, sans-serif; white-space: nowrap; cursor: pointer";
const H1: &str = "margin: 0; font-size: 52px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.15; letter-spacing: -.01em; text-wrap: balance";

#[component]
pub fn Desk(h: Hello) -> impl IntoView {
    let (me, hop) = (h.me, h.hop);
    let hello = calc(move || h.step.get() != Step::Face);
    let naming = calc(move || h.step.get() == Step::Name);
    let joining = calc(move || h.step.get() == Step::Join);
    let face = calc(move || h.step.get() == Step::Face);
    let keeping = calc(move || h.step.get() == Step::Keep);
    let go = calc(move || if h.joined.get() { t!("Vào BlitzBlitz") } else { t!("Tiếp") }.to_owned());
    let hue = calc(move || if hello.get() { "yellow" } else { me.with(|m| m.hue) });
    let shown = calc(move || h.shown());
    let stage = calc(move || if hello.get() { t!("Zét").to_owned() } else { t!("Avatar của {}", h.shown()) });
    let name_size = calc(move || h.room.get().desk_name(h.long()));
    let drawn = calc(move || me.with(|m| m.photo.is_empty()));
    let shot = calc(move || !drawn.get());
    let zet = calc(move || h.room.get().desk_zet());
    // Bản vẽ đặt Zét cao 440 lệch lên 205; nhỏ lại thì giữ đúng tỉ lệ đó.
    let zet_up = calc(move || (zet.get() * 205.0 / 440.0).round());
    let zet_left = calc(move || zet.get() / 2.0);
    let big = calc(move || h.room.get().desk_avatar());
    let big_left = calc(move || big.get() / 2.0);
    let snap = calc(move || h.room.get().desk_photo());
    let snap_left = calc(move || snap.get() / 2.0);
    let mood = calc(move || super::mood(h));
    let tile = calc(move || h.room.get().desk_tile());
    let row = calc(move || tile.get() * 4.0 + 42.0);
    let on_key = move |e: ev::KeyboardEvent| {
        if e.key() == "Escape" && h.step.get_untracked() != Step::Name {
            h.back();
        }
    };
    view! {
        <div>
            <div data-screen node_ref=h.root tabindex="-1" on:keydown=on_key style="position: relative; width: 100%; min-width: 1100px; height: 100vh; min-height: 700px; box-sizing: border-box; display: flex; overflow: hidden; outline: 0; background: var(--paper); font-family: Nunito, 'Segoe UI', sans-serif; font-weight: 700; font-size: 15px; line-height: 1.35; color: var(--ink); user-select: none; -webkit-user-select: none">
                <section node_ref=h.stage data-hue=at!(hue) aria-label=at!(stage) style="position: relative; flex: none; width: 45%; box-sizing: border-box; border-right: 10px solid var(--edge); background: var(--face); overflow: hidden; transition: background .2s ease; color-scheme: light">
                    <span aria-hidden="true" style="position: absolute; left: 50%; bottom: -330px; width: 980px; height: 980px; margin-left: -490px; border-radius: 50%; background: var(--light)" />
                    <span aria-hidden="true" style="position: absolute; left: 50%; bottom: -290px; width: 720px; height: 720px; margin-left: -360px; border-radius: 50%; background: var(--halo)" />
                    <Show when=yes!(hello)>
                        <button type="button" aria-label=t!("Chào Zét") on:click=move |_| h.react(h.mood, true) style=css!("position: absolute; left: 50%; top: 50%; width: {}px; height: {}px; margin: -{}px 0 0 -{}px; padding: 0; border: 0; background: transparent; cursor: pointer", zet, zet, zet_up, zet_left)>
                            <Zet size=zet mood=mood />
                        </button>
                    </Show>
                    <Show when=yes!(face)>
                        <div style=css!("position: absolute; left: 24px; right: 24px; top: 9%; z-index: 1; text-align: center; font-size: {}px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.15; color: var(--hink); overflow-wrap: anywhere", name_size)>
                            <span>{txt!(shown)}</span>
                        </div>
                        <Show when=yes!(drawn)>
                            <div style=css!("position: absolute; left: 50%; bottom: -6px; width: {}px; height: {}px; margin-left: -{}px", big, big, big_left)>
                                <div data-mood=at!(hop) style="width: 100%; height: 100%">
                                    <Avatar who=sig!(me.who) size=big bare=true />
                                </div>
                            </div>
                        </Show>
                        <Show when=yes!(shot)>
                            <div style=css!("position: absolute; left: 50%; bottom: 14%; margin-left: -{}px", snap_left)>
                                <div data-mood=at!(hop)>
                                    <Avatar who=sig!(me.who) hue=sig!(me.hue) photo=sig!(me.photo) size=snap />
                                </div>
                            </div>
                        </Show>
                    </Show>
                </section>
                <main class="hello-main" style="flex: 1; min-width: 0; box-sizing: border-box; padding: 0 64px; display: flex; flex-direction: column; align-items: center; justify-content: center">
                    <Show when=yes!(naming)>
                        <div style="position: absolute; right: 28px; top: 24px; display: flex; gap: 8px">
                            <LangButton h=h kind="plain" />
                            <Button label=t!("Nối với máy khác") kind="plain" icon="link" on_press=On::from(move |_| h.step.set(Step::Join)) />
                        </div>
                    </Show>
                    <div style="width: 100%; max-width: 560px">
                        <Show when=move || !joining.get()>
                            <Bars h=h gap=38 />
                        </Show>
                        <Show when=yes!(naming)>
                            <div style="animation: bz-rise .24s ease">
                                <h1 class="hello-h1" style=H1>
                                    {t!("Mình là Zét.")}
                                    <br />
                                    {t!("Bạn tên là gì?")}
                                </h1>
                                <NameField h=h look="width: 100%; height: 76px; margin-top: 34px; box-sizing: border-box; padding: 0 22px; background: var(--paper); border: 3px solid {}; border-bottom-width: 8px; border-radius: 22px; outline-color: var(--blue); color: var(--ink); font-size: 30px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.15"
                                    tip_look="margin: 12px 4px 0; min-height: 24px; font-size: 16px; font-weight: 700" />
                                <Trouble h=h />
                                <div style="margin-top: 30px; display: flex; justify-content: flex-end">
                                    <button type="button" on:click=move |_| h.next() style=GO>
                                        {t!("Tiếp")}
                                    </button>
                                </div>
                            </div>
                        </Show>
                        <Show when=yes!(face)>
                            <div style="animation: bz-rise .24s ease">
                                <h1 class="hello-h1" style=H1>
                                    {t!("Chọn avatar cho bạn")}
                                </h1>
                                <div class="hello-gap" style="margin-top: 30px">
                                    <AvatarPick who=sig!(me.who) hue=sig!(me.hue) photo=sig!(me.photo) tile=tile on_pick=move |f| h.pick(f) />
                                </div>
                                <div class="hello-gap" style=css!("width: {}px; margin-top: 36px; display: flex; align-items: center; justify-content: space-between", row)>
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
                                <h1 class="hello-h1" style=H1>
                                    {t!("Dữ liệu ở trên máy bạn")}
                                </h1>
                                <div class="hello-gap" style="margin-top: 22px">
                                    <KeepPick h=h small=false />
                                </div>
                                <div class="hello-gap" style="margin-top: 32px; display: flex; align-items: center; justify-content: space-between">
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
                                <h1 class="hello-h1" style=H1>
                                    {t!("Nối với máy khác")}
                                </h1>
                                <div class="hello-gap" style="margin-top: 30px">
                                    <JoinStep h=h />
                                </div>
                            </div>
                        </Show>
                    </div>
                </main>
            </div>
        </div>
    }
}
