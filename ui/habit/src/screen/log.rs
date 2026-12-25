//! Kể lại một ngày làm habit: sức hôm đó và vài dòng chữ. Chỉ có ở habit mà người dùng bật "Nhật ký".
//!
//! Mọi đường đóng (Esc, bấm ra ngoài, nút Back, sang màn khác) đều giữ lại phần đã viết. Chỉ "Bỏ qua" mới bỏ.

use crate::prelude::*;
use blitz_core::time::weekday;
use blitz_core::{Amount, fmt, habits};
use wasm_bindgen::JsCast;

/// Đủ để thấy bong bóng nảy và giấy bắn xong.
const WAIT_MS: u64 = 700;

impl State {
    /// Vừa ghi xong một lần: habit có bật nhật ký và ngày đó chưa kể thì mời kể.
    pub(crate) fn invite_log(self, id: &str, day: Day) {
        let today = self.app.now().today();
        if self.app.peek(|d| habits::invites_log(d, id, day, today)) {
            self.ask_log(id.to_owned(), day);
        }
    }

    fn ask_log(self, id: Id, day: Day) {
        self.later(format!("log {id} {day}"), WAIT_MS, move || {
            // Trong lúc đợi, người dùng có thể đã sang màn khác, hoàn tác lần ghi, hoặc tự mở ra kể rồi.
            let here = self.main.get_untracked().is_some_and(|m| m.is_connected());
            let still = self.app.peek(|d| habits::times_on(d, &id, day) > 0 && habits::log_on(d, &id, day).is_none());
            if !here || !still {
                return;
            }
            // Tay đang bận việc khác thì đợi thêm, để thẻ không chen ngang.
            let busy = self.log.with_untracked(Option::is_some)
                || self.form.with_untracked(Option::is_some)
                || self.menu.with_untracked(Option::is_some)
                || self.drag.with_untracked(Option::is_some)
                || typing();
            if busy { self.ask_log(id, day) } else { self.open_log(id, day) }
        });
    }

    /// Mở lời kể của một ngày để viết hoặc sửa.
    pub(crate) fn open_log(self, id: Id, day: Day) {
        self.log.set(Some((id, day)));
    }

    /// Đóng lại và giữ những gì đã viết.
    pub(crate) fn end_log(self) {
        self.log.set(None);
    }
}

fn active() -> Option<web_sys::HtmlElement> {
    document().active_element()?.dyn_into().ok()
}

fn typing() -> bool {
    active().is_some_and(|el| matches!(el.tag_name().as_str(), "INPUT" | "TEXTAREA"))
}

/// "Hôm nay, 24/12" hoặc "Thứ Ba, 22/12".
pub fn told_on(day: Day, today: Day) -> String {
    let (near, date) = (fmt::day(day, today), fmt::date(day, today));
    if near == date { format!("{}, {date}", fmt::weekday_long(weekday(day))) } else { format!("{near}, {date}") }
}

#[component]
pub fn LogCard() -> impl IntoView {
    let s = State::here();
    let who = Memo::new(move |_| s.log.get());
    move || who.get().map(|(id, day)| view! { <Telling id=id day=day /> })
}

