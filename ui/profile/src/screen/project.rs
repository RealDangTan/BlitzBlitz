//! Đầu trang của một Project: đang ở thư mục con nào, đã làm được gì, và bốn dòng ghi lại khi khép nó.
use super::results::{Told, told};
use crate::prelude::*;
use blitz_core::{Completion, Project, blocks};

const CARD: &str = "margin-bottom: 18px; box-sizing: border-box; background: var(--paper); border: 2px solid var(--line); border-bottom-width: 7px; border-radius: 24px";

/// Bốn dòng của một Project: nhãn, câu gợi ý, và ô của nó.
const LINES: [(&str, &str); 4] = [
    (vi!("Đã làm gì"), vi!("Mấy việc chính, app đã điền sẵn từ việc bạn làm xong")),
    (vi!("Kết quả"), vi!("Nó thay đổi được gì?")),
    (vi!("Chỗ khó"), vi!("Khó nhất là chỗ nào?")),
    (vi!("Làm cùng ai"), vi!("Một mình cũng được")),
];

fn slot(c: &mut Closing, i: usize) -> &mut String {
    match i {
        0 => &mut c.did,
        1 => &mut c.outcome,
        2 => &mut c.hard,
        _ => &mut c.with,
    }
}

/// Việc đã xong của một Project, mới nhất trước.
fn work_of(d: &blitz_core::Data, id: &str) -> Vec<Completion> {
    let mut all: Vec<Completion> = d.completions.values().filter(|c| c.what == blitz_core::model::Did::Task && c.project.as_ref().is_some_and(|p| p.id == id)).cloned().collect();
    all.sort_by_key(|c| std::cmp::Reverse(c.at));
    all
}

impl State {
    /// Mở bốn dòng ra để ghi. Dòng đầu điền sẵn từ việc đã xong, trừ khi người dùng đã viết rồi.
    pub fn start_closing(self, id: &str) {
        self.save_closing();
        let Some((p, work)) = self.app.peek(|d| Some((d.projects.get(id)?.clone(), work_of(d, id)))) else { return };
        let place = Place::root(id);
        self.turn(Way::Swap, Area::Files, &place.clone(), move || {
            self.go_place(place);
            let did = if p.did.is_empty() { did_text(&work, self.today()) } else { p.did };
            self.closing.set(Some(Closing { project: p.id, did, outcome: p.outcome, hard: p.hard, with: p.with }));
            self.told.set(false);
            if let Some(area) = self.main.get_untracked().and_then(|m| m.query_selector("[data-scroll]").ok().flatten()) {
                area.set_scroll_top(0);
            }
        });
    }

    /// Cất những dòng đang viết mà chưa khép Project.
    pub fn save_closing(self) {
        if let Some(save) = self.take_closing() {
            self.app.send(save);
        }
    }

    fn take_closing(self) -> Option<Action> {
        let c = self.closing.try_update(Option::take).flatten()?;
        let p = self.app.peek(|d| d.projects.get(&c.project).cloned())?;
        let clean = |s: &str| s.trim().to_owned();
        let new = Project { did: clean(&c.did), outcome: clean(&c.outcome), hard: clean(&c.hard), with: clean(&c.with), ..p.clone() };
        // Chỉ có dòng app tự điền thì chưa phải là người dùng đã viết.
        let own = new.did != did_text(&self.app.peek(|d| work_of(d, &p.id)), self.today());
        let wrote = own || new.outcome != p.outcome || new.hard != p.hard || new.with != p.with;
        (new != p && wrote).then(|| Action::Save(vec![new.into()]))
    }

