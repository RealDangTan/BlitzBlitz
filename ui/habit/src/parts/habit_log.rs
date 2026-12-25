//! Lời kể của một ngày làm Habit: sức hôm đó và vài dòng chữ. Bản vẽ chưa có phần này.
use crate::prelude::*;
use blitz_core::rules::FEELS;

const TITLE: &str = "font-size: 18px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.15";

/// Tên và màu của từng mức sức. Nói về pin còn hay hết, không nói làm giỏi hay dở. 0 là không chọn.
fn feel_name(feel: u8) -> &'static str {
    ["", t!("Cạn"), t!("Hơi mệt"), t!("Bình thường"), t!("Khỏe"), t!("Căng tràn")][usize::from(feel.min(FEELS))]
}

fn feel_hue(feel: u8) -> &'static str {
    ["gray", "coral", "yellow", "sky", "mint", "grape"][usize::from(feel.min(FEELS))]
}

/// Cục pin có mặt: đầy tới đâu thì tươi tới đó.
#[component]
fn FeelArt(#[prop(into)] feel: Signal<u8>, size: f64) -> impl IntoView {
    let hue = calc(move || feel_hue(feel.get()));
    let fill = calc(move || [0, 8, 14, 20, 26, 32][usize::from(feel.get().min(FEELS))]);
    let top = calc(move || 42 - fill.get());
    let eyes = calc(move || match feel.get() {
        0 | 1 => "M12 25h5M23 25h5",
        2 => "M12 24q2.5 2.5 5 0M23 24q2.5 2.5 5 0",
        3 | 4 => "M14.5 23v1.5M25.5 23v1.5",
        _ => "M12 25q2.5-4 5 0M23 25q2.5-4 5 0",
    });
    let mouth = calc(move || match feel.get() {
        0 | 1 => "M18.5 32.5h3",
        2 => "M16.5 32.5q1.75-2 3.5 0t3.5 0",
        3 => "M16.5 31.5q3.5 1.5 7 0",
        4 => "M15.5 30q4.5 5.5 9 0",
        _ => "M15 30h10a5 5 0 0 1-10 0z",
    });
    let over = calc(move || feel.get() == FEELS);
    let lips = calc(move || if over.get() { "var(--hink)" } else { "none" });
    view! {
        <svg aria-hidden="true" data-hue=at!(hue) width=size height=size * 1.2 viewBox="0 0 40 48" style="flex: none; display: block; overflow: visible; fill: none; stroke: var(--hink); stroke-width: 2.8; stroke-linecap: round; stroke-linejoin: round">
            <path d={"M15 6V4a2 2 0 0 1 2-2h6a2 2 0 0 1 2 2v2z"} style="fill: var(--edge); stroke: var(--edge)" />
            <rect x={"5"} y={"6"} width="30" height="40" rx="10" style="fill: #ffffff; stroke: var(--edge); stroke-width: 3" />
            <rect x={"8.5"} y=at!(top) width="23" height=at!(fill) rx="6.5" style="fill: var(--face); stroke: none; transition: height .3s ease, y .3s ease" />
            <path d=at!(eyes) />
            <path d=at!(mouth) style=css!("fill: {}", lips) />
            <Show when=yes!(over)>
                <path d={"M2 4-1-1M38 4l3-5M-1 11h-4M41 11h4"} style="stroke: var(--edge)" />
            </Show>
        </svg>
    }
}

