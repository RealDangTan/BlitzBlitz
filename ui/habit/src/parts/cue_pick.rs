//! Chọn Cue của một habit: sau một việc, sau một habit khác, hay vào giờ nào. Giờ chọn bằng bánh xe của bảng chọn ngày,
//! không phải gõ. Bản vẽ chưa có phần này, nên dùng lại Chip và ô nhập.
use super::{CAPTION, FIELD, mid};
use crate::prelude::*;
use blitz_core::remind::is_quiet;
use blitz_core::{fmt, habits};

/// Giờ đặt sẵn khi vừa chọn "Vào giờ".
const FIRST: Minute = 7 * 60;

/// Việc hay làm mỗi ngày, để gợi ý cho "Sau một việc".
const MOMENTS: [&str; 6] = [vi!("ngủ dậy"), vi!("pha cà phê"), vi!("đánh răng"), vi!("ăn tối"), vi!("tan làm"), vi!("lên giường")];

/// Cue đang chọn dở. Chưa đủ thì chưa thành [`Cue`].
#[derive(Clone, Debug, Default, PartialEq)]
pub enum CueDraft {
    #[default]
    None,
    When(String),
    After(Option<Id>),
    Time(Times),
}

/// Các giờ nhắc đang chọn. Luôn có ít nhất một giờ.
#[derive(Clone, Debug, PartialEq)]
pub struct Times {
    /// Những giờ đã chọn, trừ giờ đang chỉnh.
    set: Vec<Minute>,
    /// Giờ mà bánh xe đang chỉnh. Để riêng ra, nên lăn ngang qua một giờ đã có thì không nuốt mất giờ đó.
    open: Option<Minute>,
    /// Đang mở phần điền các giờ cách đều.
    even: Option<Even>,
}

impl Default for Times {
    fn default() -> Self {
        Times { set: vec![], open: Some(FIRST), even: None }
    }
}

/// "Cứ 1 tiếng, từ 8:00 đến 22:00".
#[derive(Clone, Debug, PartialEq)]
struct Even {
    every: Minute,
    from: Minute,
    until: Minute,
    /// Bánh xe đang chỉnh giờ cuối, không phải giờ đầu.
    last: bool,
}

impl Default for Even {
    fn default() -> Self {
        Even { every: 60, from: 8 * 60, until: 22 * 60, last: false }
    }
}

impl Even {
    fn times(&self) -> Vec<Minute> {
        habits::spread(self.from, self.until, self.every)
    }
}

impl Times {
    fn of(set: Vec<Minute>) -> Times {
        Times { set, open: None, even: None }
    }

    fn cue(&self) -> Option<Cue> {
        Cue::times(self.set.iter().copied().chain(self.open))
    }

    /// Mọi giờ đã chọn, sớm trước.
    fn all(&self) -> Vec<Minute> {
        match self.cue() {
            Some(Cue::Time(all)) => all,
            _ => vec![],
        }
    }

    /// Mở bánh xe để chỉnh một giờ. Bấm lại giờ đang chỉnh thì cất bánh xe đi.
    fn turn(&mut self, m: Minute) {
        let open = (self.open != Some(m)).then_some(m);
        *self = Times { open, ..Times::of(self.all().into_iter().filter(|x| Some(*x) != open).collect()) };
    }

    /// Thêm một giờ, sau giờ cuối một tiếng, và mở bánh xe để chỉnh nó.
    fn more(&mut self) {
        let all = self.all();
        let last = all.last().copied().unwrap_or(FIRST);
        if let Some(new) = (1..24).map(|h| (last + h * 60) % 1440).find(|m| !all.contains(m)) {
            *self = Times { open: Some(new), ..Times::of(all) };
        }
    }

    /// Bỏ một giờ. Giờ cuối cùng thì không bỏ được: muốn thôi nhắc thì bỏ chọn "Vào giờ".
    fn less(&mut self, m: Minute) {
        let left: Vec<Minute> = self.all().into_iter().filter(|x| *x != m).collect();
        if !left.is_empty() {
            let open = self.open.filter(|x| *x != m);
            *self = Times { open, ..Times::of(left.into_iter().filter(|x| Some(*x) != open).collect()) };
        }
    }

    /// Mở hoặc cất phần điền các giờ cách đều.
    fn turn_even(&mut self) {
        let even = if self.even.is_some() { None } else { Some(Even::default()) };
        *self = Times { even, ..Times::of(self.all()) };
    }

