//! Từ NoteCard.dc.html của bản vẽ: một ghi chú trên bảng, nhìn như giấy dán. Nó là Task đủ thuộc tính nhưng không có ô tick.
use crate::prelude::*;
use blitz_core::note::{Mark, Peek};
use blitz_core::{Form, Tag};

/// Độ nghiêng của tờ giấy, tính từ id: mỗi ghi chú một khác, mà lần nào vẽ lại cũng vậy.
pub fn paper_tilt(id: &str) -> f64 {
    const TILTS: [f64; 6] = [-0.8, 0.6, -0.4, 0.9, 0.3, -0.6];
    let n = id.bytes().fold(7_u32, |n, b| n.wrapping_mul(31).wrapping_add(b.into()));
    TILTS[n as usize % TILTS.len()]
}

/// Câu báo sau khi đổi một việc thành ghi chú, hoặc đổi ngược lại.
pub fn turned_text(title: &str, form: Form) -> String {
    t!("“{title}” giờ là {}", form.label().to_lowercase(), title)
}

#[component]
pub fn NoteCard(
    #[prop(into)] title: Signal<String>,
    /// Vài dòng đầu của mô tả, đã bỏ dấu Markdown.
    #[prop(into, optional)]
    body: Signal<Vec<Peek>>,
    #[prop(into, default = "yellow".into())] hue: Signal<&'static str>, // ["yellow","sky","coral","grape","mint","pink"]
    #[prop(into, optional)] tags: Signal<Vec<Tag>>,
    #[prop(into, optional)] date: Signal<String>,
    #[prop(into, optional)] alarm: Signal<bool>,
    /// Số Sub-task có đặt giờ nhắc.
    #[prop(into, optional)]
    alarms: Signal<usize>,
    /// Ảnh đầu tiên trong mô tả, xem [`Photo`].
    #[prop(into, optional)]
    art: Signal<String>,
    #[prop(into, optional)] where_: Signal<String>,
    /// Tờ giấy nghiêng mấy độ, xem [`paper_tilt`]. Dòng dài của danh sách thì luôn thẳng.
    #[prop(into, optional)]
    tilt: Signal<f64>,
    /// Một dòng dài của kiểu xem danh sách.
    #[prop(into, optional)]
    wide: Signal<bool>,
    #[prop(into, optional)] phone: Signal<bool>,
    #[prop(into, optional)] selected: Signal<bool>,
    #[prop(into, optional)] lifted: Signal<bool>,
    #[prop(into, optional)] on_open: On,
    #[prop(into, optional)] on_grab: On<ev::PointerEvent>,
) -> impl IntoView {
    let card = calc(move || !wide.get());
    let line = calc(move || wide.get() && !phone.get());
    let strip = calc(move || wide.get() && phone.get());
    let has_art = calc(move || card.get() && !art.with(String::is_empty));
    let has_thumb = calc(move || wide.get() && !art.with(String::is_empty));
    let has_body = calc(move || !body.with(Vec::is_empty));
    // Dòng của danh sách chỉ cần đủ để nhận ra là ghi chú gì.
    let few = calc(move || body.with(|b| b.iter().take(3).cloned().collect::<Vec<_>>()));
    let has_date = calc(move || !date.with(String::is_empty));
    let has_alarm = calc(move || alarm.get() || alarms.get() > 0);
    let has_when = calc(move || has_date.get() || has_alarm.get());
    let has_where = calc(move || !where_.with(String::is_empty));
    let has_tags = calc(move || tags.with(|t| !t.is_empty()));
    let has_meta = calc(move || has_when.get() || has_where.get() || has_tags.get());
    let long = calc(move || if has_where.get() { "long" } else { "" });
    let tap = move |e: ev::MouseEvent| {
        if off_button(&e) {
            on_open.call(e);
        }
    };
    let look = calc(move || {
        let rim = if selected.get() { "0 0 0 3px #4cc3ff" } else { "0 0 0 0 transparent" };
        match (wide.get(), phone.get()) {
            (false, _) => format!("min-height: 92px; padding: 11px 14px 14px 13px; border-radius: 7px; box-shadow: {rim}; rotate: {}deg; font-size: 15px", tilt.get()),
            (true, false) => format!("margin: 4px 0; padding: 9px 14px; border-radius: 9px; box-shadow: {rim}; font-size: 16px"),
            (true, true) => format!("margin: 5px 0; padding: 10px 12px 11px 8px; border-radius: 9px; box-shadow: {rim}; font-size: 16px"),
        }
    });
    // Góc giấy gập lên: cắt chéo góc dưới bên phải của tờ giấy rồi đặt miếng gập vào đó.
    let fold = calc(move || if wide.get() { 13 } else { 20 });
    let paper = calc(move || {
        let f = fold.get();
        format!("position: absolute; z-index: -1; inset: 0; border-radius: inherit; background: linear-gradient(172deg, var(--light), var(--halo) 78%); clip-path: polygon(0 0, 100% 0, 100% calc(100% - {f}px), calc(100% - {f}px) 100%, 0 100%)")
    });
    let flap = calc(move || format!("position: absolute; z-index: -1; right: 0; bottom: 0; width: {0}px; height: {0}px; border-radius: 6px 0 0; background: linear-gradient(to bottom right, var(--face) 50%, transparent 50.5%); filter: drop-shadow(-1px -1px 1px rgba(35, 40, 74, .16))", fold.get()));
    let name = move || view! {
        <button type="button" on:click=fire!(on_open) style="max-width: 100%; padding: 0; border: 0; background: transparent; color: inherit; font: inherit; font-weight: 800; text-align: left; text-wrap: pretty; overflow-wrap: anywhere; cursor: pointer">
            <span>{txt!(title)}</span>
        </button>
    };
    let when = move || view! {
        <span style="display: flex; align-items: center; gap: 7px">
            <Show when=yes!(has_date)>
                <span style="display: flex; align-items: center; gap: 4px; font-weight: 800; font-size: 13px; line-height: 1.2">
                    <Icon icon="calendar" size=14.0 fill="none" stroke="var(--hink)" w=2.4 />
                    <span>{txt!(date)}</span>
                </span>
            </Show>
            <Show when=yes!(has_alarm)>
                <AlarmMark alarm=alarm alarms=alarms ink="var(--hink)" />
            </Show>
        </span>
    };
    let place = move || view! {
        <span style="font-weight: 800; font-size: 13px; line-height: 1.2; white-space: nowrap">
            <span>{txt!(where_)}</span>
        </span>
    };
    let labels = move || view! {
        <span style="min-width: 0; max-width: 100%">
            <TagList tags=tags ink="var(--hink)" />
        </span>
    };
    let meta = move || view! {
        <Show when=yes!(has_meta)>
            <div style="margin-top: auto; padding-top: 3px; display: flex; flex-wrap: wrap; align-items: center; gap: 4px 10px">
                <Show when=yes!(has_when)>{when()}</Show>
                <Show when=yes!(has_where)>{place()}</Show>
                <Show when=yes!(has_tags)>{labels()}</Show>
            </div>
        </Show>
    };
    let thumb = move || view! {
        <Show when=yes!(has_thumb)>
            <button type="button" data-cover tabindex="-1" aria-hidden="true" on:click=fire!(on_open) style="flex: none; width: 34px; height: 34px; margin: -4px 4px -4px 0; padding: 0; border: 0; border-radius: 6px; overflow: hidden; background: transparent; cursor: pointer">
                <Photo src=art height="34px" radius=0.0 />
            </button>
        </Show>
    };
    let pin = || view! {
        <span aria-hidden="true" style="flex: none; width: 24px; padding-top: 2px; display: flex; justify-content: center">
            <Icon icon="sticky-note" size=20.0 fill="var(--fill)" stroke="var(--tink)" w=2.0 />
        </span>
    };
    view! {
        <div>
            <div role="listitem" data-grab data-hue=at!(hue) data-lift=at!(lifted) on:pointerdown=fire!(on_grab) on:click=tap style=css!("position: relative; isolation: isolate; color-scheme: light; box-sizing: border-box; width: 100%; display: flex; gap: 10px; color: var(--hink); font-weight: 700; line-height: 1.35; filter: drop-shadow(0 2px 2px rgba(35, 40, 74, .2)); cursor: pointer; {}", look)>
                <span aria-hidden="true" style=at!(paper) />
                <span aria-hidden="true" style=at!(flap) />
                <Show when=yes!(card)>
                    <div style="flex: 1; min-width: 0; display: flex; flex-direction: column; gap: 6px">
                        <Show when=yes!(has_art)>
                            <button type="button" data-cover tabindex="-1" aria-hidden="true" on:click=fire!(on_open) style="margin: -2px -4px 2px -3px; padding: 0; border: 0; border-radius: 5px; overflow: hidden; background: transparent; cursor: pointer">
                                <Photo src=art height="112px" radius=0.0 />
                            </button>
                        </Show>
                        <div style="font-size: 16px; line-height: 1.3">{name()}</div>
                        <Show when=yes!(has_body)>
                            <PaperLines lines=body />
                        </Show>
                        {meta()}
                    </div>
                </Show>
                <Show when=yes!(strip)>
                    {pin()}
                    <div style="flex: 1; min-width: 0; padding-top: 2px; display: flex; flex-direction: column; gap: 4px">
                        <div>{name()}</div>
                        <Show when=yes!(has_body)>
                            <PaperLines lines=few most=1 />
                        </Show>
                        {meta()}
                    </div>
                    {thumb()}
                </Show>
                <Show when=yes!(line)>
                    {pin()}
                    <div style="flex: 1; min-width: 0; container: line / inline-size">
                        <div data-line=at!(long) style="display: flex; align-items: flex-start; gap: 4px 10px">
                            <div data-name style="flex: 1; min-width: 0; padding-top: 2px; display: flex; flex-direction: column; gap: 3px">
                                <div style="display: flex; flex-wrap: wrap; align-items: center; gap: 2px 10px">
                                    {name()}
                                    <Show when=yes!(has_tags)>{labels()}</Show>
                                </div>
                                <Show when=yes!(has_body)>
                                    <PaperLines lines=few most=1 row=true />
                                </Show>
                            </div>
                            {thumb()}
                            <div data-meta style="flex: none; min-height: 26px; display: flex; align-items: center; gap: 12px">
                                <Show when=yes!(has_when)>{when()}</Show>
                                <Show when=yes!(has_where)>{place()}</Show>
                            </div>
                        </div>
                    </div>
                </Show>
            </div>
        </div>
    }
}

