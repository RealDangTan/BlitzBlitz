//! Khung sửa Task của thẻ đang mở, đủ mọi thuộc tính như ở màn Tasks.

use super::bench::{Bench, all_boards};
use super::keys::detail_task;
use crate::prelude::*;
use ::parts::{Attach, DocLink, PlaceFolder, PlaceSection, TaskPanel, TaskPop, clip_to_task, open_kept, subs_of, turned_text};
use blitz_core::act::Edit;
use blitz_core::note::{LineKind, parse};
use blitz_core::{Form, INBOX, Outcome, Tag, today};
use kit::bridge::api;
use std::cmp::Reverse;

/// Mọi nơi để được việc: Inbox rồi tới các Task folder, kèm Section bên trong.
fn places(d: &Data) -> Vec<PlaceFolder> {
    let of = |id: Option<&str>, title: &str, icon: &str, hue| PlaceFolder {
        id: id.unwrap_or(INBOX).into(),
        title: title.into(),
        icon: icon.into(),
        hue,
        sections: d.sections_of(id).into_iter().map(|s| PlaceSection { id: s.id.clone(), title: s.name.clone(), hue: s.hue }).collect(),
    };
    let inbox = of(None, "Inbox", "inbox", Hue::Sky);
    std::iter::once(inbox).chain(d.live_folders().into_iter().map(|f| of(Some(&f.id), &f.name, f.icon(), f.hue))).collect()
}

/// Nơi mà `PlaceMenu` vừa chọn: id của một Section, của một thư mục, hoặc Inbox.
fn seat(d: &Data, id: &str) -> Edit {
    match d.sections.get(id) {
        Some(sec) => Edit::Place { folder: sec.folder.clone(), section: Some(sec.id.clone()) },
        None => Edit::Place { folder: (id != INBOX).then(|| id.to_owned()), section: None },
    }
}

/// Ảnh, file và board mới dùng gần đây, để gắn lại vào mô tả.
#[derive(Clone, Debug, Default, PartialEq)]
struct Recent {
    pics: Vec<Attach>,
    files: Vec<Attach>,
    boards: Vec<Attach>,
}

fn recent(d: &Data) -> Recent {
    let mut out = Recent::default();
    let mut tasks: Vec<_> = d.live_tasks().filter(|t| t.note.contains("](") || t.note.contains("[[")).collect();
    tasks.sort_by_key(|t| Reverse(t.touched_at.or(t.created)));
    let add = |list: &mut Vec<Attach>, most: usize, a: Attach| {
        if list.len() < most && !list.iter().any(|x| x.src == a.src && x.label == a.label) {
            list.push(a);
        }
    };
    for line in tasks.into_iter().flat_map(|t| parse(&t.note)) {
        match line.kind {
            LineKind::Image { src } => add(&mut out.pics, 6, Attach { label: line.body, kind: "JPG".into(), src }),
            LineKind::File { label, target } if label != "BOARD" => add(&mut out.files, 4, Attach { label: line.body, kind: label, src: target }),
            _ => {}
        }
    }
    let mut boards: Vec<&Board> = all_boards(d).into_iter().filter(|x| !x.name.is_empty()).collect();
    boards.sort_by_key(|x| Reverse(x.touched_at.or(x.created)));
    out.boards = boards.into_iter().take(6).map(|x| Attach { label: x.name.clone(), kind: "BOARD".into(), src: format!("board:{}", x.id) }).collect();
    out
}

/// Result của một việc đã xong.
fn outcome<'a>(d: &'a Data, task: &str) -> Option<&'a Outcome> {
    let done = today::completion_id(task);
    d.outcomes.values().find(|o| o.trashed.is_none() && o.completion.as_ref() == Some(&done))
}

fn write_result(b: Bench, task: &str, text: String) -> Action {
    match b.app.peek(|d| outcome(d, task).cloned()) {
        Some(o) if text.trim().is_empty() => Action::Trash { kind: Kind::Outcome, id: o.id },
        Some(o) => Action::Save(vec![Outcome { text, ..o }.into()]),
        None => {
            let completion = today::completion_id(task);
            let day = b.app.peek(|d| d.completions.get(&completion).map(|c| c.day));
            Action::Save(vec![Outcome { completion: Some(completion), text, question: t!("Kết quả là gì?").into(), cv: true, day, ..Outcome::default() }.into()])
        }
    }
}