    /// Một dòng nói app sẽ nhắc thế nào.
    fn hint(&self, hush: Option<(u8, u8)>) -> String {
        let all = self.all();
        let quiet: Vec<Minute> = all.iter().copied().filter(|m| is_quiet(hush, *m)).collect();
        match (all.len(), quiet.len(), hush) {
            (0 | 1, 1, Some((_, to))) => t!("Lúc đó app không nhắc, nên đợi tới {}.", fmt::time(Minute::from(to) * 60)),
            (0 | 1, ..) => t!("App nhắc vào giờ này. Làm lúc khác vẫn tính.").into(),
            (_, 0, _) => t!("Đã làm đủ lần tới giờ nào thì giờ đó app im.").into(),
            (_, 1..=3, _) => t!("Ban đêm app không nhắc, nên bỏ qua {}.", fmt::times(&quiet)),
            (_, n, _) => t!("Ban đêm app không nhắc, nên bỏ qua {n} giờ.", n),
        }
    }
}

/// Các chip cao tối đa chừng này: ba hàng và nửa hàng nữa, để thấy là còn cuộn được.
const CHIPS: &str = "display: flex; flex-wrap: wrap; gap: 6px; max-height: 152px; overflow-y: auto; overscroll-behavior: contain; scrollbar-width: thin";
const NOTE: &str = "font-size: 14px; line-height: 19px; color: var(--ink-3)";

impl From<&Option<Cue>> for CueDraft {
    fn from(cue: &Option<Cue>) -> Self {
        match cue {
            None => CueDraft::None,
            Some(Cue::Text(t)) => CueDraft::When(t.clone()),
            Some(Cue::After(id)) => CueDraft::After(Some(id.clone())),
            Some(Cue::Time(all)) => CueDraft::Time(Times::of(all.clone())),
        }
    }
}

impl CueDraft {
    /// Cue để lưu. Chọn dở thì coi như chưa đặt.
    pub fn cue(&self) -> Option<Cue> {
        match self {
            CueDraft::None => None,
            CueDraft::When(t) => Some(t.trim()).filter(|t| !t.is_empty()).map(|t| Cue::Text(t.into())),
            CueDraft::After(id) => id.clone().map(Cue::After),
            CueDraft::Time(t) => t.cue(),
        }
    }

    /// Phần "khi nào" của câu nói về habit, viết để đứng giữa câu: "sau khi pha cà phê", "lúc 7:00". Chưa chọn xong thì
    /// trống.
    pub fn phrase(&self, others: &[Other]) -> String {
        match self {
            CueDraft::None => String::new(),
            CueDraft::When(text) => match text.trim() {
                "" => String::new(),
                text => t!("sau khi {}", text),
            },
            CueDraft::After(id) => {
                let first = others.iter().find(|o| Some(&o.id) == id.as_ref());
                first.map(|o| t!("sau khi {}", mid(&o.name))).unwrap_or_default()
            }
            CueDraft::Time(t) => match t.all().as_slice() {
                [] => String::new(),
                // Nhiều giờ quá thì chỉ nói khoảng.
                [first, .., last] if t.all().len() > 3 => t!("từ {} đến {}, {} lần", fmt::time(*first), fmt::time(*last), t.all().len()),
                all => t!("lúc {}", fmt::times(all)),
            },
        }
    }

    fn kind(&self) -> usize {
        match self {
            CueDraft::None => 0,
            CueDraft::When(_) => 1,
            CueDraft::After(_) => 2,
            CueDraft::Time(_) => 3,
        }
    }
}

/// Một habit khác, để lấy làm Cue.
#[derive(Clone, Debug, PartialEq)]
pub struct Other {
    pub id: Id,
    pub name: String,
    pub icon: String,
    pub hue: Word,
}

#[derive(Clone, PartialEq)]
struct Pick {
    label: &'static str,
    on: bool,
    press: On,
}

