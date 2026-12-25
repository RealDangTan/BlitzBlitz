//! Từ AttachMenu.dc.html của bản vẽ.
use crate::attach::browse;
use crate::prelude::*;

#[component]
pub fn AttachMenu(
    #[prop(into, default = "pic".into())] start: Signal<&'static str>, // ["pic","file","board","link"]
    /// Ảnh gần đây trong app.
    #[prop(into, optional)]
    pics: Signal<Vec<Attach>>,
    #[prop(into, optional)] files: Signal<Vec<Attach>>,
    #[prop(into, optional)] boards: Signal<Vec<Attach>>,
    #[prop(into, optional)] on_pick: On<Attach>,
    /// File người dùng vừa chọn trên máy. Cất bằng [`keep_files`] rồi mới gắn được.
    #[prop(into, optional)]
    on_files: On<Vec<web_sys::File>>,
    #[prop(into, optional)] phone: Signal<bool>,
) -> impl IntoView {
    let chosen = RwSignal::new(None::<&'static str>);
    let kind = calc(move || chosen.get().unwrap_or(start.get()));
    let kinds = [("pic", t!("Ảnh"), "image", "coral"), ("file", "File", "file", "yellow"), ("board", "Board", "presentation", "mint"), ("link", "Link", "link", "sky")];
    let is_pic = calc(move || kind.get() == "pic");
    let is_link = calc(move || kind.get() == "link");
    let is_rows = calc(move || matches!(kind.get(), "file" | "board"));
    let has_pc = calc(move || matches!(kind.get(), "pic" | "file"));
    let shell = calc(move || if phone.get() { "" } else { "background: var(--paper); border: 2px solid var(--line-2); border-bottom: 6px solid var(--line-2); border-radius: 20px; padding: 14px" });
    let row_h = calc(move || if phone.get() { 48 } else { 40 });
    let pic_h = calc(move || if phone.get() { "96px" } else { "82px" });
    let pc_icon = calc(move || if phone.get() { "smartphone" } else { "monitor" });
    let rows = calc(move || if kind.get() == "file" { files.get() } else { boards.get() });
    let pc_label = calc(move || if is_pic.get() { t!("Chọn ảnh trên máy") } else { t!("Chọn file trên máy") });
    let from_pc = move |_: ev::MouseEvent| browse(is_pic.get_untracked(), move |files| on_files.call(files));
    let give = move |a: Signal<Attach>| move |_: ev::MouseEvent| on_pick.call(a.get_untracked());
    let url = RwSignal::new(String::new());
    let add_url = move || {
        if let Some(a) = Attach::link(&url.get_untracked()) {
            on_pick.call(a);
        }
    };
    let on_url_key = move |e: ev::KeyboardEvent| {
        if e.key() == "Enter" {
            e.prevent_default();
            add_url();
        }
    };
    view! {
        <div>
            <div role="group" aria-label=t!("Đính kèm") style=css!("width: 100%; box-sizing: border-box; {}; display: flex; flex-direction: column; gap: 12px", shell)>
                <div style="display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); gap: 8px">
                    {kinds.map(|(key, label, icon, hue)| {
                        let on = calc(move || kind.get() == key);
                        let look = move |yes: &'static str, no: &'static str| calc(move || if on.get() { yes } else { no });
                        let (bg, rim, ink) = (look("var(--tint)", "var(--paper)"), look("var(--face)", "var(--line)"), look("var(--tink)", "var(--ink-2)"));
                        view! {
                        <button type="button" data-hue=hue aria-pressed=at!(on) on:click=move |_| chosen.set(Some(key)) style=css!("box-sizing: border-box; background: {}; border: 2px solid {}; border-bottom: 5px solid {}; border-radius: 14px; height: 68px; padding: 0; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 4px; color: {}; font: 800 14px/1.2 Nunito, sans-serif; cursor: pointer", bg, rim, rim, ink)>
                            <Icon icon=icon size=24.0 fill="var(--fill)" stroke="var(--tink)" w=2.0 />
                            <span>{label}</span>
                        </button>
                        }
                    }).into_view()}
                </div>
                <div style="min-height: 156px; display: flex; flex-direction: column; gap: 6px">
                    <Show when=yes!(is_pic)>
                        <div style="display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 8px">
                            <Each list=pics key=|i, _| i let:f>
                                <button type="button" on:click=give(f) aria-label=at!(f.label) style="box-sizing: border-box; background: var(--paper); border: 2px solid var(--line); border-bottom: 5px solid var(--line); border-radius: 14px; padding: 4px; cursor: pointer">
                                    <Photo src=sig!(f.src) label=sig!(f.label) height=pic_h radius=9.0 />
                                </button>
                            </Each>
                        </div>
                    </Show>
                    <Show when=yes!(is_rows)>
                        <Each list=rows key=|i, _| i let:f>
                            <button type="button" on:click=give(f) style=css!("width: 100%; min-height: {}px; padding: 4px 8px; border: 0; border-radius: 12px; background: transparent; display: flex; align-items: center; gap: 10px; color: var(--ink); font: 800 15px/1.25 Nunito, sans-serif; text-align: left; cursor: pointer", row_h)>
                                <span style="flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap">
                                    <span>{txt!(f.label)}</span>
                                </span>
                                <FileTag kind=sig!(f.kind) />
                            </button>
                        </Each>
                    </Show>
                    <Show when=yes!(is_link)>
                        <div style="display: flex; flex-direction: column; gap: 10px; align-items: flex-end">
                            <input aria-label=t!("Dán link") placeholder=t!("Dán link vào đây") prop:value=txt!(url) on:input=move |e| url.set(event_target_value(&e)) on:keydown=on_url_key style="width: 100%; height: 46px; box-sizing: border-box; padding: 0 14px; border: 2px solid var(--line); border-bottom-width: 5px; border-radius: 14px; outline-color: var(--blue); background: var(--paper); color: var(--ink); font: 700 16px Nunito, sans-serif" />
                            <Button label=t!("Gắn link") on_press=move |_| add_url() />
                        </div>
                    </Show>
                    <Show when=yes!(has_pc)>
                        <button type="button" on:click=from_pc style=css!("width: 100%; min-height: {}px; padding: 4px 8px; border: 0; border-radius: 12px; background: transparent; display: flex; align-items: center; gap: 10px; color: var(--ink); font: 800 15px/1.25 Nunito, sans-serif; text-align: left; cursor: pointer; margin-top: auto; color: var(--blue)", row_h)>
                            <Icon icon=pc_icon size=21.0 fill="none" stroke="var(--blue)" w=2.4 />
                            <span>{txt!(pc_label)}</span>
                        </button>
                    </Show>
                </div>
            </div>
        </div>
    }
}
