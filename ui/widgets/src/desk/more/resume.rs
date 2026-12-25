//! D2. Dừng ở đâu rồi: lúc ngừng tay thì xin một câu để lần sau biết bắt đầu từ đâu, lúc quay lại thì đưa lại đúng câu đó.

use super::super::pomo::Aim;
use super::super::state::State;
use super::{Brief, FrameTools, Pinned, is_enter};
use crate::prelude::*;
use blitz_core::focus::{self, Mark};
use blitz_core::wire::WidgetKind;

const KIND: WidgetKind = WidgetKind::Resume;

#[component]
pub fn ResumePin() -> impl IntoView {
    let s = State::here();
    let text = RwSignal::new(String::new());
    // Câu hỏi hay lời dặn mà người dùng vừa gạt đi, xem [`Mark::key`]. Sang lượt khác thì lại hiện.
    let hush = RwSignal::new(None::<Id>);
    let round = s.app.memo(|d, _| d.pomo_now().map(|p| p.id.clone()));
    Effect::new(move |was: Option<Option<Id>>| {
        let now = round.get();
        if was.is_some_and(|was| was != now) {
            hush.set(None);
        }
        now
    });
    let mark = Memo::new(move |old: Option<&Option<Mark>>| {
        let now = s.app.with(focus::mark).filter(|mark| hush.with(|h| h.as_deref() != Some(mark.key())));
        // Đang gõ dở thì giữ nguyên câu hỏi, dù giờ nghỉ vừa hết hay lượt mới vừa chạy.
        let typing = text.with(|t| !t.trim().is_empty());
        let kept = old.cloned().flatten().filter(|mark| typing && matches!(mark, Mark::Ask { .. }));
        kept.or(now)
    });
    // Tên việc, và lời dặn của nó.
    let face = s.app.memo(move |d, _| {
        let task = mark.get().and_then(|mark| d.tasks.get(mark.task()));
        task.map(|t| (t.title.clone(), t.next_from.clone())).unwrap_or_default()
    });
    let title = calc(move || face.with(|(title, _)| title.clone()));
    let note = calc(move || face.with(|(_, note)| note.clone()));
    let shown = calc(move || mark.with(Option::is_some));
    let asks = calc(move || mark.with(|s| matches!(s, Some(Mark::Ask { .. }))));
    let back = calc(move || mark.with(|s| matches!(s, Some(Mark::Back { .. }))));
    let brief = calc(move || match back.get() {
        true => Brief { icon: "corner-down-right", hue: "yellow", text: note.get(), bright: true, ..Brief::of(KIND) },
        false => Brief { text: KIND.label().into(), ..Brief::of(KIND) },
    });

    let input = NodeRef::<html::Input>::new();
    let save = move || {
        let Some(Mark::Ask { task, .. }) = mark.get_untracked() else { return };
        let words = text.get_untracked().trim().to_owned();
        if words.is_empty() {
            if let Some(el) = input.get_untracked() {
                super::super::focus(&el);
            }
            return;
        }
        let app = s.app;
        spawn_local(async move {
            match app.act(Action::Edit { ids: vec![task], edits: vec![Edit::NextFrom(words)] }).await {
                // Lưu được rồi mới xóa chữ trong ô.
                Ok(_) => {
                    text.try_set(String::new());
                }
                Err(e) => app.say(e.0),
            }
        });
    };
    let skip = move || {
        hush.set(mark.with_untracked(|s| s.as_ref().map(|s| s.key().to_owned())));
        text.set(String::new());
    };
    let keys = move |e: ev::KeyboardEvent| {
        if is_enter(&e) {
            e.prevent_default();
            save();
        } else if e.key() == "Escape" {
            e.stop_propagation();
            skip();
        }
    };
    let on_text = On::<String>::from(move |t: String| text.set(t));
    let go_on = move |_: ev::MouseEvent| {
        let Some(Mark::Back { task }) = mark.get_untracked() else { return };
        let words = note.get_untracked();
        let clear = Action::Edit { ids: vec![task.clone()], edits: vec![Edit::NextFrom(String::new())] };
        let start = match s.app.peek(|d| focus::round(d).map(|p| p.ends.is_some())) {
            Some(true) => None,
            Some(false) => Some(Action::PomoResume),
            None => Some(Action::PomoStart { task: Some(task.clone()), minutes: s.minutes.get_untracked() }),
        };
        s.aim.set(Aim::Task(task));
        // Bắt tay vào rồi thì lời dặn đã xong phần của nó. Thông báo còn giữ câu đó thêm một lúc, và lấy lại được.
        let all = std::iter::once(clear).chain(start).collect();
        s.app.send_undoable(Action::Many(all), move |_| t!("Bắt đầu từ: {words}", words));
    };

    let head = s.head(KIND);
    let grab = head.grab;
    view! {
        <Pinned kind=KIND brief=brief shown=shown>
            <Show when=yes!(asks)>
                <WidgetBox title=KIND.label() icon="pause" hue="sky" float=head.float pinned=head.pinned on_fold=head.fold on_pin=head.off on_grab=head.grab>
                    <div style="white-space: nowrap; overflow: hidden; text-overflow: ellipsis; font: 800 14px/20px Nunito, sans-serif; color: var(--ink-3)">
                        <span>{txt!(title)}</span>
                    </div>
                    <label data-caption style="display: block; margin-top: 8px">
                        <span style="font: 800 14px/20px Nunito, sans-serif; color: var(--ink-2)">{t!("Lần sau bắt đầu từ…")}</span>
                        <input node_ref=input prop:value=txt!(text) on:input=fire!(on_text) on:keydown=keys style="display: block; margin-top: 4px; width: 100%; height: 50px; box-sizing: border-box; padding: 0 13px; border: 2px solid var(--line-2); border-radius: 13px; background: var(--page); font: 400 22px/26px 'Patrick Hand', 'Segoe Print', cursive; color: var(--ink); outline-offset: 2px" />
                    </label>
                    <div style="margin-top: 12px; display: flex; flex-wrap: wrap; gap: 6px">
                        <Button label=t!("Cất lại") kind="primary" on_press=move |_: ev::MouseEvent| save() />
                        <Button label=t!("Thôi" @ "nút") kind="plain" on_press=move |_: ev::MouseEvent| skip() />
                    </div>
                </WidgetBox>
            </Show>
            <Show when=yes!(back)>
                <section data-widget=KIND.label() data-hue="yellow" on:pointerdown=fire!(grab) style="width: 100%; box-sizing: border-box; padding: 9px 8px 14px 16px; background: var(--halo); border: 2px solid var(--light); border-bottom: 6px solid var(--light); border-radius: 22px; cursor: grab; touch-action: none">
                    <div style="display: flex; align-items: center; gap: 9px">
                        <Icon icon="corner-down-right" size=22.0 fill="none" stroke="var(--tink)" w=2.6 />
                        <span style="flex: 1; min-width: 0; font: 800 15px/20px Nunito, sans-serif; color: var(--tink)">{t!("Bắt đầu từ đây nhé")}</span>
                        <FrameTools kind=KIND />
                    </div>
                    <p style="margin: 5px 8px 0 0; min-height: 58px; font: 400 27px/29px 'Patrick Hand', 'Segoe Print', cursive; color: var(--ink); text-wrap: balance; overflow-wrap: anywhere">
                        <span>{txt!(note)}</span>
                    </p>
                    <div style="margin: 6px 8px 0 0; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; font: 800 14px/20px Nunito, sans-serif; color: var(--tink)">
                        <span>{txt!(title)}</span>
                    </div>
                    <div style="margin-top: 12px; display: flex; flex-wrap: wrap; gap: 6px">
                        <Button label=t!("Làm tiếp") kind="primary" icon="play" on_press=go_on />
                        <Button label=t!("Để sau" @ "nút") kind="plain" on_press=move |_: ev::MouseEvent| skip() />
                    </div>
                </section>
            </Show>
        </Pinned>
    }
}
