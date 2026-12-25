//! D4. Ba việc hôm nay: ba trọng tâm của hôm nay, không hơn. Ô nào trống thì bấm vào để chọn.

use super::super::state::State;
use super::now::{FewLines, few};
use super::{Brief, Pinned, is_enter};
use crate::prelude::*;
use blitz_core::rules::PICKS_A_DAY;
use blitz_core::today::pick_ideas;
use blitz_core::wire::WidgetKind;
use blitz_core::{Plan, Task, focus};

const KIND: WidgetKind = WidgetKind::Three;
/// Màu của số 1, 2, 3.
const HUES: [Word; PICKS_A_DAY] = ["yellow", "sky", "coral"];
/// Gợi ý chừng này việc là đủ để chọn, việc khác thì gõ tên.
const IDEAS: usize = 4;

#[component]
pub fn ThreePin() -> impl IntoView {
    let s = State::here();
    let tasks = s.app.memo(focus::three);
    let picking = RwSignal::new(false);
    let text = RwSignal::new(String::new());
    let ideas = s.app.memo(|d, clock| pick_ideas(d, clock).into_iter().take(IDEAS).collect::<Vec<Task>>());

    let slots = Memo::new(move |_| (tasks.with(Vec::len)..PICKS_A_DAY).collect::<Vec<usize>>());
    let room = calc(move || slots.with(|l| !l.is_empty()));
    let asks = calc(move || room.get() && picking.get());
    // Đang chọn thì bảng chọn đứng vào chỗ các ô trống, để widget không dài thêm quá nhiều.
    let empty = calc(move || if picking.get() { Vec::new() } else { slots.get() });

    let stop = move || {
        picking.set(false);
        text.set(String::new());
    };
    // Chọn xong một việc thì bảng vẫn mở cho ô kế, đủ ba thì khép.
    Effect::new(move |_| {
        if slots.with(Vec::is_empty) {
            stop();
        }
    });
    let choose = move |task: Id| s.app.send(Action::Pick { task, day: s.app.now().today() });
    let on_text = On::<String>::from(move |t: String| text.set(t));
    let add = move |e: ev::KeyboardEvent| {
        if e.key() == "Escape" {
            e.stop_propagation();
            stop();
            return;
        }
        let title = text.get_untracked().trim().to_owned();
        if !is_enter(&e) || title.is_empty() {
            return;
        }
        e.prevent_default();
        let app = s.app;
        spawn_local(async move {
            let plan = Some(Plan::on(app.now().today()));
            match app.act(Action::Add(Draft { title, plan, ..Draft::default() })).await {
                Ok(reply) => {
                    text.try_set(String::new());
                    if let Some(id) = reply.made.into_iter().next() {
                        choose(id);
                    }
                }
                Err(e) => app.say(e.0),
            }
        });
    };
    let rows = calc(move || few(ideas.get(), choose));

    let left = calc(move || {
        let (open, all) = tasks.with(|l| (l.iter().filter(|t| t.is_open()).count(), l.len()));
        match (open, all) {
            (0, 0) => t!("chọn ba việc nhé").to_owned(),
            (0, PICKS_A_DAY) => t!("đủ ba việc!").to_owned(),
            (0, all) => t!("xong {all} việc", all),
            (n, _) => t!("còn {n} việc", n),
        }
    });
    let brief = calc(move || {
        let done = tasks.with(|l| l.iter().filter(|t| t.is_done()).count());
        let short = if tasks.with(Vec::is_empty) { String::new() } else { format!("{done}/{PICKS_A_DAY}") };
        Brief { text: left.get(), short, bright: done == PICKS_A_DAY, ..Brief::of(KIND) }
    });
    let head = s.head(KIND);
    view! {
        <Pinned kind=KIND brief=brief>
            <WidgetBox title=KIND.label() icon="star" hue="yellow" float=head.float pinned=head.pinned on_fold=head.fold on_pin=head.off on_grab=head.grab>
                <div style="padding-right: 2px; display: flex; flex-direction: column; gap: 8px">
                    <Each list=calc(move || tasks.get().into_iter().enumerate().collect::<Vec<_>>()) key=|_, (_, t)| t.id.clone() let:row>
                        <Line row=row />
                    </Each>
                    <Each list=empty key=|_, i| *i let:i>
                        <button type="button" on:click=move |_| picking.set(true) data-hue=move || HUES[i.get() % HUES.len()] style="width: 100%; min-height: 62px; box-sizing: border-box; padding: 6px 12px 6px 6px; border: 2px dashed var(--line-2); border-radius: 17px; background: var(--paper); display: flex; align-items: center; gap: 12px; text-align: left; cursor: pointer">
                            <span style="flex: none; width: 42px; height: 46px; border-radius: 12px; background: var(--tint); color: var(--tink); display: flex; align-items: center; justify-content: center; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; font-size: 25px; line-height: 1.15">
                                <span>{move || (i.get() + 1).to_string()}</span>
                            </span>
                            <span style="font: 800 16px/20px Nunito, sans-serif; color: var(--ink-3)">{t!("Chọn một việc")}</span>
                        </button>
                    </Each>
                    <Show when=yes!(asks)>
                        <div style="padding: 6px; border: 2px solid var(--line); border-radius: 17px; background: var(--paper); animation: bz-drop .16s ease">
                            <FewLines rows=rows />
                            <div style="margin-top: 4px; display: flex; align-items: center; gap: 4px">
                                <div style="flex: 1; min-width: 0">
                                    <AddLine hint=t!("Gõ việc mới") value=text on_text=on_text on_key=add />
                                </div>
                                <IconButton icon="x" label=t!("Thôi" @ "nút") kind="plain" size=40.0 glyph=18.0 w=2.4 on_press=move |_: ev::MouseEvent| stop() />
                            </div>
                        </div>
                    </Show>
                </div>
            </WidgetBox>
        </Pinned>
    }
}

