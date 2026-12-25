//! Từ BannerPick.dc.html của bản vẽ. Chọn ảnh bìa.
use crate::prelude::*;
use blitz_core::Cover;

/// Một ảnh của người dùng chọn được làm ảnh bìa.
#[derive(Clone, Debug, PartialEq)]
pub struct OwnPic {
    /// Viết như [`Cover::photo`].
    pub src: String,
    pub title: String,
    pub look: Look,
}

#[component]
pub fn BannerPick(
    #[prop(into)] look: Signal<Cover>,
    #[prop(into, optional)] pics: Signal<Vec<OwnPic>>,
    #[prop(optional)] phone: bool,
    #[prop(into, optional)] on_pick: On<Cover>,
    /// Người dùng vừa chọn một file ảnh từ máy.
    #[prop(into, optional)]
    on_file: On<web_sys::File>,
) -> impl IntoView {
    let cols = if phone { 3 } else { 4 };
    let ring = |on: bool| if on { "0 0 0 3px var(--paper), 0 0 0 6px var(--blue)" } else { "inset 0 0 0 2px rgba(35, 40, 74, .12)" };
    let own = calc(move || look.with(|k| !k.photo.is_empty()));
    let zet = calc(move || look.with(|k| k.zet));
    let arts = BANNERS.into_iter().map(|a| {
        let on = Memo::new(move |_| look.with(|k| k.photo.is_empty() && k.art == a.id));
        let press = move |_: ev::MouseEvent| on_pick.call(Cover { art: a.id.into(), photo: String::new(), ..look.get_untracked() });
        let mine = Cover { art: a.id.into(), ..Cover::default() };
        view! {
            <button type="button" aria-pressed=at!(on) on:click=press style=move || format!("padding: 0; border: 0; background: transparent; color: {}; font: 800 14px/1.2 Nunito, sans-serif; text-align: center; cursor: pointer", if on.get() { "var(--blue)" } else { "var(--ink)" })>
                <span style=move || format!("display: block; height: 66px; margin-bottom: 5px; border-radius: 14px; overflow: hidden; box-shadow: {}", ring(on.get()))>
                    <Banner look={mine} {..} style="display: block; height: 100%" />
                </span>
                {t!(a.name)}
            </button>
        }
    }).collect_view();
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
            <div style="width: 100%; color: var(--ink); font-family: Nunito, sans-serif">
                <h3 style="margin: 0 0 9px; font: 800 15px/1.3 Nunito, sans-serif; color: var(--ink-2)">
                    {t!("Mẫu có sẵn")}
                </h3>
                <div style=format!("display: grid; grid-template-columns: repeat({cols}, minmax(0, 1fr)); gap: 10px")>
                    {arts}
                </div>
                <h3 style="margin: 18px 0 9px; font: 800 15px/1.3 Nunito, sans-serif; color: var(--ink-2)">
                    {t!("Ảnh của bạn")}
                </h3>
                <div style=format!("display: grid; grid-template-columns: repeat({cols}, minmax(0, 1fr)); gap: 10px")>
                    <span style="position: relative; height: 66px; box-sizing: border-box; border: 3px dashed var(--dash); border-radius: 14px; display: flex; align-items: center; justify-content: center; gap: 7px; color: var(--ink-2); font: 800 14px/1.2 Nunito, sans-serif">
                        <Icon icon="upload" size=19.0 fill="none" stroke="var(--ink-2)" w=2.6 />
                        {t!("Chọn từ máy")}
                        <input type="file" accept="image/*" aria-label=t!("Chọn ảnh bìa từ máy") title=t!("Chọn ảnh bìa từ máy") on:change=picked style="position: absolute; inset: 0; width: 100%; height: 100%; opacity: 0; font-size: 0; cursor: pointer" />
                    </span>
                    <Each list=pics key=|_, p| p.src.clone() let:p>
                        {
                            let on = Memo::new(move |_| look.with(|k| p.with(|p| k.photo == p.src)));
                            let press = move |_: ev::MouseEvent| on_pick.call(Cover { photo: p.with_untracked(|p| p.src.clone()), y: 50.0, ..look.get_untracked() });
                            view! {
                                <button type="button" aria-label=at!(p.title) title=at!(p.title) aria-pressed=at!(on) on:click=press style=move || format!("position: relative; height: 66px; padding: 0; border: 0; border-radius: 14px; overflow: hidden; background: transparent; box-shadow: {}; cursor: pointer", ring(on.get()))>
                                    <FileThumb f=sig!(p.look) {..} style="display: block; height: 100%" />
                                </button>
                            }
                        }
                    </Each>
                </div>
                <div style="margin-top: 14px; min-height: 44px; display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 6px 18px">
                    <Switch on=zet label=t!("Zét đứng trên ảnh bìa") what="" phone=phone on_press=move |_| {
                        let k = look.get_untracked();
                        on_pick.call(Cover { zet: !k.zet, ..k });
                    } />
                    <Show when=yes!(own)>
                        <span style="display: flex; align-items: center; gap: 7px; font-size: 15px; font-weight: 700; color: var(--ink-2)">
                            <Icon icon="hand" size=19.0 fill="none" stroke="var(--ink-2)" w=2.4 />
                            {t!("Kéo ảnh trên bìa để chọn phần muốn thấy")}
                        </span>
                    </Show>
                </div>
            </div>
        </div>
    }
}
