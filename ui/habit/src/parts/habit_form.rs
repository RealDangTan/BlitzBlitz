//! Từ HabitForm.dc.html của bản vẽ. Form tạo habit đi từng bước như app Atoms: mỗi bước điền một chỗ trống của
//! [`HabitSentence`], bước cuối đọc lại cả câu và chỉnh thêm nếu muốn. Chỉ tên là bắt buộc.
use super::{Amounts, CAPTION, FIELD};
use crate::prelude::*;
use serde::Deserialize;

/// Các bước tạo habit, theo thứ tự.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FormStep {
    /// Làm việc gì.
    #[default]
    What,
    /// Cue.
    When,
    /// Để trở thành người thế nào.
    Who,
    /// Đọc lại cả câu.
    Review,
}

impl FormStep {
    const ALL: [FormStep; 4] = [FormStep::What, FormStep::When, FormStep::Who, FormStep::Review];

    pub fn next(self) -> Option<FormStep> {
        Self::ALL.get(self as usize + 1).copied()
    }

    pub fn back(self) -> Option<FormStep> {
        (self as usize).checked_sub(1).map(|i| Self::ALL[i])
    }

    /// Câu hỏi của bước, và một dòng gợi cách trả lời.
    fn ask(self) -> (&'static str, &'static str) {
        match self {
            FormStep::What => (t!("Bạn muốn làm việc gì?"), t!("Nghĩ nhỏ và cụ thể, nhỏ tới mức ngày bận nhất cũng làm được.")),
            FormStep::When => (t!("Bạn làm việc này khi nào?"), t!("Gắn vào một giờ, hoặc một việc ngày nào bạn cũng làm, thì dễ nhớ hơn.")),
            FormStep::Who => (t!("Bạn muốn trở thành người thế nào?"), t!("Đích đến không phải là đọc xong một cuốn sách, mà là thành người đọc sách.")),
            FormStep::Review => (t!("Xong rồi! Câu này nghe ổn chưa?"), t!("Bấm vào chữ gạch chân để sửa. Mấy thứ dưới đây để nguyên cũng được.")),
        }
    }
}

/// Gợi ý cho bước đầu: việc nhỏ, làm xong trong vài phút.
const IDEAS: [(&str, &str); 8] = [
    (vi!("Uống một cốc nước"), "glass-water"),
    (vi!("Đọc 1 trang sách"), "book-open"),
    (vi!("Đi bộ 10 phút"), "footprints"),
    (vi!("Giãn cơ 5 phút"), "person-arms-spread"),
    (vi!("Thiền 2 phút"), "leaf"),
    (vi!("Viết 1 câu nhật ký"), "notebook-pen"),
    (vi!("Học 5 từ mới"), "languages"),
    (vi!("Dọn bàn làm việc"), "broom"),
];

/// Gợi ý cho "Mình là người...".
const PEOPLE: [&str; 6] = [vi!("khỏe mạnh"), vi!("đọc sách mỗi ngày"), vi!("ngủ đủ giấc"), vi!("bình tĩnh"), vi!("luôn học điều mới"), vi!("giữ lời với chính mình")];

/// Một section để chọn.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct Choice {
    pub id: Id,
    pub label: String,
    #[serde(deserialize_with = "kit::view::word")]
    pub hue: Word,
    pub on: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct FormView {
    pub step: FormStep,
    pub title: String,
    /// Phần "khi nào" của câu, như "lúc 7:00".
    pub when: String,
    /// Phần sau chữ "Mình là người".
    pub who: String,
    pub icon: String,
    #[serde(deserialize_with = "kit::view::word")]
    pub hue: Word,
    pub sched: Sched,
    pub sections: Vec<Choice>,
    pub least: String,
    pub full: String,
    pub journal: bool,
}