/// Một trọng tâm. Bấm đâu trên dòng cũng là tick.
#[component]
fn Line(row: Signal<(usize, Task)>) -> impl IntoView {
    let s = State::here();
    let done = calc(move || row.with(|(_, t)| t.is_done()));
    let open = calc(move || !done.get());
    let title = calc(move || row.with(|(_, t)| t.title.clone()));
    let number = calc(move || row.with(|(i, _)| i + 1));
    let hue = calc(move || if done.get() { "mint" } else { row.with(|(i, _)| HUES[i % HUES.len()]) });
    let look = calc(move || match done.get() {
        true => "border-color: var(--light); background: var(--tint)",
        false => "border-color: var(--line); background: var(--paper)",
    });
    let ink = calc(move || match done.get() {
        true => "color: var(--ink-2); text-decoration: line-through",
        false => "color: var(--ink)",
    });
    view! {
        <button type="button" on:click=move |_| s.flip(&row.with_untracked(|(_, t)| t.id.clone())) aria-pressed=at!(done) data-hue=at!(hue) style=css!("width: 100%; min-height: 62px; box-sizing: border-box; padding: 6px 12px 6px 6px; border-width: 2px 2px 4px; border-style: solid; border-radius: 17px; {}; display: flex; align-items: center; gap: 12px; text-align: left; cursor: pointer; transition: background .16s ease", look)>
            <span style="flex: none; width: 42px; height: 46px; border-radius: 12px; background: var(--face); color: var(--hink); display: flex; align-items: center; justify-content: center; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; font-size: 25px; line-height: 1.15">
                <Show when=yes!(open)>
                    <span>{txt!(number)}</span>
                </Show>
                <Show when=yes!(done)>
                    <span style="animation: bz-tick .3s ease">
                        <Icon icon="check" size=25.0 fill="none" stroke="var(--hink)" w=3.8 />
                    </span>
                </Show>
            </span>
            <span style=css!("min-width: 0; font: 800 16px/20px Nunito, sans-serif; {}; text-wrap: balance; overflow-wrap: anywhere", ink)>
                <span>{txt!(title)}</span>
            </span>
        </button>
    }
}
