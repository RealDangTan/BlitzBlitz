//! D13. Thêm nhanh: bấm phím tắt ở bất kỳ app nào, gõ một câu, Enter là xong.

use super::super::focus;
use super::is_enter;
use crate::desk::State;
use crate::prelude::*;
use blitz_core::{Plan, fmt};
use wasm_bindgen::JsCast;

/// Ngừng gõ chừng này mili giây mới đọc câu, để chip không nhấp nháy theo từng chữ cái.
const PAUSE: u64 = 150;

/// Một phần đọc được từ câu đang gõ, bấm x thì bỏ được.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Part {
    When,
    Due,
    Level,
    Effort,
}

#[derive(Clone, PartialEq)]
struct Bit {
    part: Part,
    icon: &'static str,
    hue: Word,
    label: String,
}

fn bits(d: &Draft, today: Day) -> Vec<Bit> {
    let mut out = Vec::new();
    if d.plan.is_some() || d.time.is_some() {
        // Chỉ nói giờ thì là hôm nay, đúng như lúc thêm.
        let day = fmt::plan(d.plan.unwrap_or(Plan::on(today)), today);
        let label = match (d.time, d.until) {
            (Some(from), Some(to)) => format!("{day}, {} – {}", fmt::time(from), fmt::time(to)),
            (Some(from), None) => format!("{day}, {}", fmt::time(from)),
            _ => day,
        };
        out.push(Bit { part: Part::When, icon: "calendar", hue: "sky", label });
    }
    if let Some(due) = d.deadline {
        out.push(Bit { part: Part::Due, icon: "flag", hue: "coral", label: t!("Hạn {}", fmt::day(due, today)) });
    }
    let level = match d.priority {
        Priority::None => None,
        Priority::Low => Some("sky"),
        Priority::Medium => Some("yellow"),
        Priority::High => Some("coral"),
    };
    out.extend(level.map(|hue| Bit { part: Part::Level, icon: "flag", hue, label: d.priority.label().into() }));
    if let Some(e) = d.effort {
        out.push(Bit { part: Part::Effort, icon: "clock", hue: "mint", label: e.label().into() });
    }
    out
}

/// Bỏ những phần người dùng đã bấm x. Bỏ dù chỉ một phần thì tên việc là nguyên câu đã gõ, để không mất chữ nào: chữ
/// "mai" bị bỏ khỏi ngày có thể là tên người.
fn without(mut d: Draft, off: &[Bit], text: &str, today: Day) -> Draft {
    let gone: Vec<Bit> = bits(&d, today).into_iter().filter(|b| off.contains(b)).collect();
    for b in &gone {
        match b.part {
            Part::When => (d.plan, d.time, d.until) = (None, None, None),
            Part::Due => d.deadline = None,
            Part::Level => d.priority = Priority::None,
            Part::Effort => d.effort = None,
        }
    }
    if !gone.is_empty() {
        d.title = text.trim().to_owned();
    }
    d
}