#[component]
pub fn HabitForm(
    #[prop(into)] d: Signal<FormView>,
    /// "Lịch" đặt Weekly goal. Xem [`HabitSchedule`].
    #[prop(optional)]
    goal: bool,
    /// Phần chọn Cue của bước thứ hai.
    #[prop(optional, into)]
    cue: Option<ViewFn>,
    #[prop(into, optional)] on_title: On<String>,
    #[prop(into, optional)] on_who: On<String>,
    #[prop(into, optional)] on_group: On<Id>,
    #[prop(into, optional)] on_sched: On<Sched>,
    #[prop(into, optional)] on_icon: On<String>,
    #[prop(into, optional)] on_hue: On<&'static str>,
    #[prop(into, optional)] on_least: On<String>,
    #[prop(into, optional)] on_full: On<String>,
    #[prop(into, optional)] on_journal: On,
    /// Nhảy tới một bước.
    #[prop(into, optional)]
    on_step: On<FormStep>,
    /// Xong bước này. Ở bước cuối là thêm habit.
    #[prop(into, optional)]
    on_next: On<()>,
    #[prop(into, optional)] on_cancel: On,
    #[prop(optional)] box_ref: NodeRef<html::Form>,
    #[prop(optional)] name_ref: NodeRef<html::Input>,
    #[prop(into, optional)] phone: Signal<bool>,
) -> impl IntoView {
    let desk = calc(move || !phone.get());
    let role = calc(move || if phone.get() { "group" } else { "dialog" });
    let card = calc(move || {
        if phone.get() { "padding: 4px 0 0" } else { "border: 2px solid var(--line-2); border-bottom: 6px solid var(--line-2); border-radius: 20px; padding: 12px 16px 14px" }
    });
    let near = move |e| {
        if phone.get_untracked() {
            keep_near(e);
        }
    };
    let step = Memo::new(move |_| d.with(|d| d.step));
    let is = move |me: FormStep| calc(move || step.get() == me);
    let (what, when, who, review) = (is(FormStep::What), is(FormStep::When), is(FormStep::Who), is(FormStep::Review));
    let (ask, tip) = (calc(move || step.get().ask().0), calc(move || step.get().ask().1));
    let next: On = On::from(move |_| on_next.call(()));
    let next_label = calc(move || {
        let bare = d.with(|d| match d.step {
            FormStep::When => d.when.is_empty(),
            FormStep::Who => d.who.trim().is_empty(),
            _ => false,
        });
        match step.get() {
            FormStep::Review => t!("Thêm habit"),
            _ if bare => t!("Bỏ qua"),
            _ => t!("Tiếp"),
        }
        .to_owned()
    });
    let can_back = Memo::new(move |_| step.get().back().is_some());
    let go_back = move || {
        if let Some(to) = step.get_untracked().back() {
            on_step.call(to);
        }
    };
    let back: On = On::from(move |_| go_back());
    // Nút Back của điện thoại lùi từng bước, hết bước mới đóng form.
    let phone_back = move || can_back.get().then(|| back_closes(move |()| go_back()));
    let advance = move || {
        if step.get_untracked() != FormStep::Review {
            on_next.call(());
        }
    };
    let submit = move |e: ev::SubmitEvent| {
        e.prevent_default();
        advance();
    };
    // Enter ở ô chữ hay ở bánh xe giờ là đi tiếp. Con trỏ đang ở một nút thì Enter vẫn là bấm nút đó.
    let key = move |e: ev::KeyboardEvent| {
        // Giữ phím Enter lâu thì vẫn chỉ đi một bước, không chạy thẳng tới lúc thêm habit.
        if e.key() == "Enter" && e.repeat() {
            e.prevent_default();
        } else if e.key() == "Enter" && !e.default_prevented() && !half_typed(&e) && closest(&e, "button").is_none() && step.get_untracked() != FormStep::Review {
            e.prevent_default();
            advance();
        }
    };
    // Sang bước khác thì con trỏ tới ô chữ của bước đó, hoặc tới nút đi tiếp khi không phải gõ, nên cứ Enter là đi hết form.
    // Trên điện thoại chỉ ô tên mới tự mở bàn phím: các bước khác có gợi ý mà bàn phím sẽ che mất.
    Effect::new(move |old: Option<FormStep>| {
        let now = step.get();
        if old.is_some_and(|old| old != now) {
            let types = now == FormStep::What || now == FormStep::Who && !phone.get_untracked();
            let find = if types { "input[data-blank]" } else { "[data-next] button, button[data-next]" };
            request_animation_frame(move || {
                let form = box_ref.try_get_untracked().flatten();
                if let Some(el) = form.and_then(|f| f.query_selector(find).ok().flatten()) {
                    focus_end(&el);
                }
            });
        }
        now
    });
    // Các bước cao thấp khác nhau: chừa sẵn chỗ để nút ở chân form ít nhảy. Phần giữa không được co lại (`flex: none`):
    // cửa sổ thấp thì cả form cuộn, còn co lại là các hàng của bước cuối bị cắt mất.
    let room = calc(move || if phone.get() { "" } else { "min-height: 262px" });
    let cue = StoredValue::new(cue);
    view! {
        <div>
            <form role=at!(role) aria-label=t!("Habit mới") on:focusin=near on:keydown=key node_ref=box_ref on:submit=submit style=css!("width: 100%; box-sizing: border-box; background: var(--paper); {}; margin: 0; display: flex; flex-direction: column; gap: 14px", card)>
                {phone_back}
                <Show when=yes!(desk)>
                    <div style="display: flex; align-items: center; justify-content: space-between; margin: 0 -8px -12px 0">
                        <span style=CAPTION>{t!("Habit mới")}</span>
                        <IconButton icon="x" label=t!("Đóng") kind="plain" size=36.0 glyph=19.0 w=3.0 on_press=on_cancel />
                    </div>
                </Show>
                <HabitSentence what=sig!(d.title) when=sig!(d.when) who=sig!(d.who) hue=sig!(d.hue) at=calc(move || Some(step.get())) on_pick=on_step />
                <div style=css!("flex: none; display: flex; flex-direction: column; gap: 12px; {}", room)>
                    <div aria-live="polite">
                        <h3 style="margin: 0; font-size: 18px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.2">{txt!(ask)}</h3>
                        <p style="margin: 3px 0 0; font-size: 14px; line-height: 19px; color: var(--ink-3)">{txt!(tip)}</p>
                    </div>
                    <Show when=yes!(what)>
                        <What d=d name_ref=name_ref on_title=on_title on_icon=on_icon />
                    </Show>
                    <Show when=yes!(when)>
                        <div style=FADE>{cue.get_value().map(|c| c.run())}</div>
                    </Show>
                    <Show when=yes!(who)>
                        <Who d=d on_who=on_who />
                    </Show>
                    <Show when=yes!(review)>
                        <Review d=d goal=goal phone=phone on_group=on_group on_sched=on_sched on_icon=on_icon on_hue=on_hue on_least=on_least on_full=on_full on_journal=on_journal />
                    </Show>
                </div>
                <Show when=yes!(phone)>
                    <div style="position: sticky; z-index: 2; bottom: 0; margin: -4px -4px 0; padding: 10px 4px calc(26px - min(var(--kb, 0px), 14px)); border-top: 2px solid var(--line); background: var(--paper); display: flex; gap: 8px">
                        <Show when=yes!(can_back)>
                            <IconButton icon="chevron-left" label=t!("Quay lại") size=52.0 glyph=22.0 w=3.2 on_press=back />
                        </Show>
                        <button type="button" data-next on:click=fire!(next) style="flex: 1; min-width: 0; height: 52px; box-sizing: border-box; background: #2560f0; border: 2px solid #1a3fa8; border-bottom: 6px solid #1a3fa8; border-radius: 16px; color: #ffffff; font: 800 17px/1 Nunito, sans-serif; cursor: pointer">
                            {txt!(next_label)}
                        </button>
                    </div>
                </Show>
                <Show when=yes!(desk)>
                    <div class="habit-form-foot" style="display: flex; align-items: center; gap: 6px">
                        <Show when=yes!(can_back)>
                            <Button label=t!("Quay lại") kind="plain" on_press=back />
                        </Show>
                        <div data-next style="margin-left: auto">
                            <Button label=next_label on_press=next />
                        </div>
                    </div>
                </Show>
            </form>
        </div>
    }
}