/// Mở file, board hay link nằm trong mô tả.
fn open_link(b: Bench, link: DocLink) {
    if let Some(id) = link.target.strip_prefix("board:") {
        if b.app.peek(|d| d.boards.get(id).is_some_and(|x| x.trashed.is_none())) {
            b.go(id);
        } else {
            b.app.say(t!("Không mở được “{}”", link.label));
        }
        return;
    }
    if let Some((project, path)) = link.target.strip_prefix("file:").and_then(|t| t.split_once('/')) {
        let (project, path) = (project.to_owned(), path.to_owned());
        spawn_local(async move {
            if let Err(e) = api::open_file(&project, &path).await {
                b.app.say(e.0);
            }
        });
        return;
    }
    if let Some(id) = link.target.strip_prefix("media:") {
        open_kept(b.app, id);
        return;
    }
    let url = link.target;
    if url.is_empty() || window().open_with_url_and_target(&url, "_blank").is_err() {
        b.app.say(t!("Không mở được “{}”", link.label));
    }
}

#[component]
pub fn TaskDetail() -> impl IntoView {
    let b = Bench::here();
    let app = b.app;
    // Bảng sắp đóng thì giữ Task cuối, để nó không nháy trống.
    let task = Memo::new(move |old: Option<&Task>| {
        let now = detail_task(b).and_then(|id| app.with(|d| d.tasks.get(&id).cloned()));
        now.or_else(|| old.cloned()).unwrap_or_default()
    });
    // Mở Task mà chưa chọn gì trên board thì chọn luôn thẻ của nó.
    Effect::new(move |_| {
        let id = task.with(|t| t.id.clone());
        if b.picked.with_untracked(Vec::is_empty) {
            let card = untrack(|| b.card_of(&id)).map(|t| t.id.clone());
            b.picked.set(card.into_iter().collect());
        }
    });
    let today = calc(move || app.clock.get().today());
    let place = app.memo(move |d, _| task.with(|t| d.place_name(t)));
    let place_id = app.memo(move |d, _| task.with(|t| d.section_of(t).or(d.folder_of(t)).unwrap_or(INBOX).to_owned()));
    let folders = app.memo(move |d, _| if b.pop.get() == TaskPop::Place { places(d) } else { vec![] });
    let tags = app.memo(|d, _| d.live_tags().into_iter().cloned().collect::<Vec<_>>());
    let result = app.memo(move |d, _| {
        task.with(|t| {
            let asks = t.is_done() && t.effort.is_big();
            outcome(d, &t.id).map(|o| o.text.clone()).or_else(|| asks.then(String::new))
        })
    });
    let subs = app.memo(move |d, clock| task.with(|t| subs_of(d, clock, &t.id)));
    let clips = move || matches!(b.pop.get(), TaskPop::Pic | TaskPop::File | TaskPop::Board);
    let now = app.memo(move |d, _| if clips() { recent(d) } else { Recent::default() });
    let said = move || {
        b.task_saved.set(true);
        b.later("task-saved", 1500, move || b.task_saved.set(false));
    };
    let mine = move || task.with_untracked(|t| t.id.clone());
    let on_edit = move |(id, edits): (Id, Vec<Edit>)| {
        said();
        app.send(Action::Edit { ids: vec![id], edits });
    };
    let on_place = move |(id, to): (Id, String)| {
        b.pop.set(TaskPop::Shut);
        on_edit((id, vec![app.peek(|d| seat(d, &to))]));
    };
    let on_result = move |(id, text): (Id, String)| {
        said();
        app.send(write_result(b, &id, text));
    };
    // Tick hay xóa thì thẻ trên board đổi theo, nên cả hai nằm trong lịch sử hoàn tác của board.
    let on_toggle = move |_: ev::MouseEvent| {
        let (id, done, place) = task.with_untracked(|t| (t.id.clone(), t.is_done(), place.get_untracked()));
        let action = if done { Action::Undone { id } } else { Action::Done { id, on: None } };
        b.act(action, move |b, reply| {
            if !done {
                let folder = place.split(", ").next().unwrap_or_default();
                b.say_undo(t!("Xong rồi, trong {folder} cũng đã tick", folder), reply);
            }
        });
    };
    let on_delete = move |_: ev::MouseEvent| {
        let (id, title) = task.with_untracked(|t| (t.id.clone(), t.title.clone()));
        b.close_side();
        b.let_go();
        b.act(Action::Trash { kind: Kind::Task, id }, move |b, reply| b.say_undo(t!("Đã xóa “{title}”", title), reply));
    };
    let on_form = move |(id, form): (Id, Form)| {
        let title = task.with_untracked(|t| t.title.clone());
        b.act(Action::Edit { ids: vec![id], edits: vec![Edit::Form(form)] }, move |b, reply| b.say_undo(turned_text(&title, form), reply));
    };
    // Để sau, Thôi và Lấy lại: Task đổi trạng thái, còn thẻ vẫn nằm trên board.
    let name = move |id: &str| app.peek(|d| d.tasks.get(id).map(|t| t.title.clone())).unwrap_or_default();
    let on_later = move |id: Id| {
        let title = name(&id);
        b.act(Action::Someday { ids: vec![id] }, move |b, reply| b.say_undo(t!("Đã để “{}” sang Để sau", title), reply));
    };
    let on_drop = move |id: Id| {
        let title = name(&id);
        b.act(Action::Drop { ids: vec![id] }, move |b, reply| b.say_undo(t!("Thôi không làm “{}”", title), reply));
    };
    let on_reopen = move |id: Id| {
        let (title, place) = (name(&id), place.get_untracked());
        b.act(Action::Reopen { id }, move |b, reply| b.say_undo(t!("“{}” đã về {place}", title, place), reply));
    };
    let on_sub_delete = move |id: Id| {
        let title = name(&id);
        b.act(Action::Trash { kind: Kind::Task, id }, move |b, reply| b.say_undo(t!("Đã xóa “{title}”", title), reply));
    };
    let on_tag_make = move |tag: Tag| {
        let id = mine();
        let order = tags.with_untracked(|all| all.last().map_or(0.0, |g| g.order + 1.0));
        spawn_local(async move {
            match app.act(Action::Save(vec![Tag { order, ..tag }.into()])).await {
                Ok(reply) => {
                    let mut all = app.peek(|d| d.tasks.get(&id).map(|t| t.tags.clone())).unwrap_or_default();
                    all.extend(reply.made);
                    on_edit((id, vec![Edit::Tags(all)]));
                }
                Err(e) => app.say(e.0),
            }
        });
    };
    let on_tag_drop = move |id: Id| {
        let name = app.peek(|d| d.tags.get(&id).map(|g| g.name.clone())).unwrap_or_default();
        app.send_undoable(Action::Remove { items: vec![(Kind::Tag, id)] }, move |_| t!("Đã xóa tag “{name}”", name));
    };
    let on_open = move |link: DocLink| open_link(b, link);
    let on_files = move |(files, put): (Vec<web_sys::File>, On<Vec<Attach>>)| {
        let id = mine();
        clip_to_task(app, id.clone(), files, move || task.try_with_untracked(|t| t.id == id) == Some(true), put);
    };
    view! {
        <TaskPanel task=task today=today place=place place_id=place_id places=folders tags=tags result=result
            pics=sig!(now.pics) files=sig!(now.files) boards=sig!(now.boards)
            saved=calc(move || if b.task_saved.get() { t!("Đã lưu") } else { t!("Tự lưu") }.to_owned())
            pop=b.pop on_pop=move |p| b.pop.set(p) phone=b.phone full=true head=if b.phone { 56.0 } else { 62.0 }
            on_edit=on_edit on_form=on_form on_result=on_result on_place=on_place on_toggle=on_toggle on_delete=on_delete on_close=move |_| b.close_side()
            subs=subs on_sub_delete=on_sub_delete on_later=on_later on_drop=on_drop on_reopen=on_reopen
            on_tag_make=on_tag_make on_tag_save=move |tag: Tag| app.send(Action::Save(vec![tag.into()])) on_tag_drop=on_tag_drop
            on_files=on_files on_open_file=move |link| on_open(link) {..} style="height: 100%" />
    }
}