#[component]
pub fn QuickBar() -> impl IntoView {
    let s = State::here();
    let on = calc(move || s.quick.with(Option::is_some));
    let (frame, input) = (NodeRef::<html::Div>::new(), NodeRef::<html::Input>::new());
    // Nằm ngoài `Show`, nên gõ dở mà đóng thì lần mở sau chữ còn nguyên.
    let text = RwSignal::new(String::new());
    let read = RwSignal::new(None::<Draft>);
    let off = RwSignal::new(Vec::<Bit>::new());
    let error = RwSignal::new(String::new());
    let turn = StoredValue::new(0u32);
    let busy = StoredValue::new(false);

    // Mở, hay bấm phím tắt lần nữa khi đang mở: đặt con trỏ và chọn hết chữ cũ.
    Effect::new(move |was: Option<Option<u32>>| {
        let now = s.quick.get();
        if now.is_some() && was.flatten() != now {
            error.set(String::new());
            s.later("quick-focus", 30, move || {
                if let Some(el) = input.try_get_untracked().flatten() {
                    focus(&el);
                    el.select();
                }
            });
        }
        now
    });
    Effect::new(move |_| {
        let now = text.get();
        turn.update_value(|n| *n += 1);
        let mine = turn.get_value();
        if now.trim().is_empty() {
            s.stop("quick-read");
            read.set(None);
            off.set(Vec::new());
            return;
        }
        s.later("quick-read", PAUSE, move || {
            spawn_local(async move {
                let got = api::quick(&now).await;
                // Câu đã đổi trong lúc đợi thì kết quả này cũ rồi.
                if turn.try_get_value() == Some(mine)
                    && let Ok(d) = got
                {
                    read.set(Some(d));
                }
            });
        });
    });

    // Bấm sang app khác thì lớp này chỉ biết qua việc mất bàn phím. Bấm vào widget khác thì bàn phím ở lại đó.
    let blur = window_event_listener(ev::blur, move |_| {
        if s.quick.try_get_untracked().flatten().is_some() {
            s.later("quick-blur", 150, move || {
                if !document().has_focus().unwrap_or(true) {
                    s.close_quick();
                }
            });
        }
    });
    let down = window_event_listener(ev::pointerdown, move |e| {
        let at = e.target().and_then(|t| t.dyn_into::<web_sys::Node>().ok());
        if frame.try_get_untracked().flatten().is_some_and(|f| !f.contains(at.as_ref())) {
            s.quick.set(None);
        }
    });
    on_cleanup(move || {
        blur.remove();
        down.remove();
        ["quick-focus", "quick-read", "quick-blur"].into_iter().for_each(|name| s.stop(name));
    });

    let today = move || s.app.now().today();
    let list = calc(move || {
        let found = read.with(|d| d.as_ref().map(|d| bits(d, today())).unwrap_or_default());
        off.with(|off| found.into_iter().filter(|b| !off.contains(b)).collect::<Vec<_>>())
    });
    let plain = calc(move || !list.with(|l| l.iter().any(|b| b.part == Part::Effort)));
    let refocus = move || {
        if let Some(el) = input.get_untracked() {
            focus(&el);
        }
    };
    let send = move || {
        let said = text.get_untracked();
        if said.trim().is_empty() || busy.get_value() {
            return;
        }
        busy.set_value(true);
        spawn_local(async move {
            // Đọc lại ngay lúc này, vì gõ xong bấm Enter liền thì chip chưa kịp theo.
            let d = api::quick(&said).await.unwrap_or_else(|_| Draft { title: said.trim().to_owned(), ..Draft::default() });
            if s.gone() || busy.is_disposed() {
                return;
            }
            let d = without(d, &off.get_untracked(), &said, today());
            let title = d.title.clone();
            let done = s.app.act(Action::Add(d)).await;
            if s.gone() || busy.is_disposed() {
                return;
            }
            busy.set_value(false);
            match done {
                Ok(r) => {
                    // Đã kịp gõ thêm thì giữ ô mở cho câu mới.
                    if text.get_untracked() == said {
                        text.set(String::new());
                        s.close_quick();
                    }
                    s.app.say_undo(t!("Đã thêm “{title}”", title), r.batch);
                }
                Err(e) => error.set(e.0),
            }
        });
    };
    // Esc nổi lên khung bên ngoài, `State::on_key` đóng ô này trước mọi thứ khác.
    let key = move |e: ev::KeyboardEvent| {
        if is_enter(&e) {
            e.prevent_default();
            send();
        }
    };
    let write = move |e: ev::Event| {
        error.set(String::new());
        text.set(event_target_value(&e));
    };
    view! {
        <Show when=yes!(on)>
            <div node_ref=frame class="hit" style="position: absolute; left: 0; right: 0; top: 18%; z-index: 80; width: 640px; max-width: calc(100% - 32px); margin: 0 auto; animation: bz-rise .18s ease">
                <section role="dialog" aria-label=t!("Thêm nhanh") data-hue="sky" style="width: 100%; box-sizing: border-box; padding: 8px 10px 12px 18px; background: var(--paper); border: 3px solid var(--blue); border-bottom-width: 7px; border-radius: 24px">
                    <div style="display: flex; align-items: center; gap: 13px">
                        <Icon icon="plus" size=26.0 fill="none" stroke="var(--blue)" w=3.2 />
                        <input node_ref=input aria-label=t!("Tên việc") placeholder=t!("Việc gì nào?") prop:value=txt!(text) on:input=write on:keydown=key style="flex: 1; min-width: 0; height: 52px; padding: 0; border: 0; outline: 0; background: transparent; font: 800 20px/26px Nunito, sans-serif; color: var(--ink)" />
                        <KeyCap label="Enter" />
                    </div>
                    <div style="margin-top: 4px; display: flex; flex-wrap: wrap; align-items: center; gap: 8px">
                        <Each list=list key=|_, b| b.part let:b>
                            <Chip label=sig!(b.label) icon=calc(move || b.with(|b| b.icon.to_owned())) hue=sig!(b.hue) on=true on_press=move |_: ev::MouseEvent| refocus()
                                on_clear=move |_: ev::MouseEvent| {
                                    off.update(|l| l.push(b.get_untracked()));
                                    refocus();
                                } />
                        </Each>
                        <Still icon="inbox" label="Inbox" />
                        <Show when=yes!(plain)>
                            <Still icon="clock" label=Effort::default().label() />
                        </Show>
                        <span style="flex: 1" />
                        <span style="padding-right: 6px; font: 800 14px/20px Nunito, sans-serif; color: var(--ink-3)">
                            <span>{t!("Esc để đóng")}</span>
                        </span>
                    </div>
                    <Show when=yes!(error)>
                        <div role="alert" style="margin-top: 8px; font: 800 14px/20px Nunito, sans-serif; color: var(--ink-2)">
                            <span>{txt!(error)}</span>
                        </div>
                    </Show>
                </section>
            </div>
        </Show>
    }
}