/// Mô tả đọc lướt trên giấy: không còn dấu Markdown, dòng Sub-task có một ô nhỏ đã tick hay chưa.
#[component]
fn PaperLines(
    lines: Signal<Vec<Peek>>,
    /// Mỗi dòng chữ dài thì cắt sau bấy nhiêu hàng.
    #[prop(default = 3)]
    most: u8,
    /// Nằm nối nhau trên một hàng; dòng nào không đủ chỗ thì khuất đi trọn vẹn.
    #[prop(optional)]
    row: bool,
) -> impl IntoView {
    let look = if row { "height: 20px; display: flex; flex-wrap: wrap; gap: 4px 14px; overflow: hidden" } else { "display: flex; flex-direction: column; gap: 3px" };
    view! {
        <div style=format!("{look}; font-size: 14px; line-height: 20px")>
            <Each list=lines key=|i, _| i let:l>
                {
                let is = move |mark: Mark| calc(move || l.with(|l| l.mark == mark));
                let (dot, open, done) = (is(Mark::Dot), is(Mark::Open), is(Mark::Done));
                let ink = calc(move || match l.with(|l| l.mark) {
                    Mark::Head => "font-weight: 800",
                    Mark::Done => "text-decoration: line-through; opacity: .72",
                    _ => "",
                });
                view! {
                    <div style="max-width: 100%; min-width: 0; display: flex; align-items: flex-start; gap: 7px">
                        <Show when=yes!(dot)>
                            <span aria-hidden="true" style="flex: none; width: 5px; height: 5px; margin: 8px 2px 0 4px; border-radius: 50%; background: var(--hink)" />
                        </Show>
                        <Show when=yes!(open)>
                            <span role="img" aria-label=t!("chưa xong") style="flex: none; width: 14px; height: 14px; margin-top: 3px; box-sizing: border-box; border: 2px solid var(--hink); border-radius: 4px; background: rgba(255, 255, 255, .6)" />
                        </Show>
                        <Show when=yes!(done)>
                            <span role="img" aria-label=t!("đã xong") style="flex: none; width: 14px; height: 14px; margin-top: 3px; border-radius: 4px; background: var(--hink); display: flex; align-items: center; justify-content: center">
                                <Icon icon="check" size=10.0 fill="none" stroke="var(--halo)" w=4.4 />
                            </span>
                        </Show>
                        <span style=move || format!("min-width: 0; display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: {most}; overflow: hidden; overflow-wrap: anywhere; {}", ink.get())>
                            <span>{move || l.with(|l| l.text.clone())}</span>
                        </span>
                    </div>
                }
                }
            </Each>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_note_keeps_its_own_slight_tilt() {
        let ids = ["t49", "t50", "t51", "t52", "t53", "t54"];
        let tilts = ids.map(paper_tilt);
        assert_eq!(tilts, ids.map(paper_tilt));
        assert!(tilts.iter().all(|t| t.abs() < 1.0));
        assert!(tilts.iter().any(|t| *t != tilts[0]));
    }
}