#[component]
pub fn CuePick(
    #[prop(into)] cue: Signal<CueDraft>,
    /// Các habit lấy làm Cue được: không có chính nó, và không có habit nào đang đợi nó.
    #[prop(into)]
    others: Signal<Vec<Other>>,
    #[prop(into)] hue: Signal<&'static str>,
    /// Giờ không nhắc ban đêm.
    #[prop(into, optional)]
    hush: Signal<Option<(u8, u8)>>,
    /// Kèm vài gợi ý cho "Sau một việc", dành cho lúc đặt lần đầu.
    #[prop(optional)]
    ideas: bool,
    #[prop(into, optional)] phone: Signal<bool>,
    #[prop(into)] on_change: On<CueDraft>,
) -> impl IntoView {
    let kind = Memo::new(move |_| cue.with(CueDraft::kind));
    // Đổi qua lại giữa ba cách thì chữ, habit và giờ đã chọn của từng cách vẫn còn. Bấm lại cách đang chọn là bỏ Cue.
    let kept = StoredValue::new([CueDraft::When(String::new()), CueDraft::After(None), CueDraft::Time(Times::default())]);
    let turn = move |n: usize| {
        let now = cue.get_untracked();
        let was = now.kind();
        if was > 0 {
            kept.update_value(|k| k[was - 1] = now);
        }
        on_change.call(if n == was { CueDraft::None } else { kept.with_value(|k| k[n - 1].clone()) });
    };
    let picks = calc(move || {
        let now = kind.get();
        [(1, t!("Sau một việc")), (2, t!("Sau habit khác")), (3, t!("Vào giờ"))]
            .into_iter()
            .filter(|(n, _)| *n != 2 || now == 2 || others.with(|o| !o.is_empty()))
            .map(|(n, label)| Pick { label, on: n == now, press: On::from(move |_| turn(n)) })
            .collect::<Vec<_>>()
    });
    let (when, after, time) = (calc(move || kind.get() == 1), calc(move || kind.get() == 2), calc(move || kind.get() == 3));
    let text = calc(move || match cue.get() {
        CueDraft::When(t) => t,
        _ => String::new(),
    });
    let times = Memo::new(move |_| {
        cue.with(|c| match c {
            CueDraft::Time(t) => t.clone(),
            _ => Times::default(),
        })
    });
    let field = NodeRef::<html::Input>::new();
    // Chọn "Sau một việc" thì gõ được ngay. Điện thoại có gợi ý thì khoan: bàn phím lên là che mất chúng.
    Effect::new(move |old: Option<usize>| {
        let now = kind.get();
        if old.is_some_and(|old| old != now)
            && !(ideas && phone.get_untracked())
            && let Some(el) = field.get_untracked()
        {
            focus_end(&el);
        }
        now
    });
    let say = move |text: String| on_change.call(CueDraft::When(text));
    view! {
        <div>
            <div style="display: flex; flex-direction: column; gap: 10px">
                <div role="group" aria-label=t!("Khi nào làm") style="display: flex; flex-wrap: wrap; gap: 6px 4px">
                    <Each list=picks key=|i, _| i let:p>
                        <Chip label=sig!(p.label) icon="" hue=hue on=sig!(p.on) on_press=sig!(p.press) />
                    </Each>
                </div>
                <Show when=yes!(when)>
                    <input aria-label=t!("Sau khi làm gì") placeholder=t!("Ví dụ: pha cà phê") autocomplete="off" node_ref=field prop:value=txt!(text) on:input=move |e| say(event_target_value(&e)) style=FIELD />
                    <Show when=move || ideas>
                        <div role="group" aria-label=t!("Gợi ý") style=CHIPS>
                            {MOMENTS.map(|m| view! { <Chip label=t!(m) icon="" hue=hue on=calc(move || text.with(|x| x == t!(m))) on_press=On::from(move |_| say(t!(m).into())) /> })}
                        </div>
                    </Show>
                </Show>
                <Show when=yes!(after)>
                    <div role="group" aria-label=t!("Sau habit nào") style=CHIPS>
                        <Each list=others key=|_, o| o.id.clone() let:o>
                            <Chip label=sig!(o.name) icon=sig!(o.icon) hue=sig!(o.hue) on=calc(move || cue.with(|c| o.with(|o| *c == CueDraft::After(Some(o.id.clone())))))
                                on_press=On::from(move |_| on_change.call(CueDraft::After(Some(o.with_untracked(|o| o.id.clone()))))) />
                        </Each>
                    </div>
                </Show>
                <Show when=yes!(time)>
                    <TimeSet value=times hue=hue hush=hush phone=phone on_change=On::from(move |t| on_change.call(CueDraft::Time(t))) />
                </Show>
            </div>
        </div>
    }
}