/// Điều app tự chọn khi câu không nói gì. Chỉ để đọc nên không phải là nút.
#[component]
fn Still(icon: &'static str, label: &'static str) -> impl IntoView {
    view! {
        <div>
            <span style="box-sizing: border-box; height: 38px; padding: 0 12px; border: 2px solid var(--line); border-bottom-width: 4px; border-radius: 12px; display: flex; align-items: center; gap: 7px; font: 800 14px/1.2 Nunito, sans-serif; color: var(--ink-2)">
                <Icon icon=icon size=17.0 fill="none" stroke="var(--ink-2)" w=2.4 />
                <span>{label}</span>
            </span>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(day: u32) -> Day {
        Day::from_ymd_opt(2026, 12, day).unwrap()
    }

    /// "Gọi thợ mai 9 giờ gấp"
    fn call() -> Draft {
        Draft { title: "Gọi thợ".into(), plan: Some(Plan::on(d(24))), time: Some(540), priority: Priority::High, ..Draft::default() }
    }

    fn labels(d: &Draft, today: Day) -> Vec<String> {
        bits(d, today).into_iter().map(|b| b.label).collect()
    }

    #[test]
    fn every_part_that_was_read_has_a_chip() {
        assert_eq!(labels(&call(), d(23)), ["Ngày mai, 9:00", "High"]);
        assert_eq!(labels(&Draft { time: Some(540), ..Draft::default() }, d(23)), ["Hôm nay, 9:00"]);
        assert!(bits(&Draft::default(), d(23)).is_empty());
    }

    #[test]
    fn dropping_a_part_gives_the_words_back() {
        let text = "Gọi thợ mai 9 giờ gấp";
        let off = [bits(&call(), d(23))[0].clone()];
        let kept = without(call(), &off, text, d(23));
        assert_eq!((kept.title.as_str(), kept.plan, kept.time, kept.priority), (text, None, None, Priority::High));
        // Gõ sang ngày khác thì đó là một phần mới, chưa ai bỏ.
        let other = Draft { plan: Some(Plan::on(d(25))), ..call() };
        assert_eq!(without(other.clone(), &off, text, d(23)), other);
    }
}
