//! Bảng chi tiết của một việc: bên phải trên máy tính, cả trang trên điện thoại.
use super::pick::{Recent, recent, seat_id, seat_of};
use crate::prelude::*;
use blitz_core::wire::Go;
use blitz_core::{Outcome, Task, today};

/// Bao lâu thì chữ "Đã lưu" trở lại thành "Tự lưu".
const SAVED_MS: u64 = 1500;

/// Việc đang mở. Bị xóa ở máy khác thì bảng tự đóng.
fn opened(s: State) -> Memo<Option<Task>> {
    s.app.memo(move |d, _| s.sel.with(|id| id.as_ref().and_then(|id| d.tasks.get(id)).filter(|t| t.trashed.is_none()).cloned()))
}

#[component]
pub fn DetailPanel() -> impl IntoView {
    let s = State::here();
    let task = opened(s);
    let on = Memo::new(move |_| task.with(Option::is_some));
    let close = move |_: ev::MouseEvent| {
        s.sel.set(None);
        s.panel_pop.set(TaskPop::Shut);
    };
    if s.phone {
        // Nút Back đóng bảng chọn trước, rồi mới đóng cả trang.
        let back = move |e: ev::MouseEvent| if s.panel_pop.get_untracked() == TaskPop::Shut { close(e) } else { s.panel_pop.set(TaskPop::Shut) };
        return view! {
            <Show when=yes!(on)>
                <Page title=t!("Chi tiết") bare=true z=52.0 on_back=back>
                    <Body task=task on_close=On::from(close) />
                </Page>
            </Show>
        }
        .into_any();
    }
    let look = move || {
        let place = if super::fit::panel_covers(s) { "position: absolute; right: 0; top: 0; bottom: 0; z-index: 20; box-shadow: -8px 0 0 rgba(35, 40, 74, .06)" } else { "position: relative" };
        format!("{place}; flex: none; width: {}px; animation: bz-slide .24s ease", super::fit::PANEL)
    };
    view! {
        <Show when=yes!(on)>
            <div style=look>
                <Body task=task on_close=On::from(close) />
            </div>
        </Show>
    }
    .into_any()
}

/// Một file, board hay link trong mô tả vừa được bấm mở.
fn open_link(s: State, link: DocLink) {
    let say = t!("Không mở được “{}”", link.label);
    if let Some((project, path)) = link.target.strip_prefix("file:").and_then(|t| t.split_once('/')) {
        let (project, path) = (project.to_owned(), path.to_owned());
        spawn_local(async move {
            if let Err(e) = api::open_file(&project, &path).await {
                s.app.say(e.0);
            }
        });
        return;
    }
    if let Some(id) = link.target.strip_prefix("board:") {
        if s.app.peek(|d| d.boards.get(id).is_some_and(|b| b.trashed.is_none())) {
            s.app.go.set(Some(Go::Board { id: id.into(), show: Id::new() }));
        } else {
            s.app.say(say);
        }
        return;
    }
    if let Some(id) = link.target.strip_prefix("media:") {
        open_kept(s.app, id);
        return;
    }
    let url = link.target;
    if url.is_empty() || window().open_with_url_and_target(&url, "_blank").is_err() {
        s.app.say(say);
    }
}