    fn close_project(self) {
        let Some(c) = self.closing.get_untracked() else { return };
        let Some(p) = self.app.peek(|d| d.projects.get(&c.project).cloned()) else { return };
        self.closing.set(None);
        let clean = |s: &str| s.trim().to_owned();
        let new = Project { did: clean(&c.did), outcome: clean(&c.outcome), hard: clean(&c.hard), with: clean(&c.with), ..p };
        let (id, name) = (new.id.clone(), new.name.clone());
        let mut all = vec![Action::Save(vec![new.clone().into()])];
        // Đã khép rồi mà sửa lại bốn dòng thì giữ nguyên ngày khép cũ.
        if new.closed.is_none() {
            all.push(Action::CloseProject { id });
            self.react("jump");
        }
        self.told.set(true);
        let text = if new.closed.is_none() { t!("Xong {name}! Đã ghi lại vào Profile", name) } else { t!("Đã lưu {name}", name) };
        self.app.send_undoable(Action::Many(all), move |_| text);
    }

    pub fn reopen_project(self, id: &str) {
        let Some(p) = self.app.peek(|d| d.projects.get(id).cloned()) else { return };
        let text = t!("Đã mở lại {}", p.name);
        self.app.send_undoable(Action::Save(vec![Project { closed: None, ..p }.into()]), move |_| text);
    }
}

#[component]
pub fn ProjectHead() -> impl IntoView {
    let s = State::here();
    let phone = s.phone;
    let id = Memo::new(move |_| s.place.with(|p| p.project.clone()));
    let sub = calc(move || s.place.with(|p| p.sub.clone()));
    let project = Memo::new(move |_| s.project(&id.get()));
    let work = s.app.memo(move |d, _| work_of(d, &id.get()).len());
    let told_list = Memo::new(move |_| {
        let mine: Vec<_> = s.app.with(|d| blocks::results(d).into_iter().filter(|o| o.project == Some(id.get())).cloned().collect());
        mine.into_iter().map(|o| told(s, o)).collect::<Vec<Told>>()
    });
    let closed = calc(move || project.with(|p| p.as_ref().and_then(|p| p.closed)));
    let writing = calc(move || s.closing.with(|c| c.as_ref().is_some_and(|c| id.with(|id| *id == c.project))));
    // Project mới tinh thì chưa có gì để kể, lưới file đứng ngay trên cùng như bản vẽ.
    let on = calc(move || sub.with(String::is_empty) && !writing.get() && (closed.get().is_some() || work.get() > 0 || told_list.with(|t| !t.is_empty())));
    let crumbs = calc(move || !sub.with(String::is_empty));
    let sum = calc(move || {
        let today = s.app.clock.get().today();
        let parts = [
            closed.get().map(|d| t!("Xong {}", month_of(d, today))),
            Some(work.get()).filter(|n| *n > 0).map(|n| t!("{n} việc đã xong", n)),
            Some(told_list.with(Vec::len)).filter(|n| *n > 0).map(|n| t!("{n} kết quả", n)),
        ];
        parts.into_iter().flatten().collect::<Vec<_>>().join(", ")
    });
    let open = calc(move || s.told.get());
    let has_more = calc(move || told_list.with(|t| !t.is_empty()) || story(project.get()).iter().any(|l| !l.1.is_empty()));
    let can_close = calc(move || closed.get().is_none());
    let pid = move || id.get_untracked();
    let cols = if phone { 1 } else { 3 };
    let chevron = calc(move || if open.get() { "chevron-down" } else { "chevron-right" }.to_owned());
    let gap = if phone { 12 } else { 18 };
    view! {
        <Show when=yes!(crumbs)>
            <Crumbs />
        </Show>
        <Show when=yes!(on)>
            <div style=format!("margin-bottom: {gap}px; display: flex; flex-direction: column; gap: {gap}px")>
                <div style="min-height: 46px; display: flex; flex-wrap: wrap; align-items: center; gap: 8px 12px">
                    <Show when=yes!(has_more)>
                        <button type="button" aria-expanded=move || open.get().to_string() on:click=move |_| s.told.update(|t| *t = !*t) style="min-height: 44px; padding: 0 8px; margin-left: -8px; border: 0; border-radius: 12px; background: transparent; display: flex; align-items: center; gap: 8px; color: var(--ink); font: 800 16px/1.3 Nunito, sans-serif; text-align: left; cursor: pointer">
                            <Icon icon=chevron size=18.0 fill="none" stroke="var(--ink-3)" w=3.0 />
                            <span>{txt!(sum)}</span>
                        </button>
                    </Show>
                    <Show when=move || !has_more.get()>
                        <span style="font-size: 16px; font-weight: 800; color: var(--ink-2)">{txt!(sum)}</span>
                    </Show>
                    <span style="flex: 1" />
                    <Show when=yes!(can_close)>
                        <Button label=t!("Xong project") kind="soft" icon="check" on_press=move |_| s.start_closing(&pid()) />
                    </Show>
                </div>
                <Show when=move || open.get() && has_more.get()>
                    <Story project=project />
                    <div style=format!("display: grid; grid-template-columns: repeat({cols}, minmax(0, 1fr)); gap: {gap}px")>
                        <Each list=told_list key=|_, r| r.id.clone() let:r>
                            <ResultCard big=false text=sig!(r.text) from=sig!(r.from) cv=sig!(r.cv) look=sig!(r.look) on_press=move |_| s.open_result(r.with_untracked(|r| r.id.clone())) />
                        </Each>
                    </div>
                </Show>
            </div>
        </Show>
        <Show when=yes!(writing)>
            <ClosingForm />
        </Show>
    }
}