#[component]
fn Telling(id: Id, day: Day) -> impl IntoView {
    let s = State::here();
    let old = s.app.peek(|d| habits::log_on(d, &id, day).map(|l| (l.feel, l.text.clone())));
    let has_old = old.is_some();
    let old = old.unwrap_or_default();
    let (feel, text) = (RwSignal::new(old.0), RwSignal::new(old.1.clone()));
    let skip = StoredValue::new(false);
    let from = StoredValue::new_local(active());

    let view = s.app.memo({
        let id = id.clone();
        move |d, clock| {
            let h = d.habits.get(&id).cloned().unwrap_or_default();
            let today = clock.today();
            LogView { title: h.name, icon: h.icon, hue: h.hue.as_str(), date: told_on(day, today), now: day == today, old: has_old }
        }
    });
    // Hoàn tác lần ghi khi thẻ còn trống thì không còn gì để kể.
    let times = s.app.memo({
        let id = id.clone();
        move |d, _| habits::times_on(d, &id, day)
    });
    Effect::new(move |was: Option<u32>| {
        let now = times.get();
        if was.is_some_and(|was| was > 0) && now == 0 && feel.get_untracked() == 0 && text.with_untracked(|t| t.trim().is_empty()) {
            s.end_log();
        }
        now
    });
    on_cleanup(move || {
        let now = (feel.get_untracked(), text.get_untracked().trim().to_owned());
        if !skip.get_value() && now != old {
            let said = if now == Default::default() { t!("Đã xóa nhật ký") } else { t!("Đã lưu nhật ký") };
            s.change(move |_| Some(Action::Log { habit: id, day, feel: now.0, text: now.1 }), move |_| said.into());
        }
        // Bàn phím trở lại chỗ cũ. Chỗ đó không còn thì về màn, để phím Esc vẫn ăn.
        let from = from.try_update_value(Option::take).flatten();
        s.later("log back", 0, move || match (from.filter(|f| f.is_connected() && f.tag_name() != "BODY"), s.main.get_untracked()) {
            _ if s.log.with_untracked(Option::is_some) => {}
            (Some(from), _) => focus_still(&from),
            (None, Some(main)) => focus_screen(&main),
            _ => {}
        });
    });

    // Bàn phím thật thì gõ được ngay. Ngón tay thì không, để bàn phím ảo không bật lên che mất phần chọn sức.
    let area = NodeRef::<html::Textarea>::new();
    Effect::new(move |_| {
        if let Some(el) = area.get().filter(|_| !s.touch) {
            focus_end(&el);
        }
    });

    let end = On::from(move |_| s.end_log());
    let pass = On::from(move |_| {
        skip.set_value(true);
        s.end_log();
    });
    let drop = On::from(move |_| {
        feel.set(0);
        text.set(String::new());
        s.end_log();
    });
    let form = move || {
        view! {
            <HabitLogForm d=view feel=feel text=text on_feel=On::from(move |n| feel.set(n)) on_text=On::from(move |t| text.set(t))
                on_save=On::from(move |()| s.end_log()) on_skip=pass on_drop=drop text_ref=area phone=s.phone />
        }
    };
    let say = calc(move || view.with(|v| t!("Nhật ký {}", v.title)));
    if s.phone {
        // Cao hơn câu báo của trang chi tiết (60), vì câu đó nằm đúng chỗ hai nút.
        return view! {
            <Sheet title="" label=say z=61.0 on_close=end>
                {form()}
            </Sheet>
            <SaidOnTop />
        }
        .into_any();
    }
    // Câu báo ở gần đáy màn và nằm trên (z-index 5), nên thẻ đứng hơi cao để "Hoàn tác" và "Bản nhẹ" vẫn bấm được.
    view! {
        <div style="position: absolute; inset: 0; z-index: 4; box-sizing: border-box; padding: clamp(12px, calc(22vh - 130px), 160px) 20px 20px; display: flex; align-items: flex-start; justify-content: center">
            <button type="button" data-cover tabindex="-1" aria-label=t!("Đóng") on:click=fire!(end) style="position: absolute; inset: 0; width: 100%; padding: 0; border: 0; background: var(--shade-2); cursor: default; animation: bz-fade .18s ease" />
            <section role="dialog" aria-modal="true" aria-label=at!(say) style="position: relative; width: 480px; max-width: 100%; max-height: 100%; box-sizing: border-box; padding: 20px; overflow: auto; background: var(--paper); border: 2px solid var(--line-2); border-bottom-width: 6px; border-radius: 24px; animation: bz-rise .24s ease">
                {form()}
            </section>
        </div>
    }
    .into_any()
}

/// Điện thoại: tấm trượt che mất câu báo ở đáy màn, nên trong lúc kể nó hiện lại ở trên cùng.
#[component]
fn SaidOnTop() -> impl IntoView {
    let s = State::here();
    let on = calc(move || s.app.said.with(Option::is_some));
    let text = calc(move || s.app.said.with(|x| x.as_ref().map(|x| x.text.clone()).unwrap_or_default()));
    let undo = calc(move || s.app.said.with(|x| x.as_ref().is_some_and(|x| x.button.as_ref().is_some_and(|b| b.0 == t!("Hoàn tác")))));
    let least = calc(move || {
        let no = s.app.said.with(|x| x.as_ref().map(|x| x.no));
        if s.just.with(|j| j.as_ref().is_some_and(|j| Some(j.1) == no)) { t!("Bản nhẹ") } else { "" }.to_owned()
    });
    let press = move |_| {
        if let Some((_, run)) = s.app.said.with_untracked(|x| x.as_ref().and_then(|x| x.button.clone())) {
            run.call(());
        }
    };
    let to_least = move |_| {
        if let Some((id, _)) = s.just.get_untracked() {
            s.set_amount(id, Amount::Least, true);
        }
    };
    view! {
        <Show when=yes!(on)>
            <div style="position: absolute; z-index: 62; left: 12px; right: 12px; top: calc(var(--safe-top, env(safe-area-inset-top, 0px)) + 12px); display: flex; justify-content: center; pointer-events: none">
                <div style="min-width: 0; pointer-events: auto; animation: bz-drop .2s ease">
                    <Toast text=text undo=undo more=least phone=true on_undo=On::from(press) on_more=On::from(to_least) on_close=On::from(move |_| s.app.said.set(None)) />
                </div>
            </div>
        </Show>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use blitz_core::time::clamp_day;

    #[test]
    fn near_days_are_named_and_older_ones_say_their_weekday() {
        let today = clamp_day(2026, 12, 24);
        let say = |y, m, d| told_on(clamp_day(y, m, d), today);
        assert_eq!(say(2026, 12, 24), "Hôm nay, 24/12");
        assert_eq!(say(2026, 12, 23), "Hôm qua, 23/12");
        assert_eq!(say(2026, 12, 22), "Thứ Ba, 22/12");
        assert_eq!(say(2025, 12, 31), "Thứ Tư, 31/12/2025");
    }
}