const FADE: &str = "animation: bz-fade .2s ease";
/// Các chip gợi ý dưới ô chữ.
const CHOICES: &str = "display: flex; flex-wrap: wrap; gap: 6px";

/// Bước một: tên và vài gợi ý. Chọn gợi ý thì icon theo luôn.
#[component]
fn What(d: Signal<FormView>, name_ref: NodeRef<html::Input>, on_title: On<String>, on_icon: On<String>) -> impl IntoView {
    let idea = move |(name, icon): (&'static str, &'static str)| {
        let press = On::from(move |_| {
            on_title.call(t!(name).into());
            on_icon.call(icon.into());
        });
        view! { <Chip label=t!(name) icon=icon hue=sig!(d.hue) on=calc(move || d.with(|d| d.title == t!(name))) on_press=press /> }
    };
    view! {
        <div style=format!("{FADE}; display: flex; flex-direction: column; gap: 12px")>
            <div data-hue=at!(d.hue) style="display: flex; align-items: center; gap: 12px">
                <span aria-hidden="true" style="flex: none; width: 50px; height: 50px; border-radius: 50%; background: var(--face); box-shadow: inset 0 -5px 0 var(--edge); padding-bottom: 3px; box-sizing: border-box; display: flex; align-items: center; justify-content: center">
                    <Icon icon=sig!(d.icon) size=27.0 fill="#ffffff" stroke="var(--hink)" w=2.0 />
                </span>
                <input data-blank aria-label=t!("Tên habit") placeholder=t!("Tự viết") autocomplete="off" node_ref=name_ref prop:value=txt!(d.title) on:input=fire!(on_title) style="width: 100%; min-width: 0; height: 50px; box-sizing: border-box; padding: 0 14px; border: 2px solid var(--line); border-bottom-width: 5px; border-radius: 14px; outline-color: var(--blue); background: var(--paper); color: var(--ink); font: 800 18px Nunito, sans-serif" />
            </div>
            <div style=CAPTION>{t!("Hoặc chọn một gợi ý")}</div>
            <div role="group" aria-label=t!("Gợi ý") style=CHOICES>
                {IDEAS.map(idea)}
            </div>
        </div>
    }
}

