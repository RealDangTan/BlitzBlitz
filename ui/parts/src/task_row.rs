//! Từ TaskRow.dc.html của bản vẽ.
use crate::prelude::*;
use blitz_core::Tag;

#[component]
pub fn TaskRow(
    #[prop(into)] title: Signal<String>,
    #[prop(into, default = "high".into())] priority: Signal<&'static str>, // ["none","low","medium","high"]
    #[prop(into, default = t!("Hôm nay").into())] date: Signal<String>,
    #[prop(into, optional)] effort: Signal<&'static str>, // ["","15 phút","1 tiếng","nửa ngày","cả ngày"]
    #[prop(into, optional)] where_: Signal<String>,
    /// Ảnh đầu tiên trong mô tả, xem [`Photo`].
    #[prop(into, optional)]
    art: Signal<String>,
    #[prop(into, optional)] note: Signal<bool>,
    #[prop(into, optional)] done: Signal<bool>,
    /// Một dòng dài của kiểu xem danh sách, thay vì thẻ trong cột.
    #[prop(into, optional)]
    wide: Signal<bool>,
    #[prop(into, optional)] phone: Signal<bool>,
    #[prop(into, optional)] selected: Signal<bool>,
    #[prop(into, optional)] lifted: Signal<bool>,
    #[prop(into, optional)] tags: Signal<Vec<Tag>>,
    /// Chính việc này có đặt giờ nhắc.
    #[prop(into, optional)]
    alarm: Signal<bool>,
    /// Số Sub-task có đặt giờ nhắc.
    #[prop(into, optional)]
    alarms: Signal<usize>,
    #[prop(into, optional)] on_toggle: On,
    #[prop(into, optional)] on_open: On,
    #[prop(into, optional)] on_grab: On<ev::PointerEvent>,
) -> impl IntoView {
    let has_tags = calc(move || tags.with(|t| !t.is_empty()));
    let card = calc(move || !done.get() && (!wide.get() || phone.get()));
    let line = calc(move || !done.get() && wide.get() && !phone.get());
    // Bấm chỗ nào trên thẻ cũng mở. Nút tên việc vẫn có để dùng bằng bàn phím.
    let tap = move |e: ev::MouseEvent| {
        if off_button(&e) {
            on_open.call(e);
        }
    };
    let has_cover = calc(move || !art.get().is_empty() && !wide.get());
    let has_thumb = calc(move || !art.get().is_empty() && line.get());
    let look = calc(move || {
        let on = selected.get();
        if wide.get() {
            let side = if phone.get() { 8 } else { 14 };
            let bg = if on { "var(--sky)" } else { "transparent" };
            return format!("padding: 10px {side}px; border-radius: 12px; font-size: 16px; background: {bg}");
        }
        let wrap = if has_cover.get() { "flex-wrap: wrap; row-gap: 8px; " } else { "" };
        let (rim, bg) = if on { ("#4cc3ff", "var(--sky)") } else { ("var(--line)", "var(--paper)") };
        format!("padding: 8px 8px 8px 9px; border-radius: 14px; font-size: 15px; {wrap}border: 2px solid {rim}; border-bottom-width: 4px; background: {bg}")
    });
    let has_flag = calc(move || matches!(priority.get(), "high" | "medium"));
    let has_date = calc(move || !date.get().is_empty());
    let has_alarm = calc(move || alarm.get() || alarms.get() > 0);
    let has_when = calc(move || has_date.get() || has_alarm.get());
    let has_effort = calc(move || !effort.get().is_empty());
    let has_where = calc(move || !where_.get().is_empty());
    // Phần phụ dài hơn khi có tên nơi để, nên cũng xuống dòng sớm hơn.
    let long = calc(move || if has_where.get() { "long" } else { "" });
    let has_meta = calc(move || has_flag.get() || has_when.get() || has_effort.get() || has_where.get() || has_tags.get());
    // Chuông đi liền sau ngày, nên xuống dòng thì xuống cùng nhau.
    let when = move || view! {
        <span style="display: flex; align-items: center; gap: 7px">
            <Show when=yes!(has_date)>
                <DateTag date=date />
            </Show>
            <Show when=yes!(has_alarm)>
                <AlarmMark alarm=alarm alarms=alarms />
            </Show>
        </span>
    };
    view! {
        <div>
            <div role="listitem" data-grab data-lift=at!(lifted) on:pointerdown=fire!(on_grab) on:click=tap style=css!("width: 100%; box-sizing: border-box; display: flex; align-items: flex-start; gap: 10px; font-weight: 700; line-height: 1.35; cursor: pointer; {}", look)>
                <TaskCheck priority=priority done=done on_press=on_toggle />
                <Show when=yes!(has_cover)>
                    <button type="button" data-cover tabindex="-1" aria-hidden="true" on:click=fire!(on_open) style="order: -1; flex: 0 0 calc(100% + 17px); margin: -8px -8px 0 -9px; padding: 0; border: 0; border-radius: 12px 12px 0 0; overflow: hidden; background: transparent; cursor: pointer">
                        <Photo src=art height="120px" radius=0.0 />
                    </button>
                </Show>
                <Show when=yes!(card)>
                    <div style="flex: 1; min-width: 0; padding-top: 2px; display: flex; flex-direction: column; gap: 4px">
                        <div>
                            <button type="button" on:click=fire!(on_open) style="padding: 0; border: 0; background: transparent; color: inherit; font: inherit; text-align: left; text-wrap: pretty; cursor: pointer">
                                <span>{txt!(title)}</span>
                                <Show when=yes!(note)>
                                    <span aria-label=t!("có ghi chú") style="display: inline-block; vertical-align: -3px; margin-left: 4px">
                                        <Icon icon="text-align-start" size=16.0 fill="none" stroke="var(--ink-3)" w=2.6 />
                                    </span>
                                </Show>
                            </button>
                        </div>
                        <Show when=yes!(has_meta)>
                            <div style="display: flex; flex-wrap: wrap; align-items: center; gap: 4px 10px">
                                <Show when=yes!(has_flag)>
                                    <PriorityFlag priority=priority />
                                </Show>
                                <Show when=yes!(has_when)>{when()}</Show>
                                <Show when=yes!(has_effort)>
                                    <EffortTag effort=effort />
                                </Show>
                                <Show when=yes!(has_where)>
                                    <span style="color: var(--ink-3); font-weight: 800; font-size: 13px; line-height: 1.2; white-space: nowrap">
                                        <span>{txt!(where_)}</span>
                                    </span>
                                </Show>
                                <Show when=yes!(has_tags)>
                                    <span style="min-width: 0; max-width: 100%">
                                        <TagList tags=tags />
                                    </span>
                                </Show>
                            </div>
                        </Show>
                    </div>
                </Show>
                <Show when=yes!(line)>
                    <div style="flex: 1; min-width: 0; container: line / inline-size">
                        <div data-line=at!(long) style="display: flex; align-items: flex-start; gap: 4px 10px">
                            <div data-name style="flex: 1; min-width: 0; padding-top: 2px; display: flex; flex-wrap: wrap; align-items: center; gap: 2px 10px">
                                <button type="button" on:click=fire!(on_open) style="padding: 0; border: 0; background: transparent; color: inherit; font: inherit; text-align: left; text-wrap: pretty; cursor: pointer">
                                    <span>{txt!(title)}</span>
                                    <Show when=yes!(note)>
                                        <span aria-label=t!("có ghi chú") style="display: inline-block; vertical-align: -3px; margin-left: 4px">
                                            <Icon icon="text-align-start" size=16.0 fill="none" stroke="var(--ink-3)" w=2.6 />
                                        </span>
                                    </Show>
                                </button>
                                <Show when=yes!(has_tags)>
                                    <span style="min-width: 0; max-width: 100%">
                                        <TagList tags=tags />
                                    </span>
                                </Show>
                            </div>
                            <Show when=yes!(has_thumb)>
                                <button type="button" data-cover tabindex="-1" aria-hidden="true" on:click=fire!(on_open) style="flex: none; width: 34px; height: 34px; margin: -4px 4px -4px 0; padding: 0; border: 0; border-radius: 10px; overflow: hidden; background: transparent; cursor: pointer">
                                    <Photo src=art height="34px" radius=0.0 />
                                </button>
                            </Show>
                            <div data-meta style="flex: none; min-height: 26px; display: flex; align-items: center; gap: 12px">
                                <span style="flex: none; min-width: 70px">
                                    <Show when=yes!(has_flag)>
                                        <PriorityFlag priority=priority />
                                    </Show>
                                </span>
                                <span style="flex: none; min-width: 150px">
                                    <Show when=yes!(has_when)>{when()}</Show>
                                </span>
                                <span style="flex: none; min-width: 76px">
                                    <Show when=yes!(has_effort)>
                                        <EffortTag effort=effort />
                                    </Show>
                                </span>
                                <Show when=yes!(has_where)>
                                    <span style="flex: none; min-width: 84px; color: var(--ink-3); font-weight: 800; font-size: 13px; line-height: 1.2; white-space: nowrap">
                                        <span>{txt!(where_)}</span>
                                    </span>
                                </Show>
                            </div>
                        </div>
                    </div>
                </Show>
                <Show when=yes!(done)>
                    <div style="flex: 1; min-width: 0; padding-top: 2px; color: var(--ink-3); text-decoration: line-through; text-decoration-thickness: 2px; animation: bz-strike .35s ease">
                        <button type="button" on:click=fire!(on_open) style="padding: 0; border: 0; background: transparent; color: inherit; font: inherit; text-decoration: inherit; text-align: left; text-wrap: pretty; cursor: pointer">
                            <span>{txt!(title)}</span>
                        </button>
                    </div>
                    <Show when=yes!(has_where)>
                        <span style="flex: none; padding-top: 5px; color: var(--ink-3); font-weight: 800; font-size: 13px; line-height: 1.2; white-space: nowrap">
                            <span>{txt!(where_)}</span>
                        </span>
                    </Show>
                </Show>
            </div>
        </div>
    }
}