/// Năm mức sức, chọn một hoặc không chọn. Bấm lại mức đang chọn là bỏ.
#[component]
fn FeelPick(#[prop(into)] feel: Signal<u8>, #[prop(into)] label: Signal<&'static str>, on_pick: On<u8>) -> impl IntoView {
    // Như mọi nhóm nút chọn một: mũi tên tới mức nào là chọn mức đó.
    let key = move |e: ev::KeyboardEvent, at: u8| {
        let to = match e.key().as_str() {
            "ArrowRight" | "ArrowDown" => at % FEELS + 1,
            "ArrowLeft" | "ArrowUp" => (at + FEELS - 2) % FEELS + 1,
            "Home" => 1,
            "End" => FEELS,
            _ => return,
        };
        e.prevent_default();
        on_pick.call(to);
        let group = closest(&e, "[role=\"radiogroup\"]");
        if let Some(el) = group.and_then(|g| g.query_selector(&format!("[data-feel=\"{to}\"]")).ok().flatten()) {
            focus_end(&el);
        }
    };
    let one = move |n: u8| {
        let on = calc(move || feel.get() == n);
        // Cả nhóm chỉ là một chỗ dừng của phím Tab.
        let stop = calc(move || if feel.get().max(1) == n { 0 } else { -1 });
        let look = calc(move || if on.get() { "background: var(--tint); border-color: var(--edge); color: var(--tink)" } else { "background: var(--paper); border-color: var(--line); color: var(--ink-2)" });
        view! {
            <button type="button" role="radio" data-feel=n data-hue=feel_hue(n) aria-checked=at!(on) tabindex=at!(stop) on:keydown=move |e| key(e, n) on:click=move |_| on_pick.call(if on.get_untracked() { 0 } else { n })
                style=css!("flex: 1 1 0; min-width: 0; box-sizing: border-box; padding: 11px 2px 8px; border-style: solid; border-width: 2px 2px 5px; border-radius: 14px; {}; display: flex; flex-direction: column; align-items: center; gap: 7px; font: 800 13px/1.15 Nunito, sans-serif; text-align: center; text-wrap: balance; cursor: pointer", look)>
                <FeelArt feel=n size=34.0 />
                <span style="flex: 1; display: flex; align-items: center">{feel_name(n)}</span>
            </button>
        }
    };
    view! {
        <div role="radiogroup" aria-label=at!(label) style="display: flex; gap: 6px">
            {(1..=FEELS).map(one).collect_view()}
        </div>
    }
}

/// Habit nào, ngày nào đang được kể.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LogView {
    pub title: String,
    pub icon: String,
    pub hue: Word,
    pub date: String,
    /// Đang kể ngày hôm nay, không phải ngày ghi bù.
    pub now: bool,
    /// Ngày này đã kể rồi, giờ mở ra sửa.
    pub old: bool,
}

/// Ruột của thẻ kể lại. Khung ngoài (thẻ nổi hay tấm trượt) là của màn.
#[component]
pub fn HabitLogForm(
    #[prop(into)] d: Signal<LogView>,
    #[prop(into)] feel: Signal<u8>,
    /// Markdown.
    #[prop(into)] text: Signal<String>,
    #[prop(into)] on_feel: On<u8>,
    #[prop(into)] on_text: On<String>,
    #[prop(into)] on_save: On<()>,
    /// Bỏ phần vừa viết.
    #[prop(into)] on_skip: On,
    /// Xóa hẳn lời kể của ngày này.
    #[prop(into)] on_drop: On,
    #[prop(optional)] text_ref: NodeRef<html::Textarea>,
    #[prop(into, optional)] phone: Signal<bool>,
) -> impl IntoView {
    let desk = calc(move || !phone.get());
    let feel_label = calc(move || if d.with(|d| d.now) { t!("Sức hôm nay") } else { t!("Sức hôm đó") });
    let ask = calc(move || if d.with(|d| d.now) { t!("Hôm nay bạn làm thế nào?") } else { t!("Hôm đó bạn làm thế nào?") });
    let skip = calc(move || if d.with(|d| d.old) { t!("Hủy") } else { t!("Bỏ qua") });
    // Ô chữ cao theo chữ, tới khi cả thẻ vừa khít màn thì cuộn bên trong, để hai nút ở dưới luôn thấy được.
    let tall = calc(move || {
        let (least, rest) = if phone.get() { (100, 450) } else { (78, 400) };
        format!("min-height: {least}px; max-height: clamp({least}px, calc(100vh - var(--kb, 0px) - {rest}px), 340px)")
    });
    let key = move |e: ev::KeyboardEvent| {
        if e.key() == "Enter" && (e.ctrl_key() || e.meta_key()) && !half_typed(&e) {
            e.prevent_default();
            on_save.call(());
        }
    };
    let save = On::from(move |_| on_save.call(()));
    view! {
        <div>
            <div data-hue=at!(d.hue) on:keydown=key style="display: flex; flex-direction: column; gap: 16px">
                <div style="display: flex; align-items: center; gap: 12px">
                    <span aria-hidden="true" style="flex: none; width: 50px; height: 50px; border-radius: 50%; background: var(--face); box-shadow: inset 0 -5px 0 var(--edge); padding-bottom: 3px; box-sizing: border-box; display: flex; align-items: center; justify-content: center">
                        <Icon icon=sig!(d.icon) size=27.0 fill="#ffffff" stroke="var(--hink)" w=2.0 />
                    </span>
                    <div style="flex: 1; min-width: 0">
                        <h2 style="margin: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-size: 22px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.25">
                            <span>{txt!(d.title)}</span>
                        </h2>
                        <div style="font-size: 14px; line-height: 1.3; font-weight: 800; color: var(--tink)">
                            <span>{txt!(d.date)}</span>
                        </div>
                    </div>
                    <Show when=yes!(d.old)>
                        <IconButton icon="trash-2" label=t!("Xóa lời kể ngày này") kind="plain" size=44.0 glyph=20.0 on_press=on_drop />
                    </Show>
                </div>
                <div style="display: flex; flex-direction: column; gap: 8px">
                    <div style=TITLE>{txt!(feel_label)}</div>
                    <FeelPick feel=feel label=feel_label on_pick=on_feel />
                </div>
                <div style="display: flex; flex-direction: column; gap: 8px">
                    <div style=TITLE>{txt!(ask)}</div>
                    <textarea aria-label=at!(ask) placeholder=t!("Làm được gì, vui chỗ nào, lần sau thử gì…") node_ref=text_ref prop:value=txt!(text) on:input=fire!(on_text)
                        style=css!("display: block; field-sizing: content; width: 100%; {}; box-sizing: border-box; padding: 10px 14px; border: 2px solid var(--line); border-bottom-width: 5px; border-radius: 14px; outline-color: var(--blue); resize: none; overflow: auto; overscroll-behavior: contain; background: var(--paper); color: var(--ink); font: 700 16px/1.45 Nunito, sans-serif", tall) />
                </div>
                <Show when=yes!(desk)>
                    <div style="display: flex; justify-content: flex-end; gap: 6px">
                        <Button label=skip kind="plain" on_press=on_skip />
                        <Button on_press=save label=t!("Lưu nhật ký") {..} title="Ctrl + Enter" />
                    </div>
                </Show>
                <Show when=yes!(phone)>
                    <div style="display: flex; align-items: center; gap: 8px">
                        <Button label=skip kind="plain" on_press=on_skip />
                        <button type="button" on:click=fire!(save) style="flex: 1; height: 52px; box-sizing: border-box; background: #2560f0; border: 2px solid #1a3fa8; border-bottom: 6px solid #1a3fa8; border-radius: 16px; color: #ffffff; font: 800 17px/1 Nunito, sans-serif; cursor: pointer">
                            {t!("Lưu nhật ký")}
                        </button>
                    </div>
                </Show>
            </div>
        </div>
    }
}

