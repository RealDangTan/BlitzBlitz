//! Từ LinkedTask.dc.html của bản vẽ: dạng gọn của một Task trên mặt vẽ. Sửa đầy đủ thì mở thẻ ra.
use crate::prelude::*;
use ::parts::AlarmMark;
use blitz_core::{Form, Tag};

/// Một hàng nhãn. Dài quá thì cắt, để thẻ luôn đúng cỡ mà mặt vẽ đã tính.
const ROW: &str = "display: flex; align-items: center; gap: 10px; white-space: nowrap; overflow: hidden";

#[component]
pub fn LinkedTask(
    #[prop(into, default = "Vẽ 3 phương án màn chọn góc ngồi".into())] title: Signal<String>,
    #[prop(into, default = "Company A".into())] folder: Signal<String>,
    #[prop(into, default = "high".into())] priority: Signal<&'static str>, // ["none","low","medium","high"]
    #[prop(into, optional)] done: Signal<bool>,
    /// Ghi chú và đếm ngày thì có dấu riêng thay cho ô tick.
    #[prop(into, optional)]
    form: Signal<Form>,
    #[prop(into, default = "yellow".into())] hue: Signal<&'static str>, // ["yellow","sky","coral","grape","mint","pink"]
    #[prop(into, default = "sticky-note".into())] icon: Signal<String>,
    /// Như của [`CardFace`].
    #[prop(into, optional)]
    when: Signal<String>,
    #[prop(into, optional)] rings: Signal<bool>,
    #[prop(into, optional)] due: Signal<String>,
    #[prop(into, optional)] near: Signal<bool>,
    #[prop(into, optional)] steps: Signal<String>,
    #[prop(into, optional)] tags: Signal<Vec<Tag>>,
    #[prop(into, optional)] on_tick: On,
) -> impl IntoView {
    let todo = calc(move || form.get() == Form::Todo);
    let paper = calc(move || !todo.get());
    let kind = calc(move || t!("{} trong ", form.get().label()));
    let look = calc(move || if done.get() { "color: var(--ink-3); text-decoration: line-through" } else { "" });
    let has_pr = calc(move || todo.get() && priority.get() != "none");
    let has_tags = calc(move || tags.with(|t| !t.is_empty()));
    let first = calc(move || has_pr.get() || rings.get() || !when.with(String::is_empty));
    let second = calc(move || has_tags.get() || !due.with(String::is_empty) || !steps.with(String::is_empty));
    let tall = calc(move || card_tall(second.get()));
    let due_ink = calc(move || if near.get() { "var(--red)" } else { "var(--ink-3)" });
    let steps_say = calc(move || t!("{} Sub-task đã xong", steps.get()));
    view! {
        <div>
            <div style=css!("width: 100%; min-height: {}px; box-sizing: border-box; background: var(--paper); border: 2px solid var(--blue); border-bottom: 7px solid var(--blue); border-radius: 18px; padding: 14px 16px; display: flex; flex-direction: column; gap: 10px", tall)>
                <div style="display: flex; align-items: center; gap: 7px; color: var(--blue); font-size: 14px; font-weight: 800">
                    <Icon icon="link" size=18.0 fill="none" stroke="var(--blue)" w=2.6 />
                    <span style="min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap">
                        <span>{txt!(kind)}</span>
                        <span>{txt!(folder)}</span>
                    </span>
                </div>
                <div style="display: flex; align-items: flex-start; gap: 10px">
                    <div data-hue=at!(hue) style="flex: none; margin-top: 1px">
                        <Show when=yes!(todo)>
                            <TaskCheck priority=priority done=done size=26.0 on_press=on_tick />
                        </Show>
                        <Show when=yes!(paper)>
                            <Icon icon=icon size=26.0 fill="var(--fill)" stroke="var(--tink)" w=2.0 />
                        </Show>
                    </div>
                    <span style=css!("flex: 1; min-width: 0; max-height: 45px; overflow: hidden; overflow-wrap: anywhere; display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 2; font-size: 17px; line-height: 1.3; font-weight: 800; {}", look)>
                        <span>{txt!(title)}</span>
                    </span>
                </div>
                <Show when=yes!(first)>
                    <div style=ROW>
                        <Show when=yes!(has_pr)>
                            <PriorityFlag priority=priority />
                        </Show>
                        <Show when=yes!(when)>
                            <DateTag date=when />
                        </Show>
                        <Show when=yes!(rings)>
                            <AlarmMark alarm=true />
                        </Show>
                    </div>
                </Show>
                <Show when=yes!(second)>
                    <div style=ROW>
                        <Show when=yes!(due)>
                            <span style=css!("display: flex; align-items: center; gap: 4px; color: {}; font-weight: 800; font-size: 13px; line-height: 1.2", due_ink)>
                                <Icon icon="flag" size=14.0 fill="none" stroke=due_ink w=2.4 />
                                <span>{txt!(due)}</span>
                            </span>
                        </Show>
                        <Show when=yes!(steps)>
                            <span aria-label=at!(steps_say) title=at!(steps_say) style="display: flex; align-items: center; gap: 4px; color: var(--ink-3); font-weight: 800; font-size: 13px; line-height: 1.2">
                                <Icon icon="list-checks" size=15.0 fill="none" stroke="var(--ink-3)" w=2.4 />
                                <span>{txt!(steps)}</span>
                            </span>
                        </Show>
                        <Show when=yes!(has_tags)>
                            <span style="flex: 1; min-width: 0">
                                <TagList tags=tags />
                            </span>
                        </Show>
                    </div>
                </Show>
            </div>
        </div>
    }
}