/// Các giờ đã chọn, và bánh xe để chỉnh một giờ trong đó.
#[component]
fn TimeSet(value: Memo<Times>, hue: Signal<&'static str>, hush: Signal<Option<(u8, u8)>>, phone: Signal<bool>, on_change: On<Times>) -> impl IntoView {
    let put = move |f: &dyn Fn(&mut Times)| {
        let mut t = value.get_untracked();
        f(&mut t);
        on_change.call(t);
    };
    // Có từ hai giờ trở lên thì mỗi giờ mới có dấu x.
    let chips = calc(move || {
        let all = value.with(Times::all);
        let many = all.len() > 1;
        all.into_iter().map(|m| (m, many)).collect::<Vec<_>>()
    });
    let open = calc(move || value.with(|t| t.open.is_some()));
    // Bánh xe đang cất đi thì vẫn đứng ở giờ cũ.
    let at = Memo::new(move |old: Option<&Minute>| value.with(|t| t.open).or(old.copied()).unwrap_or(FIRST));
    let even = Memo::new(move |old: Option<&Even>| value.with(|t| t.even.clone()).or(old.cloned()).unwrap_or_default());
    let filling = calc(move || value.with(|t| t.even.is_some()));
    let hint = calc(move || value.with(|t| t.hint(hush.get())));
    // Bánh xe hay phần cách đều vừa mở thì cuộn tới. Qua `Memo` để lăn bánh xe không kéo theo cả form.
    let block = NodeRef::<html::Div>::new();
    let opened = Memo::new(move |_| value.with(|t| (t.open.is_some(), t.even.is_some())));
    Effect::new(move |_| {
        if opened.get() != (false, false) {
            show_opened(block);
        }
    });
    view! {
        <div node_ref=block style="display: flex; flex-direction: column; gap: 10px">
            <div role="group" aria-label=t!("Các giờ nhắc") style=CHIPS>
                <Each list=chips key=|_, c| *c let:c>
                    {
                        let (m, many) = c.get_untracked();
                        let clear = if many { On::from(move |_: ev::MouseEvent| put(&|t| t.less(m))) } else { On::default() };
                        view! { <Chip label=fmt::time(m) icon="clock" hue=hue on=calc(move || value.with(|t| t.open == Some(m))) on_press=On::from(move |_| put(&|t| t.turn(m))) on_clear=clear /> }
                    }
                </Each>
            </div>
            <Show when=yes!(open)>
                <div data-wheels>
                    <TimeWheel label=t!("Giờ nhắc") value=at phone=phone focus=true on_pick=On::from(move |m| put(&|t| t.open = Some(m))) />
                </div>
            </Show>
            <div style="display: flex; flex-wrap: wrap; gap: 6px">
                <Chip label=t!("Thêm giờ") icon="plus" hue=hue on_press=On::from(move |_| put(&Times::more)) />
                <Chip label=t!("Điền cách đều") icon="" hue=hue on=filling on_press=On::from(move |_| put(&Times::turn_even)) />
            </div>
            <Show when=yes!(filling)>
                <EvenFill value=even hue=hue phone=phone on_change=On::from(move |e: Even| put(&|t| t.even = Some(e.clone()))) on_fill=On::from(move |all: Vec<Minute>| on_change.call(Times::of(all))) />
            </Show>
            <div style=NOTE>
                <span>{txt!(hint)}</span>
            </div>
        </div>
    }
}

