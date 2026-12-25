//! Main: bạn là ai và làm được gì.
use super::done::{DoneList, Memory};
use super::gifts::Gifts;
use super::menus::Anchor;
use crate::dom::{near, typing};
use crate::prelude::*;
use blitz_core::model::Did;
use blitz_core::{note, progress};

/// Chưa bấm "Xem cả" thì hiện bấy nhiêu Result.
const FIRST: usize = 3;
const TILTS: [f64; 6] = [-3.0, 2.0, -2.0, 3.0, -2.0, 2.0];

#[derive(Clone, PartialEq)]
pub(super) struct Told {
    pub id: Id,
    text: String,
    from: String,
    cv: bool,
    look: Look,
    big: bool,
}

/// Mọi Result, mới nhất trước.
pub(super) fn results(d: &blitz_core::Data) -> Vec<blitz_core::Outcome> {
    let mut all: Vec<_> = d.outcomes.values().filter(|o| o.trashed.is_none()).cloned().collect();
    all.sort_by_key(|o| std::cmp::Reverse((o.day, o.created)));
    all
}

/// Hình của một Result: ảnh đầu tiên trong mô tả của việc đó, không có thì ảnh bìa của Project.
fn look_of_result(s: State, o: &blitz_core::Outcome) -> Look {
    let pic = s.app.with(|d| {
        let of = d.completions.get(o.completion.as_ref()?)?.of.clone();
        note::cover(&d.tasks.get(&of)?.note)
    });
    match (pic, &o.project) {
        (Some(src), _) => look_at(&src),
        (_, Some(p)) => s.cover_of(&Place::root(p.clone())).into_iter().next().unwrap_or(Look { kind: "MD".into(), ..Look::default() }),
        _ => Look { kind: "MD".into(), ..Look::default() },
    }
}

pub(super) fn told(s: State, o: blitz_core::Outcome, big: bool) -> Told {
    let today = s.app.clock.get().today();
    let project = o.project.as_ref().and_then(|id| s.app.with(|d| d.projects.get(id).map(|p| p.name.clone())));
    let when = o.day.map(|d| month_of(d, today));
    Told { from: [project, when].into_iter().flatten().collect::<Vec<_>>().join(", "), look: look_of_result(s, &o), id: o.id, text: o.text, cv: o.cv, big }
}

#[component]
pub fn MainPage() -> impl IntoView {
    let s = State::here();
    let phone = s.phone;
    let (room, pad, gap, main_w) = if phone { ("56px 0 0", "20px 14px 88px", "28px", "100%") } else { ("0", "26px 30px 40px", "34px 32px", "600px") };
    view! {
        <section data-scroll aria-label=t!("Trang của bạn") style=format!("position: absolute; inset: {room}; overflow: auto")>
            <Hero />
            <div style=format!("padding: {pad}; display: flex; flex-wrap: wrap; align-items: flex-start; gap: {gap}")>
                <div style=format!("flex: 1 1 {main_w}; min-width: 0; display: flex; flex-direction: column; gap: {gap}")>
                    <Results />
                    <Memory />
                    <Projects />
                    <Gifts />
                    <DoneList />
                </div>
                <div style=format!("flex: 1 1 290px; min-width: 0; display: flex; flex-wrap: wrap; gap: {gap}")>
                    <Hobbies />
                </div>
            </div>
        </section>
    }
}