/// Đang ở thư mục con nào, bấm để ra ngoài.
#[component]
fn Crumbs() -> impl IntoView {
    let s = State::here();
    let list = Memo::new(move |_| {
        let place = s.place.get();
        let name = s.project(&place.project).map(|p| p.name).unwrap_or_default();
        let mut all = vec![(name, String::new())];
        let mut path = String::new();
        for part in place.sub.split('/') {
            path = if path.is_empty() { part.to_owned() } else { format!("{path}/{part}") };
            all.push((part.to_owned(), path.clone()));
        }
        all
    });
    let last = calc(move || list.with(|l| l.last().map(|l| l.1.clone()).unwrap_or_default()));
    view! {
        <nav aria-label=t!("Đang ở") style="min-height: 44px; margin-bottom: 10px; display: flex; flex-wrap: wrap; align-items: center; gap: 2px">
            <Each list=list key=|_, c| c.1.clone() let:c>
                {
                    let now = calc(move || c.with(|c| last.with(|l| *l == c.1)));
                    let color = calc(move || if now.get() { "var(--ink)" } else { "var(--ink-2)" });
                    let first = c.with_untracked(|c| c.1.is_empty());
                    let go = move |_: ev::MouseEvent| {
                        let project = s.place.with_untracked(|p| p.project.clone());
                        s.go_place(Place { project, sub: c.with_untracked(|c| c.1.clone()) });
                    };
                    view! {
                        <span style="display: flex; align-items: center; gap: 2px">
                            {(!first).then(|| view! { <Icon icon="chevron-right" size=16.0 fill="none" stroke="var(--ink-3)" w=3.0 /> })}
                            <button type="button" aria-current=move || now.get().then_some("page") on:click=go style=css!("min-height: 44px; padding: 0 8px; border: 0; border-radius: 12px; background: transparent; color: {}; font: 800 16px/1.3 Nunito, sans-serif; cursor: pointer", color)>
                                {move || c.with(|c| c.0.clone())}
                            </button>
                        </span>
                    }
                }
            </Each>
        </nav>
    }
}

