//! Từ HabitSchedule.dc.html của bản vẽ. Trong app nó đặt Weekly goal và Daily goal, nên chỉ có hai cách chọn đầu và cuối.
use crate::prelude::*;
use blitz_core::rules::DAILY_GOAL_MOST;
use serde::Deserialize;

/// Lịch của một habit. `kind`: `every`, `days` hoặc `times`.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(default)]
pub struct Sched {
    #[serde(deserialize_with = "kit::view::word")]
    pub kind: Word,
    /// Thứ trong tuần, 0 là thứ Hai.
    pub days: Vec<u8>,
    pub times: u8,
    /// Với `times`: đã chọn những thứ cụ thể trong `days`, và `times` bằng số thứ đó.
    pub pick: bool,
    /// Mỗi ngày mấy lần.
    pub daily: u8,
}

impl Default for Sched {
    fn default() -> Self {
        Sched { kind: "days", days: vec![0, 2, 4], times: 3, pick: false, daily: 1 }
    }
}

impl Sched {
    /// Không đặt Weekly goal thì habit là việc của mỗi ngày.
    pub fn from_goal(goal: Option<u8>, daily: u8) -> Sched {
        Sched { kind: if goal.is_some() { "times" } else { "every" }, times: goal.unwrap_or(3), daily: daily.max(1), ..Sched::default() }
    }

    pub fn goal(&self) -> Option<u8> {
        (self.kind == "times").then_some(self.times)
    }

    /// Đặt thêm những thứ đã chọn cho Weekly goal. Trống là ngày nào cũng được.
    pub fn on_days(mut self, days: &[u8]) -> Sched {
        if !days.is_empty() {
            (self.pick, self.days) = (true, days.to_vec());
        }
        self
    }

    /// Những thứ đã chọn, để lưu. Trống khi không chọn thứ.
    pub fn weekdays(&self) -> Vec<u8> {
        let mut days = if self.kind == "times" && self.pick { self.days.clone() } else { vec![] };
        days.sort_unstable();
        days
    }

    /// Nói gọn đang đặt gì: "Mỗi ngày", "3 ngày một tuần".
    pub(crate) fn say(&self) -> String {
        let picked = self.weekdays();
        if !picked.is_empty() {
            let names = week_names();
            let days = picked.iter().filter_map(|d| names.get(usize::from(*d))).map(|n| n.0).collect::<Vec<_>>().join(", ");
            return match self.daily {
                0 | 1 => days,
                n => t!("{days}, mỗi ngày {n} lần", days, n),
            };
        }
        match (self.kind, self.daily, self.times) {
            ("every", 0 | 1, _) => t!("Mỗi ngày").into(),
            ("every", n, _) => t!("Mỗi ngày {n} lần", n),
            ("times", 0 | 1, m) => t!("{m} ngày một tuần", m),
            ("times", n, m) => t!("{m} ngày một tuần, mỗi ngày {n} lần", m, n),
            _ => {
                let m = self.days.len();
                t!("{m} ngày một tuần", m)
            }
        }
    }

    /// Một câu nói khi nào thì chuỗi dài thêm.
    fn rule(&self) -> String {
        match (self.kind, self.daily, self.times) {
            ("every", 0 | 1, _) => t!("Mỗi ngày làm xong thì chuỗi thêm 1 ngày.").into(),
            ("every", n, _) => t!("Đủ {n} lần mới xong ngày đó, và chuỗi thêm 1 ngày.", n),
            ("times", 0 | 1, m) => t!("Hết tuần mà đủ {m} ngày thì chuỗi thêm 1 tuần.", m),
            ("times", n, m) => t!("Ngày nào đủ {n} lần mới tính. Hết tuần đủ {m} ngày thì chuỗi thêm 1 tuần.", n, m),
            _ => String::new(),
        }
    }
}

#[derive(Clone, PartialEq)]
struct Pick {
    label: &'static str,
    say: &'static str,
    on: bool,
    look: String,
    press: On,
}

