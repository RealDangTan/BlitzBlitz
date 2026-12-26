//! Từ BannerPick.dc.html của bản vẽ. Chọn ảnh bìa.
use crate::prelude::*;
use blitz_core::{Cover, rewards};

#[component]
pub fn BannerPick(
    #[prop(into)] look: Signal<Cover>,
    #[prop(into, optional)] pics: Signal<Vec<OwnPic>>,
    #[prop(optional)] phone: bool,
    /// Level của người dùng, để khóa những mẫu là quà của Level chưa tới. Bỏ trống thì không khóa mẫu nào.
    #[prop(into, default = i64::MAX.into())]
    level: Signal<i64>,
    #[prop(into, optional)] on_pick: On<Cover>,
    /// Vừa bấm một mẫu còn khóa: tên của nó và Level sẽ mở nó.
    #[prop(into, optional)]
    on_shut: On<(&'static str, i64)>,
    /// Người dùng vừa chọn một file ảnh từ máy.
    #[prop(into, optional)]
    on_file: On<web_sys::File>,
) -> impl IntoView {
    let (cols, high) = if phone { (3, 66) } else { (5, 58) };
    let ring = |on: bool| if on { "0 0 0 3px var(--paper), 0 0 0 6px var(--blue)" } else { "inset 0 0 0 2px rgba(35, 40, 74, .12)" };
    let own = calc(move || look.with(|k| !k.photo.is_empty()));
    let zet = calc(move || look.with(|k| k.zet));
    let arts = BANNERS.into_iter().map(|a| {
        let on = Memo::new(move |_| look.with(|k| k.photo.is_empty() && k.art == a.id));
        // Mẫu đang dùng thì không khóa, kể cả khi Level tụt vì bỏ tick một việc.
        let shut = calc(move || rewards::cover_level(a.id).filter(|n| *n > level.get() && !on.get()));
        let press = move |_: ev::MouseEvent| match shut.get_untracked() {
            Some(n) => on_shut.call((t!(a.name), n)),
            None => on_pick.call(Cover { art: a.id.into(), photo: String::new(), ..look.get_untracked() }),
        };
        let lock = calc(move || shut.get().map(|n| format!("Level {n}")).unwrap_or_default());
        let dim = calc(move || if shut.get().is_some() { "opacity: .5" } else { "" });
        let mine = Cover { art: a.id.into(), ..Cover::default() };
        view! {
            <button type="button" aria-pressed=at!(on) on:click=press style=move || format!("padding: 0; border: 0; background: transparent; color: {}; font: 800 14px/1.2 Nunito, sans-serif; text-align: center; cursor: pointer", if on.get() { "var(--blue)" } else { "var(--ink)" })>
                <span style=move || format!("position: relative; display: block; height: {high}px; margin-bottom: 5px; border-radius: 14px; overflow: hidden; box-shadow: {}", ring(on.get()))>
                    <span style=css!("display: block; height: 100%; {}", dim)>
                        <Banner look={mine} {..} style="display: block; height: 100%" />
                    </span>
                    <Show when=yes!(lock)>
                        <span style="position: absolute; left: 50%; top: 50%; transform: translate(-50%, -50%); padding: 4px 9px 4px 7px; border-radius: 999px; background: var(--ink); display: inline-flex; align-items: center; gap: 4px; color: var(--paper); font: 800 13px/1.2 Nunito, sans-serif; white-space: nowrap">
                            <Icon icon="lock" size=13.0 fill="none" stroke="var(--paper)" w=3.0 />
                            <span>{txt!(lock)}</span>
                        </span>
                    </Show>
                </span>
                {t!(a.name)}
            </button>
        }
    }).collect_view();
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
                <PicPick pics=pics now=sig!(look.photo) say=t!("Chọn ảnh bìa từ máy") cols=if phone { 3 } else { 4 } on_pick=move |photo| on_pick.call(Cover { photo, y: 50.0, ..look.get_untracked() }) on_file=on_file />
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