fn story(p: Option<Project>) -> [(&'static str, String); 4] {
    let p = p.unwrap_or_default();
    let texts = [p.did, p.outcome, p.hard, p.with];
    let mut n = 0;
    texts.map(|t| {
        n += 1;
        (t!(LINES[n - 1].0), t)
    })
}

/// Bốn dòng đã ghi, chỉ những dòng có chữ.
#[component]
fn Story(#[prop(into)] project: Signal<Option<Project>>) -> impl IntoView {
    let s = State::here();
    let rows = Memo::new(move |_| story(project.get()).into_iter().filter(|r| !r.1.is_empty()).collect::<Vec<_>>());
    let on = calc(move || rows.with(|r| !r.is_empty()));
    let edit = move |_: ev::MouseEvent| s.start_closing(&project.with_untracked(|p| p.as_ref().map(|p| p.id.clone()).unwrap_or_default()));
    view! {
        <Show when=yes!(on)>
            <div style=format!("{}; padding: 16px 20px 18px; display: flex; align-items: flex-start; gap: 12px", CARD.replace("18px;", "0;"))>
                <dl style="flex: 1; min-width: 0; margin: 0; display: flex; flex-direction: column; gap: 12px">
                    <Each list=rows key=|_, r| r.0 let:r>
                        <div>
                            <dt style="font-size: 14px; font-weight: 800; color: var(--ink-2)">{move || r.with(|r| r.0)}</dt>
                            <dd style="margin: 2px 0 0; font-size: 16px; line-height: 1.5; white-space: pre-line; overflow-wrap: anywhere">{move || r.with(|r| r.1.clone())}</dd>
                        </div>
                    </Each>
                </dl>
                <IconButton icon="pencil" label=t!("Sửa bốn dòng này") kind="plain" size=44.0 glyph=20.0 on_press=edit />
            </div>
        </Show>
    }
}

/// Khép Project: bốn dòng, dòng nào cũng bỏ trống được, và lưu dở rồi viết tiếp sau.
#[component]
fn ClosingForm() -> impl IntoView {
    let s = State::here();
    let name = calc(move || s.closing.with(|c| c.as_ref().and_then(|c| s.app.with(|d| d.projects.get(&c.project).map(|p| (p.name.clone(), p.closed.is_some()))))).unwrap_or_default());
    let head = calc(move || name.with(|(n, closed)| if *closed { t!("Ghi lại {n}", n) } else { t!("Khép {n}", n) }));
    let done = calc(move || if name.with(|n| n.1) { t!("Lưu") } else { t!("Xong project") }.to_owned());
    let later = move |_: ev::MouseEvent| {
        let save = s.take_closing();
        if let Some(save) = save {
            s.app.send_undoable(save, |_| t!("Đã lưu, viết tiếp lúc nào cũng được").into());
        }
    };
    let line = move |i: usize| {
        let (label, hint) = (t!(LINES[i].0), t!(LINES[i].1));
        let text = move || s.closing.with(|c| c.clone().map(|mut c| std::mem::take(slot(&mut c, i))).unwrap_or_default());
        let typed = move |t: String| s.closing.update(|c| if let Some(c) = c { *slot(c, i) = t });
        view! {
            <label data-caption style="display: flex; flex-direction: column; gap: 5px; font-size: 15px; font-weight: 800; color: var(--ink-2)">
                {label}
                <textarea rows=if i == 0 { "3" } else { "1" } placeholder=hint prop:value=text on:input:target=move |e| typed(e.target().value()) style="width: 100%; min-height: 46px; box-sizing: border-box; padding: 9px 14px; border: 2px solid var(--line); border-bottom-width: 5px; border-radius: 14px; outline-color: var(--blue); background: var(--paper); color: var(--ink); font: 700 16px/1.5 Nunito, sans-serif; resize: none; field-sizing: content" />
            </label>
        }
    };
    view! {
        <section aria-label=at!(head) style=format!("{CARD}; padding: 18px 22px 20px; display: flex; flex-direction: column; gap: 14px")>
            <div style="display: flex; align-items: center; gap: 12px">
                <Zet size=62.0 hands=true mood="idle" />
                <div style="flex: 1; min-width: 0">
                    <h2 style="margin: 0; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; font-size: 22px; line-height: 1.2">{txt!(head)}</h2>
                    <div style="font-size: 15px; line-height: 1.45; color: var(--ink-2)">{t!("Bốn dòng để sau này còn nhớ. Dòng nào cũng bỏ trống được.")}</div>
                </div>
            </div>
            {(0..LINES.len()).map(line).collect_view()}
            <div style="display: flex; flex-wrap: wrap; justify-content: flex-end; gap: 8px">
                <Button label=t!("Để sau" @ "nút") kind="plain" on_press=later />
                <Button label=done icon="check" on_press=move |_| s.close_project() />
            </div>
        </section>
    }
}