#[component]
fn Hero() -> impl IntoView {
    let s = State::here();
    let input = NodeRef::<html::Input>::new();
    crate::dom::focus_input(input);
    let editing = calc(move || s.me.with(Option::is_some));
    let title = calc(move || s.my_name());
    let intro = calc(move || match s.me.get() {
        Some((_, intro)) => intro,
        None => Some(s.app.with(|d| d.me().intro)).filter(|i| !i.is_empty()).unwrap_or_else(|| t!("Bấm bút chì để thêm một dòng giới thiệu").into()),
    });
    let mood = calc(move || match s.mood.get() {
        "idle" => "happy",
        mood => mood,
    });
    let done = s.app.memo(|d, _| d.completions.values().filter(|c| c.what == Did::Task).count().to_string());
    let projects = calc(move || s.app.with(|d| main_projects(d, &s.app.paths.get()).len()).to_string());
    let habits = s.app.memo(|d, _| d.live_habits().len().to_string());
    // Người mới chưa có XP thì chưa nói gì về Level.
    let level = s.app.memo(|d, _| Some(progress::level(d)).filter(|l| l.xp > 0));
    let level_name = calc(move || level.with(|l| l.as_ref().map(|l| format!("Level {}", l.level)).unwrap_or_default()));
    let level_text = calc(move || level.with(|l| l.as_ref().map(|l| t!("còn {} XP tới Level {}", l.need - l.into, l.level + 1)).unwrap_or_default()));
    let on_key = move |e: ev::KeyboardEvent| match e.key().as_str() {
        "Enter" if !typing(&e) => s.save_me(),
        "Escape" if !typing(&e) => {
            e.stop_propagation();
            s.me.set(None);
        }
        _ => {}
    };
    view! {
        <ProfileHero phone=s.phone title=title intro=intro mood=mood
            done=done done_text=t!("việc đã xong") projects=projects projects_text=t!("project") habits=habits habits_text=t!("habit đang giữ") level=level_name level_text=level_text
            editing=editing input_ref=input
            on_zet=move |_| s.react("wave")
            on_edit=move |_| s.edit_me()
            on_title=move |t| s.me.update(|m| if let Some(m) = m { m.0 = t })
            on_intro=move |t| s.me.update(|m| if let Some(m) = m { m.1 = t })
            on_key=on_key
            on_save=move |_| s.save_me()
        />
    }
}

/// Tên một phần của Main.
#[component]
pub(super) fn Head(text: &'static str) -> impl IntoView {
    let size = if State::here().phone { 23 } else { 25 };
    view! {
        <h2 style=format!("margin: 0; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; font-size: {size}px; line-height: 1.15")>
            {text}
        </h2>
    }
}

#[component]
fn Results() -> impl IntoView {
    let s = State::here();
    let phone = s.phone;
    let (row, cv_at, hs, cols, gap) = if phone {
        ("flex-wrap: wrap; justify-content: space-between; margin-bottom: -4px; column-gap: 10px", "order: 1; flex: 1 1 100%; margin-top: -5px", 23, 1, 12)
    } else {
        ("height: 29px; gap: 14px", "flex: 1", 25, 2, 14)
    };
    let all = s.app.memo(|d, _| results(d));
    let cv = calc(move || match all.with(|a| (a.len(), a.iter().filter(|o| o.cv).count())) {
        (0, _) => String::new(),
        (_, 0) => t!("Chưa chọn kết quả nào cho CV").into(),
        (_, n) => t!("{n} kết quả sẽ vào CV", n),
    });
    let more = calc(move || all.with(Vec::len) > FIRST);
    let more_text = calc(move || if s.all_results.get() { t!("Thu gọn").into() } else { t!("Xem cả {} kết quả", all.with(Vec::len)) });
    let none = calc(move || all.with(Vec::is_empty));
    let list = Memo::new(move |_| {
        let most = if s.all_results.get() { usize::MAX } else { FIRST };
        all.get().into_iter().take(most).enumerate().map(|(i, o)| told(s, o, i == 0)).collect::<Vec<_>>()
    });
    view! {
        <div style="display: flex; flex-direction: column; gap: 14px">
            <div style=format!("{row}; display: flex; align-items: center")>
                <h2 style=format!("margin: 0; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; font-size: {hs}px; line-height: 1.15; white-space: nowrap")>
                    {t!("Kết quả nổi bật")}
                </h2>
                <span aria-live="polite" style=format!("{cv_at}; min-width: 0; font-size: 15px; font-weight: 800; color: var(--green-2)")>
                    <span>{txt!(cv)}</span>
                </span>
                <Show when=yes!(more)>
                    <div style="flex: none; margin-right: -10px">
                        <Button label=more_text kind="plain" on_press=move |_| s.all_results.update(|a| *a = !*a) />
                    </div>
                </Show>
            </div>
            <Show when=yes!(none)>
                <div style="padding: 18px 22px; border: 3px dashed var(--line-2); border-radius: 22px; background: var(--paper); display: flex; align-items: center; gap: 18px; color: var(--ink-2); font-size: 16px; line-height: 1.45">
                    <Zet size=76.0 mood="idle" />
                    {t!("Làm xong một việc lớn trong Tasks, Zét sẽ hỏi kết quả và cất vào đây.")}
                </div>
            </Show>
            <div style=format!("display: grid; grid-template-columns: repeat({cols}, minmax(0, 1fr)); gap: {gap}px")>
                <Each list=list key=|_, r| r.id.clone() let:r>
                    <div style=move || if r.with(|r| r.big) { "grid-column: 1 / -1" } else { "grid-column: auto" }>
                        <OneResult r=r />
                    </div>
                </Each>
            </div>
        </div>
    }
}

