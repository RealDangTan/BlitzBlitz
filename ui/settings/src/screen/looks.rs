//! Hai bảng chọn vẻ ngoài của app: hình nền của màn Tasks và icon app. Chưa có trên bản vẽ.
use super::panels::PanelBox;
use super::ui::Ui;
use crate::prelude::*;
use ::parts::{APP_ICONS, AppIcon, WALLS, Wall, icon_said};
use blitz_core::rewards::Gift;
use blitz_core::shop::{self, Lock};

#[component]
pub fn WallPanel(u: Ui) -> impl IntoView {
    let now = u.app.memo(|d, _| d.prefs().wall);
    let art = |id: &'static str| view! { <Wall id=id.to_owned() small=true /> }.into_any();
    let all = [Look { id: "", name: vi!("Nền trơn"), gift: None }]
        .into_iter()
        .chain(WALLS.map(|w| Look { id: w.id, name: w.name, gift: Some(Gift::Wall { code: w.id, name: w.name }) }))
        .collect::<Vec<_>>();
    let pick = move |id: &'static str| u.prefs(|p| p.wall = id.into());
    view! { <LookPanel u=u panel=Panel::Walls label=t!("Hình nền") now=now all=all art=art on_pick=pick /> }
}

#[component]
pub fn IconPanel(u: Ui) -> impl IntoView {
    let now = u.app.memo(move |d, _| u.app.local.with(|l| shop::app_icon(d, l).to_owned()));
    let art = |id: &'static str| {
        view! {
            <span style="height: 100%; display: flex; align-items: center; justify-content: center">
                <AppIcon code=id size=64.0 />
            </span>
        }
        .into_any()
    };
    let all = APP_ICONS.map(|i| Look { id: i.id, name: i.name, gift: Some(Gift::Icon { code: i.id, name: i.name }) }).to_vec();
    let pick = move |id: &'static str| {
        u.app.set_local(|l| l.icon = id.into());
        u.app.say(icon_said());
    };
    view! { <LookPanel u=u panel=Panel::Icons label=t!("Icon app") now=now all=all art=art on_pick=pick /> }
}

/// Một mẫu để chọn.
#[derive(Clone, Copy)]
struct Look {
    id: &'static str,
    name: &'static str,
    /// Hỏi còn khóa không thì hỏi theo món này. `None` là ai cũng dùng được.
    gift: Option<Gift>,
}

/// Lưới các mẫu. Mẫu còn khóa thì ghi luôn cách để có: Level mấy, hay bao nhiêu xu.
#[component]
fn LookPanel(
    u: Ui,
    panel: Panel,
    label: &'static str,
    /// Mã của mẫu đang dùng.
    now: Memo<String>,
    all: Vec<Look>,
    /// Hình của mẫu, trong một ô cao 84.
    art: fn(&'static str) -> AnyView,
    #[prop(into)] on_pick: On<&'static str>,
) -> impl IntoView {
    let gifts: Vec<(&'static str, Gift)> = all.iter().filter_map(|l| Some((l.id, l.gift?))).collect();
    let locks = u.app.memo(move |d, _| {
        let lock = shop::locks(d);
        gifts.iter().filter_map(|(id, gift)| Some((*id, lock(*gift)?))).collect::<Vec<_>>()
    });
    let cell = move |Look { id, name, .. }: Look| {
        let name = t!(name);
        let on = Memo::new(move |_| now.with(|now| now == id));
        // Mẫu đang dùng thì không khóa, kể cả khi Level tụt vì bỏ tick một việc.
        let lock = Memo::new(move |_| locks.with(|l| l.iter().find(|l| l.0 == id).map(|l| l.1)).filter(|_| !on.get()));
        let press = move |_: ev::MouseEvent| match lock.get_untracked() {
            Some(Lock::Shop(good)) => u.app.go.set(Some(Go::Shop(good.code.into()))),
            Some(lock) => u.app.say(lock.tell(name)),
            None => on_pick.call(id),
        };
        let tag = calc(move || lock.get().map(|l| l.tag()).unwrap_or_default());
        let dim = calc(move || if tag.with(String::is_empty) { "" } else { "opacity: .6" });
        let ring = calc(move || if on.get() { "0 0 0 3px var(--paper), 0 0 0 6px var(--blue)" } else { "inset 0 0 0 2px var(--line)" });
        let ink = calc(move || if on.get() { "var(--blue)" } else { "var(--ink)" });
        view! {
            <button type="button" role="radio" aria-checked=at!(on) on:click=press style=css!("min-width: 0; padding: 0; border: 0; background: transparent; color: {}; font: 800 15px/1.2 Nunito, sans-serif; text-align: center; cursor: pointer", ink)>
                <span style=css!("position: relative; isolation: isolate; display: block; height: 84px; margin-bottom: 7px; border-radius: 14px; overflow: hidden; background: var(--page); box-shadow: {}", ring)>
                    <span style=css!("position: absolute; inset: 2px; isolation: isolate; border-radius: 12px; overflow: hidden; {}", dim)>
                        {art(id)}
                    </span>
                    <Show when=yes!(tag)>
                        <span style="position: absolute; left: 50%; top: 50%; transform: translate(-50%, -50%); padding: 4px 9px 4px 7px; border-radius: 999px; background: var(--ink); display: inline-flex; align-items: center; gap: 4px; color: var(--paper); font: 800 13px/1.2 Nunito, sans-serif; white-space: nowrap">
                            <Icon icon="lock" size=13.0 fill="none" stroke="var(--paper)" w=3.0 />
                            <span>{txt!(tag)}</span>
                        </span>
                    </Show>
                </span>
                {name}
            </button>
        }
    };
    let close = On::from(move |_| u.st.panel.set(None));
    view! {
        <PanelBox u=u panel=panel>
            <div role="radiogroup" aria-label=label style="padding: 6px 6px 4px; display: grid; grid-template-columns: repeat(auto-fill, minmax(128px, 1fr)); gap: 16px 14px">
                {all.into_iter().map(cell).collect_view()}
            </div>
            {(!u.phone).then(|| view! {
                <div style="margin-top: 14px">
                    <Button label=t!("Đóng") kind="soft" on_press=close />
                </div>
            })}
        </PanelBox>
    }
}
