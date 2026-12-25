//! Từ ResultDetail.dc.html của bản vẽ. Cả câu chuyện của một kết quả. Ba dòng phía sau để trống cũng được.
use crate::prelude::*;
use blitz_core::Outcome;
use blitz_core::rules::RESULTS_ON_MAIN;

/// Ba dòng phía sau: tên, lời gợi ý, chữ đang có và cách ghi chữ mới.
type Line = (&'static str, &'static str, fn(&Outcome) -> &String, fn(&mut Outcome, String));
const STORY: [Line; 3] = [
    (vi!("Đã làm gì"), vi!("Mấy bước chính"), |o| &o.did, |o, t| o.did = t),
    (vi!("Chỗ khó"), vi!("Vướng ở đâu, gỡ thế nào"), |o| &o.hard, |o, t| o.hard = t),
    (vi!("Làm cùng ai"), vi!("Để trống nếu làm một mình"), |o| &o.with, |o, t| o.with = t),
];

/// Nơi một kết quả sinh ra.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ResultFrom {
    pub look: Look,
    /// Tên và màu của Project.
    pub project: Option<(String, &'static str)>,
    pub task: String,
    pub date: String,
}

#[component]
pub fn ResultDetail(
    #[prop(into)] res: Signal<Outcome>,
    #[prop(into, optional)] from: Signal<ResultFrom>,
    /// Đang hiện trên Main.
    #[prop(into, optional)]
    pin: Signal<bool>,
    #[prop(optional)] phone: bool,
    /// Cả kết quả, với chữ vừa gõ.
    #[prop(into, optional)]
    on_text: On<Outcome>,
    #[prop(into, optional)] on_project: On,
    #[prop(into, optional)] on_task: On,
    #[prop(into, optional)] on_pin: On,
    #[prop(into, optional)] on_cv: On,
    #[prop(into, optional)] on_drop: On,
) -> impl IntoView {
    let (size, way, pull) = if phone { (24, "column", -10) } else { (28, "row", 0) };
    let cv = calc(move || res.with(|r| r.cv));
    let has_project = calc(move || from.with(|f| f.project.is_some()));
    let project = calc(move || from.with(|f| f.project.as_ref().map(|p| p.0.clone()).unwrap_or_default()));
    let hue = calc(move || from.with(|f| f.project.as_ref().map_or("sky", |p| p.1)));
    let put = move |f: &dyn Fn(&mut Outcome)| {
        let mut o = res.get_untracked();
        f(&mut o);
        on_text.call(o);
    };
    // Mỗi kết quả là một câu, nên Enter là xong chứ không xuống dòng.
    let on_key = move |e: ev::KeyboardEvent| {
        if e.key() == "Enter" && !crate::dom::typing(&e) {
            e.prevent_default();
            let _ = event_target::<web_sys::HtmlElement>(&e).blur();
        }
    };
    let story = STORY.into_iter().enumerate().map(|(i, (label, hint, get, set))| {
        let line = if i == 0 { "0" } else { "2px solid var(--line)" };
        view! {
            <label data-caption style=format!("padding: 7px 0; border-top: {line}; display: flex; flex-direction: {way}; gap: 0 14px")>
                <span style="flex: none; width: 118px; padding-top: 6px; font-weight: 800; color: var(--ink-2)">{t!(label)}</span>
                <textarea rows="1" prop:value=move || res.with(|r| get(r).clone()) placeholder=t!(hint) on:input=move |e| {
                    let v = event_target_value(&e);
                    put(&|o| set(o, v.clone()));
                } style=format!("flex: 1; min-width: 0; field-sizing: content; box-sizing: border-box; min-height: 36px; padding: 6px 10px; margin: 0 {pull}px; border: 0; border-radius: 11px; outline-color: var(--blue); resize: none; background: transparent; color: var(--ink); font: 700 16px/1.45 Nunito, sans-serif") />
            </label>
        }
    });
    let story = story.collect_view();
    view! {
        <div>
            <div data-result style="width: 100%; color: var(--ink); font: 700 16px/1.45 Nunito, sans-serif">
                <div style="height: 190px; border-radius: 18px; overflow: hidden">
                    <FileThumb f=sig!(from.look) mark=72.0 {..} style="display: block; height: 100%" />
                </div>
                <textarea aria-label=t!("Bạn đã làm được gì") rows="1" prop:value=txt!(res.text) placeholder=t!("Bạn đã làm được gì? Một câu thôi.") on:keydown=on_key on:input=move |e| {
                    let v = event_target_value(&e).replace('\n', " ");
                    put(&|o| o.text = v.clone());
                } style=format!("display: block; field-sizing: content; width: calc(100% + 24px); min-height: 48px; box-sizing: border-box; margin: 12px -12px 0; padding: 7px 12px; border: 0; border-radius: 14px; outline-color: var(--blue); resize: none; background: transparent; color: var(--ink); font: 800 {size}px/1.22 'Baloo 2', Nunito, sans-serif") />
                <div style="margin-top: 6px; display: flex; flex-wrap: wrap; gap: 8px">
                    <Show when=yes!(has_project)>
                        <Chip label=project icon="folder" hue=hue on=true on_press=on_project />
                    </Show>
                    <Show when=yes!(from.task)>
                        <Chip label=sig!(from.task) icon="square-check" on_press=on_task />
                    </Show>
                    <span style="height: 38px; display: flex; align-items: center; color: var(--ink-2)">
                        {txt!(from.date)}
                    </span>
                </div>
                <h3 style="margin: 22px 0 4px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; font-size: 20px; line-height: 1.25">
                    {t!("Chuyện phía sau")}
                </h3>
                <div style="display: flex; flex-direction: column">
                    {story}
                </div>
                <div style="margin-top: 16px; padding: 12px 16px; border-radius: 18px; background: var(--soft); display: flex; flex-direction: column; gap: 10px">
                    <div style="display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 0 14px">
                        <Switch on=pin label=t!("Hiện trên Main") what="" phone=phone on_press=on_pin />
                        <span style="font-size: 15px; color: var(--ink-2)">
                            {t!("Main có chỗ cho {RESULTS_ON_MAIN} kết quả", RESULTS_ON_MAIN)}
                        </span>
                    </div>
                    <div style="display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 0 14px">
                        <CvSwitch on=cv what="" on_press=on_cv />
                        <span style="font-size: 15px; color: var(--ink-2)">
                            {t!("Để dành câu này cho lúc viết CV")}
                        </span>
                    </div>
                </div>
                <div style="margin-top: 8px">
                    <Button label=t!("Xóa kết quả này") icon="trash-2" kind="plain" on_press=on_drop />
                </div>
            </div>
        </div>
    }
}