#[component]
pub fn HabitSchedule(
    #[prop(into, optional)] value: Signal<Sched>,
    #[prop(into, default = "coral".into())] hue: Signal<&'static str>, // ["yellow","sky","coral","grape","mint","pink"]
    #[prop(into, optional)] on_change: On<Sched>,
    #[prop(into, optional)] phone: Signal<bool>,
    /// Đặt Weekly goal: không có "Chọn thứ", và số là số ngày trong 7 ngày.
    #[prop(optional)] goal: bool,
) -> impl IntoView {
    let day = calc(move || if phone.get() { 44 } else { 42 });
    let put = move |f: &dyn Fn(&mut Sched)| {
        let mut v = value.get_untracked();
        f(&mut v);
        on_change.call(v);
    };
    let kinds = calc(move || {
        let now = value.with(|v| v.kind);
        let all = [("every", t!("Mỗi ngày")), ("days", t!("Chọn thứ")), ("times", if goal { t!("Vài ngày một tuần") } else { t!("Mấy lần một tuần") })];
        let shown = all.into_iter().filter(|(k, _)| !goal || *k != "days");
        let press = |k: &'static str| On::from(move |_| put(&|v| v.kind = k));
        shown.map(|(k, label)| Pick { label, say: "", on: k == now, look: String::new(), press: press(k) }).collect::<Vec<_>>()
    });
    let times = calc(move || value.with(|v| v.kind == "times"));
    let count = calc(move || value.with(|v| v.times));
    let pick = calc(move || value.with(|v| v.pick));
    let turn_pick = On::from(move |_: ev::MouseEvent| put(&turn_picking));
    // Hàng thứ trong tuần hiện cho "Chọn thứ", và cho Weekly goal đã bật chọn ngày.
    let picking = calc(move || value.with(|v| v.kind == "days" || (goal && v.kind == "times" && v.pick)));
    let counting = calc(move || value.with(|v| v.kind == "times" && !(goal && v.pick)));
    let less = move |_| put(&|v| v.times = (v.times - 1).max(1));
    let plus = move |_| put(&|v| v.times = (v.times + 1).min(7));
    let daily = calc(move || value.with(|v| v.daily));
    let many = calc(move || value.with(|v| v.daily > 1));
    let turn_many = On::from(move |_: ev::MouseEvent| put(&|v| v.daily = if v.daily > 1 { 1 } else { 2 }));
    let rule = calc(move || value.with(Sched::rule));
    // Một lần thì tắt chip đi, nên ở đây ít nhất là hai.
    let less_daily = move |_| put(&|v| v.daily = v.daily.saturating_sub(1).max(2));
    let plus_daily = move |_| put(&|v| v.daily = v.daily.saturating_add(1).min(DAILY_GOAL_MOST));
    let week = calc(move || {
        let on = value.with(|v| v.days.clone());
        let cell = |(i, (label, say)): (u8, (&'static str, &'static str))| {
            let on = on.contains(&i);
            let look = if on {
                "background: var(--face); border: 2px solid var(--edge); border-bottom-width: 4px; color: var(--hink)"
            } else {
                "background: var(--paper); border: 2px solid var(--line); border-bottom-width: 4px; color: var(--ink-2)"
            };
            let press = On::from(move |_| put(&|v| turn(v, i)));
            Pick { label, say, on, look: format!("box-sizing: border-box; border-radius: 12px; {look}"), press }
        };
        (0..).zip(week_names()).map(cell).collect::<Vec<_>>()
    });
    let title = if goal { t!("Mục tiêu") } else { t!("Lịch" @ "habit") };
    let less_label = if goal { t!("Bớt một ngày mỗi tuần") } else { t!("Bớt một lần mỗi tuần") };
    let plus_label = if goal { t!("Thêm một ngày mỗi tuần") } else { t!("Thêm một lần mỗi tuần") };
    let unit = if goal { t!("ngày mỗi tuần, ngày nào cũng được") } else { t!("lần một tuần, tự chọn ngày") };
    view! {
        <div>
            <div style="display: flex; flex-direction: column; gap: 8px">
                <div role="group" aria-label=title style="display: flex; flex-wrap: wrap; gap: 6px">
                    <Each list=kinds key=|i, _| i let:k>
                        <Chip label=sig!(k.label) icon="" hue=hue on=sig!(k.on) on_press=sig!(k.press) />
                    </Each>
                    <Chip label=t!("Nhiều lần một ngày") icon="" hue=hue on=many on_press=turn_many />
                </div>
                <Show when=move || goal && times.get()>
                    <div style="display: flex">
                        <Chip label=t!("Chọn ngày cụ thể") icon="" hue=hue on=pick on_press=turn_pick />
                    </div>
                </Show>
                <Show when=yes!(picking)>
                    <div role="group" aria-label=t!("Những thứ trong tuần") data-hue=at!(hue) style="display: flex; justify-content: space-between">
                        <Each list=week key=|i, _| i let:w>
                            <button type="button" aria-label=at!(w.say) aria-pressed=at!(w.on) on:click=fire!(w.press) style=css!("width: {}px; height: 40px; padding: 0; {}; font: 800 14px/1 Nunito, sans-serif; cursor: pointer", day, w.look)>
                                <span>{txt!(w.label)}</span>
                            </button>
                        </Each>
                    </div>
                </Show>
                <Show when=yes!(counting)>
                    <div style="display: flex; align-items: center; gap: 8px">
                        <IconButton icon="minus" label=less_label size=40.0 glyph=18.0 w=3.2 on_press=less />
                        <span style="min-width: 26px; text-align: center; font-size: 22px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.15">
                            <span>{txt!(count)}</span>
                        </span>
                        <IconButton icon="plus" label=plus_label size=40.0 glyph=18.0 w=3.2 on_press=plus />
                        <span style="margin-left: 4px; font-size: 15px">
                            {unit}
                        </span>
                    </div>
                </Show>
                <Show when=yes!(many)>
                    <div style="display: flex; align-items: center; gap: 8px">
                        <IconButton icon="minus" label=t!("Bớt một lần mỗi ngày") size=40.0 glyph=18.0 w=3.2 on_press=less_daily />
                        <span style="min-width: 26px; text-align: center; font-size: 22px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.15">
                            <span>{txt!(daily)}</span>
                        </span>
                        <IconButton icon="plus" label=t!("Thêm một lần mỗi ngày") size=40.0 glyph=18.0 w=3.2 on_press=plus_daily />
                        <span style="margin-left: 4px; font-size: 15px">
                            {t!("lần mỗi ngày")}
                        </span>
                    </div>
                </Show>
                <Show when=yes!(rule)>
                    <div style="font-size: 14px; line-height: 19px; color: var(--ink-3)">
                        <span>{txt!(rule)}</span>
                    </div>
                </Show>
            </div>
        </div>
    }
}