/// Bước ba: "Mình là người...".
#[component]
fn Who(d: Signal<FormView>, on_who: On<String>) -> impl IntoView {
    let idea = move |who: &'static str| {
        view! { <Chip label=t!(who) icon="" hue=sig!(d.hue) on=calc(move || d.with(|d| d.who == t!(who))) on_press=On::from(move |_| on_who.call(t!(who).into())) /> }
    };
    view! {
        <div style=format!("{FADE}; display: flex; flex-direction: column; gap: 12px")>
            <input data-blank aria-label=t!("Mình là người...") placeholder=t!("Mình là người...") autocomplete="off" prop:value=txt!(d.who) on:input=fire!(on_who) style=FIELD />
            <div style=CAPTION>{t!("Hoặc chọn một gợi ý")}</div>
            <div role="group" aria-label=t!("Gợi ý") style=CHOICES>
                {PEOPLE.map(idea)}
            </div>
        </div>
    }
}

/// Phần đang mở ở bước cuối.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Part {
    Goal,
    Section,
    Look,
    Light,
}

/// Bước cuối: mỗi thứ còn lại nằm gọn trong một hàng, bấm vào mới mở ra.
#[component]
fn Review(
    d: Signal<FormView>,
    goal: bool,
    phone: Signal<bool>,
    on_group: On<Id>,
    on_sched: On<Sched>,
    on_icon: On<String>,
    on_hue: On<&'static str>,
    on_least: On<String>,
    on_full: On<String>,
    on_journal: On,
) -> impl IntoView {
    let open = RwSignal::new(None::<Part>);
    let goal_name = if goal { t!("Mục tiêu") } else { t!("Lịch" @ "habit") };
    let how_much = calc(move || d.with(|d| d.sched.say()));
    let section = calc(move || d.with(|d| d.sections.iter().find(|s| s.on).map(|s| s.label.clone()).unwrap_or_default()));
    let color = calc(move || d.with(|d| hue_name(d.hue).to_owned()));
    let light = calc(move || d.with(|d| if d.least.trim().is_empty() { t!("Chưa có").to_owned() } else { d.least.trim().to_owned() }));
    view! {
        <div style=format!("{FADE}; border: 2px solid var(--line); border-radius: 16px; overflow: hidden; background: var(--dock); display: flex; flex-direction: column; gap: 2px")>
            <Fold open=open me=Part::Goal icon="repeat" title=goal_name now=how_much>
                <HabitSchedule phone=phone value=sig!(d.sched) hue=sig!(d.hue) goal=goal on_change=on_sched />
            </Fold>
            <Fold open=open me=Part::Section icon="group" title="Section" now=section>
                <Sections list=sig!(d.sections) on_pick=on_group />
            </Fold>
            <Fold open=open me=Part::Look icon="palette" title=t!("Icon và màu") now=color>
                <div style="display: flex; flex-direction: column; gap: 12px">
                    <ColorPick phone=phone hue=sig!(d.hue) on_pick=on_hue />
                    <IconPick phone=phone icon=sig!(d.icon) hue=sig!(d.hue) on_pick=on_icon />
                </div>
            </Fold>
            <Fold open=open me=Part::Light icon="feather" title=t!("Bản nhẹ cho ngày bận") now=light>
                <Amounts least=sig!(d.least) full=sig!(d.full) on_least=on_least on_full=on_full />
            </Fold>
            <div style="min-height: 48px; box-sizing: border-box; padding: 0 10px 0 14px; background: var(--paper); display: flex; align-items: center; gap: 12px; font: 800 15px/1.25 Nunito, sans-serif">
                <Icon icon="notebook-pen" size=20.0 fill="none" stroke="var(--ink-2)" w=2.4 />
                <span style="flex: 1; min-width: 0">{t!("Viết nhật ký khi làm xong")}</span>
                <Switch on=sig!(d.journal) what=t!("Viết nhật ký khi làm xong") phone=phone on_press=on_journal />
            </div>
        </div>
    }
}

