//! D25. Còn muốn làm không: mỗi ngày hỏi về một việc nằm đó đã lâu.
//!
//! Cùng một câu hỏi với app chính, cùng tính vào "một câu mỗi ngày": trả lời ở đâu thì nơi kia cũng thôi hỏi.
use super::{Brief, Pinned, State, WidgetKind};
use crate::prelude::*;
use blitz_core::act::Thaw;
use blitz_core::model::AskKind;
use blitz_core::{ask, recap};

const KIND: WidgetKind = WidgetKind::Old;

#[derive(Clone, Default, PartialEq)]
struct Old {
    id: Id,
    title: String,
    from: String,
}

#[component]
pub fn OldPin() -> impl IntoView {
    let s = State::here();
    let task = s.app.memo(|d, clock| {
        if !ask::may_ask(d, clock, AskKind::Cold) {
            return None;
        }
        let t = ask::cold(d, clock).into_iter().next()?;
        Some(Old { from: recap::noted(clock, t.created), id: t.id, title: t.title })
    });
    let shown = calc(move || task.with(Option::is_some));
    let old = calc(move || task.get().unwrap_or_default());
    let brief = Signal::stored(Brief { text: t!("Hỏi về một việc cũ").into(), ..Brief::of(KIND) });
    let answer = move |how: Thaw| {
        On::from(move |_: ev::MouseEvent| {
            let Some(Old { id, title, .. }) = task.get_untracked() else { return };
            let said = match how {
                Thaw::Today => t!("Đã đưa “{title}” vào hôm nay", title),
                Thaw::Someday => t!("Đã để “{title}” sang Để sau", title),
                Thaw::Drop => t!("Thôi không làm “{title}”", title),
                _ => String::new(),
            };
            s.app.send_undoable(Action::Thaw { task: id, how }, move |_| said);
        })
    };
    let (today, someday, no, skip) = (answer(Thaw::Today), answer(Thaw::Someday), answer(Thaw::Drop), answer(Thaw::Skip));
    let head = s.head(KIND);
    view! {
        <Pinned kind=KIND brief=brief shown=shown>
            <WidgetBox title=KIND.label() icon="sprout" hue="mint" float=head.float pinned=head.pinned on_fold=head.fold on_pin=head.off on_grab=head.grab>
                <div data-hue="mint" style="padding: 14px 16px 15px; border-radius: 17px; background: var(--tint)">
                    <div style="font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; font-size: 22px; line-height: 1.15; color: var(--ink); overflow-wrap: anywhere; text-wrap: balance">
                        <span>{txt!(old.title)}</span>
                    </div>
                    <div style="margin-top: 4px; font: 800 14px/20px Nunito, sans-serif; color: var(--tink)">
                        <span>{txt!(old.from)}</span>
                    </div>
                </div>
                <div style="margin-top: 11px; display: flex; flex-wrap: wrap; gap: 7px">
                    <Button label=t!("Làm hôm nay") on_press=today />
                    <Button label=t!("Để sau") kind="soft" on_press=someday />
                    <Button label=t!("Thôi" @ "làm") kind="plain" on_press=no />
                </div>
                <div style="margin: 2px 0 -6px -10px">
                    <Button label=t!("Chưa biết, hỏi lại sau") kind="plain" on_press=skip />
                </div>
            </WidgetBox>
        </Pinned>
    }
}