/// Ngắn và đầy đủ, từ thứ Hai.
fn week_names() -> [(&'static str, &'static str); 7] {
    [(t!("T2"), t!("Thứ hai")), (t!("T3"), t!("Thứ ba")), (t!("T4"), t!("Thứ tư")), (t!("T5"), t!("Thứ năm")), (t!("T6"), t!("Thứ sáu")), (t!("T7"), t!("Thứ bảy")), (t!("CN"), t!("Chủ nhật"))]
}

/// Bật hoặc tắt việc chọn thứ. Bật lên thì số thứ giữ bằng số ngày đang đặt, tính từ thứ Hai nếu chưa khớp.
fn turn_picking(v: &mut Sched) {
    v.pick = !v.pick;
    if v.pick && v.days.len() != usize::from(v.times) {
        v.days = (0..v.times).collect();
    }
}

/// Bật hoặc tắt một thứ. Luôn còn ít nhất một thứ.
fn turn(v: &mut Sched, day: u8) {
    if !v.days.contains(&day) {
        v.days.push(day);
    } else if v.days.len() > 1 {
        v.days.retain(|d| *d != day);
    }
    if v.pick {
        v.times = v.days.len() as u8;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_rule_says_when_the_streak_grows() {
        let say = |goal, daily| Sched::from_goal(goal, daily).rule();
        assert_eq!(say(None, 1), "Mỗi ngày làm xong thì chuỗi thêm 1 ngày.");
        assert_eq!(say(None, 6), "Đủ 6 lần mới xong ngày đó, và chuỗi thêm 1 ngày.");
        assert_eq!(say(Some(4), 1), "Hết tuần mà đủ 4 ngày thì chuỗi thêm 1 tuần.");
        assert!(say(Some(5), 3).starts_with("Ngày nào đủ 3 lần mới tính."));
    }

    #[test]
    fn the_goal_reads_in_a_few_words() {
        let say = |goal, daily| Sched::from_goal(goal, daily).say();
        assert_eq!([say(None, 1), say(None, 6), say(Some(3), 1)], ["Mỗi ngày", "Mỗi ngày 6 lần", "3 ngày một tuần"]);
        assert_eq!(say(Some(3), 2), "3 ngày một tuần, mỗi ngày 2 lần");
        assert_eq!(Sched::from_goal(Some(2), 1).on_days(&[4, 1]).say(), "T3, T6");
    }

    #[test]
    fn picked_days_set_the_weekly_goal() {
        let mut v = Sched::from_goal(Some(5), 1);
        turn_picking(&mut v);
        assert_eq!(v.weekdays(), [0, 1, 2, 3, 4]);
        turn(&mut v, 4);
        assert_eq!((v.goal(), v.weekdays()), (Some(4), vec![0, 1, 2, 3]));
    }
}