/// Điền một loạt giờ cách đều nhau. Điền xong vẫn chỉnh hoặc bỏ từng giờ được.
#[component]
fn EvenFill(value: Memo<Even>, hue: Signal<&'static str>, phone: Signal<bool>, on_change: On<Even>, on_fill: On<Vec<Minute>>) -> impl IntoView {
    let put = move |f: &dyn Fn(&mut Even)| {
        let mut e = value.get_untracked();
        f(&mut e);
        on_change.call(e);
    };
    let steps = [(30, t!("30 phút")), (60, t!("1 tiếng")), (90, t!("1,5 tiếng")), (120, t!("2 tiếng"))];
    let step = move |(every, label): (Minute, &'static str)| {
        view! { <Chip label=label icon="" hue=hue on=calc(move || value.with(|e| e.every == every)) on_press=On::from(move |_| put(&|e| e.every = every)) /> }
    };
    let (from, until) = (calc(move || t!("Giờ đầu {}", fmt::time(value.with(|e| e.from)))), calc(move || t!("Giờ cuối {}", fmt::time(value.with(|e| e.until)))));
    let (first, last) = (calc(move || value.with(|e| !e.last)), calc(move || value.with(|e| e.last)));
    let at = calc(move || value.with(|e| if e.last { e.until } else { e.from }));
    let name = calc(move || if last.get() { t!("Giờ cuối") } else { t!("Giờ đầu") }.to_owned());
    let turn = move |m: Minute| put(&|e| *(if e.last { &mut e.until } else { &mut e.from }) = m);
    let fill_label = calc(move || t!("Điền {} giờ", value.with(|e| e.times().len())));
    view! {
        <div style="box-sizing: border-box; padding: 10px; background: var(--soft); border: 2px solid var(--line); border-radius: 14px; display: flex; flex-direction: column; gap: 8px">
            <div style=CAPTION>{t!("Cứ cách")}</div>
            <div role="group" aria-label=t!("Cách nhau bao lâu") style="display: flex; flex-wrap: wrap; gap: 6px 4px">
                {steps.map(step)}
            </div>
            <div role="group" aria-label=t!("Từ giờ nào tới giờ nào") style="display: flex; gap: 6px">
                <Chip label=from icon="" hue=hue on=first on_press=On::from(move |_| put(&|e| e.last = false)) />
                <Chip label=until icon="" hue=hue on=last on_press=On::from(move |_| put(&|e| e.last = true)) />
            </div>
            <div data-wheels>
                <TimeWheel label=name value=at phone=phone on_pick=On::from(turn) />
            </div>
            <div style="display: flex; justify-content: flex-end">
                <Button label=fill_label kind="color" hue=hue on_press=On::from(move |_| on_fill.call(value.with_untracked(Even::times))) />
            </div>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(all: &[Minute]) -> CueDraft {
        CueDraft::Time(Times::of(all.to_vec()))
    }

    #[test]
    fn choosing_a_time_starts_with_one_already_set() {
        assert_eq!(CueDraft::Time(Times::default()).cue(), Cue::times([420]));
    }

    #[test]
    fn times_are_added_opened_and_removed() {
        let mut t = Times::default();
        t.more();
        assert_eq!((t.all(), t.open), (vec![420, 480], Some(480)));
        // Lăn ngang qua giờ đã có rồi đi tiếp thì giờ đó vẫn còn.
        t.open = Some(420);
        assert_eq!(t.all(), [420]);
        t.open = Some(360);
        assert_eq!(t.all(), [360, 420]);
        t.turn(420);
        assert_eq!((t.all(), t.open), (vec![360, 420], Some(420)));
        t.turn(420);
        assert_eq!((t.all(), t.open), (vec![360, 420], None));
        t.less(360);
        t.less(420);
        assert_eq!(t.all(), [420]);
    }

    #[test]
    fn a_new_time_never_lands_on_one_already_there() {
        let mut t = Times::of(vec![0, 1380]);
        t.more();
        assert_eq!(t.all(), [0, 60, 1380]);
    }

    #[test]
    fn a_saved_cue_comes_back_the_way_it_was() {
        for cue in [Cue::times([420]), Cue::times([840, 900, 1020]), Some(Cue::Text("ăn tối".into())), Some(Cue::After("h1".into())), None] {
            assert_eq!(CueDraft::from(&cue).cue(), cue);
        }
    }

    #[test]
    fn the_hint_names_the_times_that_stay_quiet() {
        let night = Some((23, 7));
        let hint = |all: &[Minute]| Times::of(all.to_vec()).hint(night);
        assert_eq!(hint(&[360]), "Lúc đó app không nhắc, nên đợi tới 7:00.");
        assert_eq!(hint(&[360, 840, 1380]), "Ban đêm app không nhắc, nên bỏ qua 6:00 và 23:00.");
        assert_eq!(hint(&[840, 900]), "Đã làm đủ lần tới giờ nào thì giờ đó app im.");
    }

    #[test]
    fn unfinished_cues_are_not_saved() {
        assert_eq!(CueDraft::When("  ".into()).cue(), None);
        assert_eq!(CueDraft::After(None).cue(), None);
        assert_eq!(CueDraft::When(" ăn sáng ".into()).cue(), Some(Cue::Text("ăn sáng".into())));
    }

    #[test]
    fn the_phrase_fits_in_the_middle_of_a_sentence() {
        let others = [Other { id: "h1".into(), name: "Uống nước".into(), icon: "leaf".into(), hue: "coral" }];
        let say = |cue: CueDraft| cue.phrase(&others);
        assert_eq!(say(CueDraft::When(" ăn tối ".into())), "sau khi ăn tối");
        assert_eq!(say(CueDraft::After(Some("h1".into()))), "sau khi uống nước");
        assert_eq!(say(at(&[420])), "lúc 7:00");
        assert_eq!(say(at(&[840, 900, 1020])), "lúc 14:00, 15:00 và 17:00");
        assert_eq!(say(at(&habits::spread(480, 1320, 60))), "từ 8:00 đến 22:00, 15 lần");
        for cue in [CueDraft::None, CueDraft::When(" ".into()), CueDraft::After(None), CueDraft::After(Some("gone".into()))] {
            assert_eq!(say(cue), "");
        }
    }
}