#[component]
pub(super) fn OneResult(r: Signal<Told>) -> impl IntoView {
    let s = State::here();
    let area = NodeRef::<html::Textarea>::new();
    crate::dom::focus_area(area);
    let id = move || r.with_untracked(|r| r.id.clone());
    let editing = calc(move || s.result.with(|x| x.as_ref().is_some_and(|x| r.with(|r| r.id == x.0))));
    let text = calc(move || match s.result.get() {
        Some((id, text)) if r.with(|r| r.id == id) => text,
        _ => r.with(|r| r.text.clone()),
    });
    let on_key = move |e: ev::KeyboardEvent| {
        if matches!(e.key().as_str(), "Enter" | "Escape") && !typing(&e) {
            e.prevent_default();
            e.stop_propagation();
            s.save_result();
        }
    };
    let edit = move |_: ev::MouseEvent| {
        if let Some(o) = s.app.peek(|d| d.outcomes.get(&id()).cloned()) {
            s.edit_result(&o);
        }
    };
    // Nút bút chì vừa bấm cũng mất con trỏ khi ô chữ hiện ra, nên chỉ nghe ô chữ. Nghe ở thẻ ngoài vì lúc ô chữ bị
    // gỡ đi, hàm trao cho component đã bị dọn.
    let leave = move |e: ev::FocusEvent| {
        if near(&e, "textarea").is_some() {
            s.save_result();
        }
    };
    view! {
        <ResultCard phone=s.phone text=text from=sig!(r.from) big=sig!(r.big) cv=sig!(r.cv) look=sig!(r.look) editing=editing input_ref=area
            on_cv=move |_| s.toggle_cv(&id())
            on_edit=edit
            on_text=move |t: String| s.result.update(|x| if let Some(x) = x { x.1 = t.replace('\n', " ") })
            on_key={on_key}
            {..} on:focusout=leave style="height: 100%"
        />
    }
}

/// Khung mời thêm thứ đầu tiên.
#[component]
fn Invite(text: &'static str, button: &'static str, #[prop(into)] on_press: On) -> impl IntoView {
    view! {
        <div style="padding: 18px 22px; border: 3px dashed var(--line-2); border-radius: 22px; background: var(--paper); display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 12px 18px; color: var(--ink-2); font-size: 16px; line-height: 1.45">
            <span>{text}</span>
            <Button label=button icon="plus" kind="soft" on_press=on_press />
        </div>
    }
}

#[derive(Clone, PartialEq)]
struct Tile {
    id: Id,
    title: String,
    note: String,
    icon: String,
    hue: &'static str,
    cover: Vec<Look>,
}