#[component]
fn Body(task: Memo<Option<Task>>, on_close: On) -> impl IntoView {
    let s = State::here();
    let app = s.app;
    let task = calc(move || task.get().unwrap_or_default());
    let today = calc(move || app.clock.get().today());
    let sit = move |t: &Task, d: &Data| Seat { folder: d.folder_of(t).map(str::to_owned), section: d.section_of(t).map(str::to_owned) };
    let place = app.memo(move |d, _| task.with(|t| d.place_name(t)));
    let place_id = app.memo(move |d, _| task.with(|t| seat_id(&sit(t, d))));
    let open_pop = move |p: TaskPop| s.panel_pop.get() == p;
    let folders = app.memo(move |d, _| if open_pop(TaskPop::Place) { places(d) } else { vec![] });
    let tags = app.memo(|d, _| d.live_tags().into_iter().cloned().collect::<Vec<_>>());
    let result = app.memo(move |d, _| {
        task.with(|t| {
            let text = outcome_of(d, &t.id).map(|o| o.text.clone());
            let asks = t.is_done() && t.effort.is_big();
            text.or_else(|| asks.then(String::new))
        })
    });
    let subs = app.memo(move |d, clock| task.with(|t| subs_of(d, clock, &t.id)));
    let clips = move || matches!(s.panel_pop.get(), TaskPop::Pic | TaskPop::File | TaskPop::Board);
    let now = app.memo(move |d, _| if clips() { recent(d) } else { Recent::default() });

    let said = move || {
        s.saved.set(true);
        s.later("saved", SAVED_MS, move || s.saved.set(false));
    };
    let on_edit = move |(id, edits): (Id, Vec<Edit>)| {
        said();
        s.ask_if_cold(Action::Edit { ids: vec![id], edits }, |_| String::new());
    };
    let on_result = move |(id, text): (Id, String)| {
        said();
        app.send(write_result(s, &id, text));
    };
    let on_place = move |(id, to): (Id, String)| {
        s.panel_pop.set(TaskPop::Shut);
        s.move_to(&id, app.peek(|d| seat_of(d, &to)));
    };
    let mine = move || task.with_untracked(|t| t.id.clone());
    let on_tag_make = move |tag: Tag| {
        let id = mine();
        let order = tags.with_untracked(|all| all.last().map_or(0.0, |g| g.order + 1.0));
        spawn_local(async move {
            match app.act(Action::Save(vec![Tag { order, ..tag }.into()])).await {
                Ok(reply) => {
                    let mut all = s.task(&id).map(|t| t.tags).unwrap_or_default();
                    all.extend(reply.made);
                    on_edit((id, vec![Edit::Tags(all)]));
                }
                Err(e) => app.say(e.0),
            }
        });
    };
    let on_tag_drop = move |id: Id| {
        let Some((name, n)) = app.peek(|d| {
            let n = d.open_tasks().filter(|t| t.tags.contains(&id)).count();
            d.tags.get(&id).map(|g| (g.name.clone(), n))
        }) else {
            return;
        };
        let rest = if n > 0 { t!(", {n} việc vẫn còn", n) } else { String::new() };
        app.send_undoable(Action::Remove { items: vec![(Kind::Tag, id)] }, move |_| t!("Đã xóa tag “{name}”{rest}", name, rest));
    };
    let on_files = move |(files, put): (Vec<web_sys::File>, On<Vec<Attach>>)| {
        let id = mine();
        clip_to_task(app, id.clone(), files, move || task.try_with_untracked(|t| t.id == id) == Some(true), put);
    };
    // TaskPanel tự hỏi về Deadline ngay trong bảng, nên ở đây cất luôn, không hỏi lại.
    // Bảng chọn đóng thì nút đang giữ con trỏ biến mất theo. Đưa con trỏ về màn để Esc lần nữa đóng được bảng chi tiết.
    let on_pop = move |p| {
        s.panel_pop.set(p);
        s.stay();
    };
    view! {
        <TaskPanel attr:style="height: 100%" task=task today=today place=place place_id=place_id places=folders tags=tags result=result
            pics=sig!(now.pics) files=sig!(now.files) boards=sig!(now.boards)
            saved=calc(move || if s.saved.get() { t!("Đã lưu") } else { t!("Tự lưu") }.to_owned())
            pop=s.panel_pop on_pop=on_pop phone=s.phone full=true
            fresh=calc(move || s.fresh.with(|f| f.as_ref().is_some_and(|f| task.with(|t| t.id == *f))))
            on_form=move |(id, form): (Id, blitz_core::Form)| s.turn(&id, form)
            on_edit=on_edit on_result=on_result on_place=on_place subs=subs on_sub_delete=move |id: Id| s.trash(&id)
            on_toggle=move |_| s.toggle(&mine()) on_delete=move |_| s.trash(&mine()) on_close=on_close
            on_tag_make=on_tag_make on_tag_save=move |tag: Tag| app.send(Action::Save(vec![tag.into()])) on_tag_drop=on_tag_drop
            on_open_file=move |link| open_link(s, link) on_files=on_files
            on_later=move |id: Id| s.shelve(&id, true) on_drop=move |id: Id| s.shelve(&id, false) on_reopen=move |id: Id| s.reopen(&id) />
    }
}

/// Result của một việc đã xong.
pub fn outcome_of<'a>(d: &'a Data, task: &str) -> Option<&'a Outcome> {
    let done = today::completion_id(task);
    d.outcomes.values().find(|o| o.trashed.is_none() && o.completion.as_ref() == Some(&done))
}

/// Ghi hoặc sửa Result ngay trong bảng chi tiết. Xóa hết chữ là bỏ Result.
fn write_result(s: State, task: &str, text: String) -> Action {
    let old = s.app.peek(|d| outcome_of(d, task).cloned());
    match old {
        Some(o) if text.trim().is_empty() => Action::Trash { kind: Kind::Outcome, id: o.id },
        Some(o) => Action::Save(vec![Outcome { text, ..o }.into()]),
        None => {
            let completion = today::completion_id(task);
            let day = s.app.peek(|d| d.completions.get(&completion).map(|c| c.day));
            Action::Save(vec![Outcome { completion: Some(completion), text, question: t!("Kết quả là gì?").into(), cv: true, day, ..Outcome::default() }.into()])
        }
    }
}