/// Một hàng nói đang đặt gì. Bấm vào thì phần chỉnh mở ra ngay dưới, và hàng khác khép lại.
#[component]
fn Fold(open: RwSignal<Option<Part>>, me: Part, icon: &'static str, title: &'static str, now: Signal<String>, children: ChildrenFn) -> impl IntoView {
    let on = calc(move || open.get() == Some(me));
    let chevron = calc(move || if on.get() { "chevron-down" } else { "chevron-right" }.to_owned());
    let turn = move |_| open.update(|o| *o = if *o == Some(me) { None } else { Some(me) });
    // Hàng nằm sát hàng nút thì phần mở ra bị khuất, nhìn như bấm không ăn.
    let block = NodeRef::<html::Div>::new();
    Effect::new(move |_| {
        if on.get() {
            show_opened(block);
        }
    });
    view! {
        <div node_ref=block style="background: var(--paper)">
            <button type="button" aria-expanded=at!(on) on:click=turn style="width: 100%; min-height: 48px; box-sizing: border-box; padding: 0 10px 0 14px; border: 0; background: transparent; display: flex; align-items: center; gap: 12px; text-align: left; color: var(--ink); font: 800 15px/1.25 Nunito, sans-serif; outline-offset: -4px; cursor: pointer">
                <Icon icon=icon size=20.0 fill="none" stroke="var(--ink-2)" w=2.4 />
                <span style="flex: none">{title}</span>
                <span style="flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; text-align: right; color: var(--ink-3)">{txt!(now)}</span>
                <Icon icon=chevron size=16.0 fill="none" stroke="var(--ink-4)" w=3.2 />
            </button>
            <Show when=yes!(on)>
                <div style="padding: 2px 14px 14px">{children()}</div>
            </Show>
        </div>
    }
}

/// Hàng chip chọn section, trong form và trong bảng chi tiết.
#[component]
pub(crate) fn Sections(#[prop(into)] list: Signal<Vec<Choice>>, on_pick: On<Id>) -> impl IntoView {
    view! {
        <div role="group" aria-label="Section" style="display: flex; flex-wrap: wrap; gap: 6px">
            <Each list=list key=|i, _| i let:s>
                <Chip label=sig!(s.label) icon="" hue=sig!(s.hue) on=sig!(s.on) on_press=On::from(move |_| on_pick.call(s.with_untracked(|s| s.id.clone()))) />
            </Each>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_steps_go_forth_and_back() {
        let all: Vec<_> = std::iter::successors(Some(FormStep::What), |s| s.next()).collect();
        assert_eq!(all, FormStep::ALL);
        assert_eq!(std::iter::successors(Some(FormStep::Review), |s| s.back()).count(), 4);
    }
}