/// Một ngày đã kể, để đọc lại trong bảng chi tiết.
#[derive(Clone, Debug, PartialEq)]
pub struct LogRow {
    pub day: Day,
    pub date: String,
    pub feel: u8,
    pub text: String,
}

/// Những ngày đã kể, mới nhất trước. Bấm vào ngày nào là mở ngày đó ra sửa.
#[component]
pub fn HabitLogs(
    #[prop(into)] rows: Signal<Vec<LogRow>>,
    /// Còn ngày cũ hơn chưa hiện.
    #[prop(into)] more: Signal<bool>,
    #[prop(into)] on_open: On<Day>,
    #[prop(into)] on_more: On,
) -> impl IntoView {
    view! {
        <div>
            <div style="display: flex; flex-direction: column; gap: 8px">
                <Each list=rows key=|_, r| r.day let:r>
                    // Nút thật là dòng ngày, để đọc màn hình và phím Tab dùng được; bấm vào chữ cũng mở, vì cú bấm nổi lên đây.
                    <div data-log on:click=move |_| on_open.call(r.with_untracked(|r| r.day)) style="padding: 9px 12px 11px; border: 2px solid var(--line); border-radius: 16px; background: var(--paper); display: flex; flex-direction: column; gap: 5px; cursor: pointer">
                        <button type="button" aria-label=move || r.with(|r| t!("Sửa nhật ký {}", r.date)) style="width: 100%; min-height: 34px; padding: 0; border: 0; border-radius: 8px; background: transparent; display: flex; align-items: center; gap: 10px; color: var(--ink); font: 800 15px/1.2 Nunito, sans-serif; text-align: left; cursor: pointer">
                            <Show when=move || r.with(|r| r.feel > 0)>
                                <FeelArt feel=sig!(r.feel) size=25.0 />
                            </Show>
                            <span style="flex: 1; min-width: 0">
                                <span>{txt!(r.date)}</span>
                            </span>
                            <span style="flex: none; font-size: 14px; color: var(--ink-3)">
                                {move || feel_name(r.with(|r| r.feel))}
                            </span>
                        </button>
                        <Show when=yes!(r.text)>
                            <MarkdownText text=sig!(r.text) {..} style="font-size: 15px; line-height: 1.5; font-weight: 600" />
                        </Show>
                    </div>
                </Each>
                <Show when=yes!(more)>
                    <Button on_press=on_more label=t!("Xem thêm") kind="plain" {..} style="align-self: center" />
                </Show>
            </div>
        </div>
    }
}
