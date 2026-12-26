//! Bảng chọn hình nền của màn Tasks. Chưa có trên bản vẽ.
use super::panels::PanelBox;
use super::ui::Ui;
use crate::prelude::*;
use ::parts::{WALLS, Wall};
use blitz_core::rewards::Gift;
use blitz_core::shop::{self, Lock};

#[component]
pub fn WallPanel(u: Ui) -> impl IntoView {
    let now = u.app.memo(|d, _| d.prefs().wall);
    let locks = u.app.memo(|d, _| {
        let lock = shop::locks(d);
        WALLS.iter().filter_map(|w| Some((w.id, lock(Gift::Wall { code: w.id, name: w.name })?))).collect::<Vec<_>>()
    });
    let cell = move |id: &'static str, name: &'static str| {
        let on = Memo::new(move |_| now.with(|now| now == id));
        // Tấm đang dùng thì không khóa, kể cả khi Level tụt vì bỏ tick một việc.
        let lock = Memo::new(move |_| locks.with(|l| l.iter().find(|l| l.0 == id).map(|l| l.1)).filter(|_| !on.get()));
        let press = move |_: ev::MouseEvent| match lock.get_untracked() {
            Some(Lock::Shop(good)) => u.app.go.set(Some(Go::Shop(good.code.into()))),
            Some(lock) => u.app.say(lock.tell(name)),
            None => u.prefs(|p| p.wall = id.into()),
        };
        let tag = calc(move || lock.get().map(|l| l.tag()).unwrap_or_default());
        let dim = calc(move || if tag.with(String::is_empty) { "" } else { "opacity: .6" });
        let ring = calc(move || if on.get() { "0 0 0 3px var(--paper), 0 0 0 6px var(--blue)" } else { "inset 0 0 0 2px var(--line)" });
        let ink = calc(move || if on.get() { "var(--blue)" } else { "var(--ink)" });
        view! {
            <button type="button" role="radio" aria-checked=at!(on) on:click=press style=css!("min-width: 0; padding: 0; border: 0; background: transparent; color: {}; font: 800 15px/1.2 Nunito, sans-serif; text-align: center; cursor: pointer", ink)>
                <span style=css!("position: relative; isolation: isolate; display: block; height: 84px; margin-bottom: 7px; border-radius: 14px; overflow: hidden; background: var(--page); box-shadow: {}", ring)>
                    <span style=css!("position: absolute; inset: 2px; isolation: isolate; border-radius: 12px; overflow: hidden; {}", dim)>
                        <Wall id=id.to_owned() small=true />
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
        <PanelBox u=u panel=Panel::Walls>
            <div role="radiogroup" aria-label=t!("Hình nền") style="padding: 6px 6px 4px; display: grid; grid-template-columns: repeat(auto-fill, minmax(128px, 1fr)); gap: 16px 14px">
                {cell("", t!("Nền trơn"))}
                {WALLS.map(|w| cell(w.id, t!(w.name))).collect_view()}
            </div>
            {(!u.phone).then(|| view! {
                <div style="margin-top: 14px">
                    <Button label=t!("Đóng") kind="soft" on_press=close />
                </div>
            })}
        </PanelBox>
    }
}