#[component]
fn Projects() -> impl IntoView {
    let s = State::here();
    let phone = s.phone;
    let (cols, gap) = if phone { (2, 12) } else { (3, 14) };
    let list = Memo::new(move |_| {
        let all = s.app.with(|d| main_projects(d, &s.app.paths.get()));
        all.into_iter()
            .map(|p| Tile {
                note: p.closed.map_or_else(|| s.count_note(&p.id), |day| t!("Xong {}", month_of(day, s.app.clock.get().today()))),
                icon: if p.icon.is_empty() { "folder".into() } else { p.icon },
                hue: p.hue.as_str(),
                cover: s.cover_of(&Place::root(p.id.clone())),
                title: p.name,
                id: p.id,
            })
            .collect::<Vec<_>>()
    });
    let none = calc(move || list.with(Vec::is_empty));
    let hold = move |p: Signal<Tile>, e: ev::PointerEvent| {
        let id = p.with_untracked(|p| p.id.clone());
        s.hold(e, move |at| s.project_menu(&id, at));
    };
    let right = move |p: Signal<Tile>, e: ev::MouseEvent| {
        e.prevent_default();
        if !s.touch {
            s.project_menu(&p.with_untracked(|p| p.id.clone()), Anchor::mouse(&e));
        }
    };
    view! {
        <div style="display: flex; flex-direction: column; gap: 14px">
            <Head text="Project" />
            <Show when=yes!(none)>
                <Invite text=t!("Chọn một thư mục trên máy, file trong đó hiện ra ở đây.") button=t!("Thêm project") on_press=move |_| s.start_adding() />
            </Show>
            <div style=format!("display: grid; grid-template-columns: repeat({cols}, minmax(0, 1fr)); gap: {gap}px")>
                <Each list=list key=|_, p| p.id.clone() let:p>
                    <ProjectCard phone=phone title=sig!(p.title) note=sig!(p.note) icon=sig!(p.icon) hue=sig!(p.hue) cover=sig!(p.cover)
                        on_press=move |_| s.go_into(Area::Files, Some(Place::root(p.with_untracked(|p| p.id.clone()))))
                        {..} on:pointerdown=move |e| hold(p, e) on:contextmenu=move |e| right(p, e) />
                </Each>
            </div>
        </div>
    }
}

#[component]
fn Hobbies() -> impl IntoView {
    let s = State::here();
    let list = s.app.memo(|d, _| {
        let mut all: Vec<_> = d.hobbies.values().cloned().collect();
        all.sort_by(|a, b| a.order.total_cmp(&b.order));
        all
    });
    let input = NodeRef::<html::Input>::new();
    crate::dom::focus_input(input);
    let idle = calc(move || s.hobby.with(Option::is_none));
    let open = calc(move || s.hobby.with(Option::is_some));
    let text = calc(move || s.hobby.get().unwrap_or_default());
    let on_key = move |e: ev::KeyboardEvent| match e.key().as_str() {
        "Enter" if !typing(&e) => s.add_hobby(),
        "Escape" if !typing(&e) => {
            e.stop_propagation();
            s.hobby.set(None);
        }
        _ => {}
    };
    // Bấm ra ngoài là lưu chữ đã gõ. Muốn bỏ thì Esc.
    let on_blur = move |_: ev::FocusEvent| s.add_hobby();
    view! {
        <div style="flex: 1 1 290px; min-width: 0; display: flex; flex-direction: column; gap: 16px">
            <Head text=t!("Sở thích") />
            <div style="display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 14px 12px">
                <Each list=list key=|_, h| h.id.clone() let:h>
                    <HobbyTile label=sig!(h.name) icon=sig!(h.icon) hue=calc(move || h.with(|h| h.hue.as_str())) tilt=calc(move || list.with(|l| h.with(|h| TILTS[l.iter().position(|x| x.id == h.id).unwrap_or(0) % TILTS.len()])))
                        on_press=move |e: ev::MouseEvent| {
                            let (id, name) = h.with_untracked(|h| (h.id.clone(), h.name.clone()));
                            s.hobby_menu(id, name, Anchor::button(&e));
                        } />
                </Each>
                <Show when=yes!(idle)>
                    <button type="button" on:click=move |_| s.hobby.set(Some(String::new())) style="height: 86px; padding: 0; border: 3px dashed var(--line-2); border-radius: 18px; background: var(--paper); display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 5px; color: var(--ink-2); font: 800 14px/1.15 Nunito, sans-serif; cursor: pointer">
                        <Icon icon="plus" size=26.0 fill="none" stroke="var(--ink-2)" w=3.0 />
                        {t!("Thêm")}
                    </button>
                </Show>
            </div>
            <Show when=yes!(open)>
                <input aria-label=t!("Sở thích mới") placeholder=t!("Tên sở thích, rồi Enter") node_ref=input prop:value=txt!(text) on:input:target=move |e| s.hobby.set(Some(e.target().value())) on:keydown=on_key on:focusout=on_blur style="width: 100%; height: 46px; box-sizing: border-box; padding: 0 14px; border: 2px solid var(--line); border-bottom-width: 5px; border-radius: 14px; outline-color: var(--blue); background: var(--paper); color: var(--ink); font: 700 16px Nunito, sans-serif" />
            </Show>
        </div>
    }
}
