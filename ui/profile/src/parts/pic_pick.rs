//! Chọn một tấm ảnh: lấy từ máy, hoặc lấy lại một ảnh đã có trong các Project. Ảnh bìa và ảnh của một kết quả dùng chung.
use crate::prelude::*;

/// Một ảnh của người dùng, sẵn để chọn.
#[derive(Clone, Debug, PartialEq)]
pub struct OwnPic {
    /// Viết như [`blitz_core::Cover::photo`].
    pub src: String,
    pub title: String,
    pub look: Look,
}

#[component]
pub fn PicPick(
    #[prop(into)] pics: Signal<Vec<OwnPic>>,
    /// Ảnh đang dùng, viết như [`OwnPic::src`].
    #[prop(into)]
    now: Signal<String>,
    /// Ô chọn từ máy đọc lên là gì.
    say: &'static str,
    #[prop(default = 4)] cols: u32,
    #[prop(into)] on_pick: On<String>,
    /// Người dùng vừa chọn một file ảnh từ máy.
    #[prop(into)]
    on_file: On<web_sys::File>,
) -> impl IntoView {
    let picked = move |e: ev::Event| {
        let input = event_target::<web_sys::HtmlInputElement>(&e);
        let file = input.files().and_then(|f| f.get(0));
        // Chọn lại đúng file đó lần nữa thì vẫn phải báo.
        input.set_value("");
        if let Some(file) = file {
            on_file.call(file);
        }
    };
    view! {
        <div>
            <div style=format!("display: grid; grid-template-columns: repeat({cols}, minmax(0, 1fr)); gap: 10px")>
                <span style="position: relative; height: 66px; box-sizing: border-box; border: 3px dashed var(--dash); border-radius: 14px; display: flex; align-items: center; justify-content: center; gap: 7px; color: var(--ink-2); font: 800 14px/1.2 Nunito, sans-serif">
                    <Icon icon="upload" size=19.0 fill="none" stroke="var(--ink-2)" w=2.6 />
                    {t!("Chọn từ máy")}
                    <input type="file" accept="image/*" aria-label=say title=say on:change=picked style="position: absolute; inset: 0; width: 100%; height: 100%; opacity: 0; font-size: 0; cursor: pointer" />
                </span>
                <Each list=pics key=|_, p| p.src.clone() let:p>
                    {
                        let on = Memo::new(move |_| now.with(|now| p.with(|p| *now == p.src)));
                        let ring = move || if on.get() { "0 0 0 3px var(--paper), 0 0 0 6px var(--blue)" } else { "inset 0 0 0 2px rgba(35, 40, 74, .12)" };
                        view! {
                            <button type="button" aria-label=at!(p.title) title=at!(p.title) aria-pressed=at!(on) on:click=move |_| on_pick.call(p.with_untracked(|p| p.src.clone())) style=move || format!("position: relative; height: 66px; padding: 0; border: 0; border-radius: 14px; overflow: hidden; background: transparent; box-shadow: {}; cursor: pointer", ring())>
                                <FileThumb f=sig!(p.look) {..} style="display: block; height: 100%" />
                            </button>
                        }
                    }
                </Each>
            </div>
        </div>
    }
}
