//! Trang Kết quả nổi bật: mọi kết quả đã ghi, câu chuyện phía sau từng cái, và cái nào đứng trên Main hay trong CV.
use crate::prelude::*;
use blitz_core::act::MainEdit;
use blitz_core::id::Ctx;
use blitz_core::wire::Oops;
use blitz_core::{Outcome, blocks, note};
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;

/// Bảng chọn ảnh cho một Result bày từng này ảnh có sẵn, cùng ô chọn từ máy là vừa hai hàng.
const PICS: usize = 7;

/// Một Result, sẵn để vẽ thành thẻ.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Told {
    pub id: Id,
    pub text: String,
    pub from: String,
    pub cv: bool,
    pub look: Look,
}

/// Hình của một Result: ảnh người dùng chọn, không có thì ảnh đầu tiên trong mô tả của việc đó, không có thì ảnh bìa của Project.
fn look_of_result(s: State, o: &Outcome) -> Look {
    if !o.photo.is_empty() {
        return look_at(&o.photo);
    }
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

pub(super) fn told(s: State, o: Outcome) -> Told {
    let today = s.app.clock.get().today();
    let project = o.project.as_ref().and_then(|id| s.app.with(|d| d.projects.get(id).map(|p| p.name.clone())));
    let when = o.day.map(|d| month_of(d, today));
    Told { from: [project, when].into_iter().flatten().collect::<Vec<_>>().join(", "), look: look_of_result(s, &o), id: o.id, text: o.text, cv: o.cv }
}

/// Bốn dòng chữ của một Result.
fn words(o: &Outcome) -> [&String; 4] {
    [&o.text, &o.did, &o.hard, &o.with]
}

/// Bản ghi `base` với chữ và ảnh của `typed`.
fn with_words(base: Outcome, typed: &Outcome) -> Outcome {
    let [text, did, hard, with] = words(typed).map(String::clone);
    Outcome { text, did, hard, with, photo: typed.photo.clone(), ..base }
}

impl State {
    fn saved_result(self, id: &str) -> Option<Outcome> {
        self.app.peek(|d| d.outcomes.get(id).filter(|o| o.trashed.is_none()).cloned())
    }

    /// Mở một Result: ở bên phải danh sách, hoặc thành trang riêng trên điện thoại.
    pub(super) fn open_result(self, id: Id) {
        if self.skip.get_value() {
            return;
        }
        if self.view.get_untracked() == Area::Results {
            self.close_result();
        } else {
            self.go_into(Area::Results, None);
        }
        self.result.set(Some(id));
    }

    /// Một Result trống, sẵn con trỏ để gõ. Chưa viết gì thì chưa được lưu.
    pub(super) fn add_result(self) {
        let now = self.app.now();
        let id = Ctx::new(now, (js_sys::Math::random() * u64::MAX as f64) as u64).id();
        self.open_result(id.clone());
        self.typed.set(Some(Outcome { id, created: Some(now.now), day: Some(now.today()), cv: true, ..Outcome::default() }));
        self.result_tab.set(0);
        self.later("write", 60, move || {
            let area = self.root.get_untracked().and_then(|r| r.query_selector("[data-result] textarea").ok().flatten());
            if let Some(area) = area.and_then(|a| a.dyn_into::<web_sys::HtmlElement>().ok()) {
                crate::dom::focus(&area);
            }
        });
    }

    /// Cất chữ đang gõ rồi đóng Result đang mở. Result mới mà chưa viết gì thì thôi.
    pub(super) fn close_result(self) {
        self.save_typed();
        self.result.set(None);
        let empty = self.typed.with_untracked(|t| t.as_ref().is_some_and(|t| words(t).iter().all(|w| w.trim().is_empty()) && self.saved_result(&t.id).is_none()));
        if empty {
            self.typed.set(None);
        }
    }

    fn save_typed(self) {
        let work = self.keep_typed();
        spawn_local(async move {
            if let Err(e) = work.await {
                self.app.say(e.0);
            }
        });
    }

    /// Ghi chữ đang gõ. Chữ còn nằm ở `typed` cho tới khi ghi xong, nên ô không nháy về chữ cũ. Xóa hết câu chính thì giữ
    /// câu cũ; muốn bỏ hẳn thì có nút riêng.
    fn keep_typed(self) -> impl Future<Output = Result<(), Oops>> {
        let typed = self.typed.get_untracked();
        async move {
            let Some(typed) = typed else { return Ok(()) };
            let old = self.saved_result(&typed.id);
            // Vừa bị xóa thì chữ đang gõ không được làm nó sống lại.
            let gone = old.is_none() && self.app.peek(|d| d.outcomes.contains_key(&typed.id));
            let mut new = with_words(old.clone().unwrap_or_else(|| typed.clone()), &typed);
            for w in [&mut new.text, &mut new.did, &mut new.hard, &mut new.with] {
                *w = w.trim().to_owned();
            }
            match &old {
                Some(old) if new.text.is_empty() => new.text = old.text.clone(),
                None if !gone && words(&new).iter().all(|w| w.is_empty()) => return Ok(()),
                _ => {}
            }
            if !gone && old.as_ref() != Some(&new) {
                self.app.act(Action::Save(vec![new.into()])).await?;
            }
            // Trong lúc chờ mà người dùng gõ tiếp thì chữ mới hơn còn đợi lần ghi sau.
            if self.typed.with_untracked(|t| t.as_ref() == Some(&typed)) {
                self.typed.set(None);
            }
            Ok(())
        }
    }

    /// Đổi ảnh của một Result. Cái đang gõ dở thì ảnh đi cùng chữ, nên Result mới được chọn ảnh trước khi viết câu nào.
    fn put_photo(self, id: &str, photo: String) {
        if let Some(typed) = self.typed.get_untracked().filter(|t| t.id == id) {
            self.typed.set(Some(Outcome { photo, ..typed }));
            self.save_typed();
        } else if let Some(o) = self.saved_result(id) {
            self.app.send(Action::Save(vec![Outcome { photo, ..o }.into()]));
        }
    }

    fn upload_photo(self, id: Id, file: web_sys::File) {
        spawn_local(async move {
            match api::media_add(&file, &file.name()).await {
                Ok(media) => self.put_photo(&id, format!("media:{media}")),
                Err(e) => self.app.say(e.0),
            }
        });
    }

    /// Ảnh lấy từ một Project thì cất một bản vào app. File gốc chỉ có trên máy này, còn kết quả thì máy nào cũng xem được.
    fn take_photo(self, id: Id, src: String) {
        spawn_local(async move {
            let photo = match src.strip_prefix("file:") {
                Some(path) => copy_in(path).await.map_or(src.clone(), |media| format!("media:{media}")),
                None => src,
            };
            self.put_photo(&id, photo);
        });
    }

    /// Đổi một điều về Result này, sau khi chữ đang gõ đã được ghi.
    fn change_result(self, id: Id, change: impl FnOnce(Outcome) -> Action + 'static) {
        let typed = self.keep_typed();
        spawn_local(async move {
            let done = async {
                typed.await?;
                match self.saved_result(&id) {
                    Some(o) => self.app.act(change(o)).await.map(|_| ()),
                    None => Err(Oops(t!("Viết một câu trước đã nhé").into())),
                }
            };
            if let Err(e) = done.await {
                self.app.say(e.0);
            }
        });
    }

    fn drop_result(self, id: Id) {
        self.result.set(None);
        self.typed.set(None);
        if self.saved_result(&id).is_some() {
            self.app.send_undoable(Action::Trash { kind: Kind::Outcome, id }, |_| t!("Đã xóa kết quả").into());
        }
    }
}

/// Chép một ảnh trong Linked folder vào kho của app. `path` là `<project>/<đường dẫn>`.
async fn copy_in(path: &str) -> Option<Id> {
    let reply = JsFuture::from(window().fetch_with_str(&bridge::url(&format!("file/{path}")))).await.ok()?;
    let reply: web_sys::Response = reply.unchecked_into();
    // Ảnh quá to thì chỉ về từng khúc (206), không ghép ở đây: cứ dùng ảnh gốc tại chỗ.
    if reply.status() != 200 {
        return None;
    }
    let body = JsFuture::from(reply.blob().ok()?).await.ok()?;
    api::media_add(&body.unchecked_into::<web_sys::Blob>(), last_of(path)).await.ok()
}

/// Result đang xem, với chữ đang gõ dở. Trên máy tính, chưa chọn cái nào thì là cái đầu danh sách.
fn shown(s: State, first: Memo<Option<Id>>) -> Memo<Option<Outcome>> {
    Memo::new(move |_| {
        let id = s.result.get().or_else(|| if s.phone { None } else { first.get() })?;
        let saved = s.app.with(|d| d.outcomes.get(&id).filter(|o| o.trashed.is_none()).cloned());
        match s.typed.get().filter(|t| t.id == id) {
            Some(typed) => Some(with_words(saved.unwrap_or_else(|| typed.clone()), &typed)),
            None => saved,
        }
    })
}

#[component]
pub(super) fn ResultsPage() -> impl IntoView {
    let s = State::here();
    let phone = s.phone;
    let on_main = s.app.memo(|d, _| blocks::on_main(d).into_iter().map(|o| o.id.clone()).collect::<Vec<_>>());
    let all = Memo::new(move |_| {
        let all = s.app.with(|d| blocks::results(d).into_iter().cloned().collect::<Vec<_>>());
        let line = |o: Outcome| {
            let r = told(s, o);
            ResultLine { pin: on_main.with(|m| m.contains(&r.id)), id: r.id, text: r.text, from: r.from, look: r.look, cv: r.cv }
        };
        all.into_iter().map(line).collect::<Vec<_>>()
    });
    let tabs = calc(move || {
        all.with(|all| {
            let count = |f: fn(&ResultLine) -> bool| all.iter().filter(|r| f(r)).count();
            vec![t!("Tất cả, {}", all.len()), t!("Trên Main, {}", count(|r| r.pin)), t!("Trong CV, {}", count(|r| r.cv))]
        })
    });
    let list = Memo::new(move |_| {
        let tab = s.result_tab.get();
        let mut all = all.get();
        all.retain(|r| [true, r.pin, r.cv][tab.min(2)]);
        all
    });
    let first = Memo::new(move |_| list.with(|l| l.first().map(|r| r.id.clone())).or_else(|| all.with(|l| l.first().map(|r| r.id.clone()))));
    let now = shown(s, first);
    let open = calc(move || now.with(|n| n.as_ref().map(|n| n.id.clone()).unwrap_or_default()));
    let side = calc(move || now.with(Option::is_some));
    let (desk, room) = (!phone, if phone { "56px 0 0" } else { "0" });
    view! {
        <section aria-label=t!("Kết quả nổi bật") style=format!("position: absolute; inset: {room}; display: flex; flex-direction: column")>
            {desk.then(|| view! {
                <header style="flex: none; min-height: 92px; box-sizing: border-box; padding: 10px 26px 10px 14px; border-bottom: 2px solid var(--line); background: var(--paper); display: flex; align-items: center; gap: 6px">
                    <IconButton icon="chevron-left" label=t!("Về Main") kind="plain" size=46.0 glyph=27.0 w=2.8 on_press=move |_| s.go(Area::Main, None) />
                    <div style="flex: 1; min-width: 0">
                        <h1 style="margin: 0; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; font-size: 29px; line-height: 1.2">
                            {t!("Kết quả nổi bật")}
                        </h1>
                        <p style="margin: 0; font-size: 16px; line-height: 1.4; color: var(--ink-2)">
                            {t!("Mỗi kết quả là một câu về việc bạn làm được, để dành cho CV và những lần phải kể về mình.")}
                        </p>
                    </div>
                    <Button label=t!("Thêm kết quả") icon="plus" on_press=move |_| s.add_result() />
                </header>
            })}
            <div data-scroll style="flex: 1; min-height: 0; overflow: auto">
                <ResultsView phone=phone list=list tabs=tabs tab=s.result_tab open=open side=side on_tab=move |t| s.result_tab.set(t) on_open=move |id| s.open_result(id) {..} style="height: 100%">
                    <Detail now=now />
                </ResultsView>
            </div>
        </section>
    }
}

/// Điện thoại mở câu chuyện của một kết quả thành trang riêng.
#[component]
pub(super) fn ResultPage() -> impl IntoView {
    let s = State::here();
    let now = shown(s, Memo::new(|_| None));
    let on = calc(move || s.phone && s.view.get() == Area::Results && now.with(Option::is_some));
    view! {
        <Show when=yes!(on)>
            <Page title=t!("Kết quả") on_back=move |_| s.close_result()>
                <div data-scroll style="flex: 1; min-height: 0; overflow: auto; box-sizing: border-box; padding: 14px 16px 30px">
                    <Detail now=now />
                </div>
            </Page>
        </Show>
    }
}

#[component]
fn Detail(now: Memo<Option<Outcome>>) -> impl IntoView {
    let s = State::here();
    let res = calc(move || now.get().unwrap_or_default());
    let id = move || res.with_untracked(|r| r.id.clone());
    let from = Memo::new(move |_| {
        let o = res.get();
        let look = look_of_result(s, &o);
        s.app.with(|d| {
            let project = o.project.as_ref().and_then(|p| d.projects.get(p)).filter(|p| p.trashed.is_none());
            let task = o.completion.as_ref().and_then(|c| d.tasks.get(&d.completions.get(c)?.of)).filter(|t| t.trashed.is_none());
            ResultFrom {
                look,
                project: project.map(|p| (p.name.clone(), p.hue.as_str())),
                task: task.map(|t| t.title.clone()).unwrap_or_default(),
                date: o.day.map(|d| month_of(d, s.app.clock.get().today())).unwrap_or_default(),
            }
        })
    });
    let pics = Memo::new(move |_| {
        let mut all = s.pictures(PICS);
        let now = res.with(|r| r.photo.clone());
        if !now.is_empty() && !all.iter().any(|p| p.src == now) {
            all.insert(0, OwnPic { look: look_at(&now), title: t!("Ảnh đang dùng").into(), src: now });
            all.truncate(PICS);
        }
        all
    });
    let pin = calc(move || s.app.with(|d| blocks::on_main(d).iter().any(|o| res.with(|r| r.id == o.id))));
    let on_task = move |_: ev::MouseEvent| {
        let task = s.app.peek(|d| res.with_untracked(|r| r.completion.as_ref().and_then(|c| d.completions.get(c)).map(|c| c.of.clone())));
        if let Some(task) = task {
            s.open_task(&task);
        }
    };
    let on_project = move |_: ev::MouseEvent| {
        if let Some(p) = res.with_untracked(|r| r.project.clone()) {
            s.go_into(Area::Files, Some(Place::root(p)));
        }
    };
    let on_pin = move |_: ev::MouseEvent| {
        let on = !pin.get_untracked();
        s.change_result(id(), move |o| Action::Main(MainEdit::Show { result: o.id, on }));
    };
    let on_cv = move |_: ev::MouseEvent| {
        let cv = !res.with_untracked(|r| r.cv);
        if cv {
            s.react("jump");
        }
        s.change_result(id(), move |o| Action::Save(vec![Outcome { cv, ..o }.into()]));
    };
    let on_text = move |o: Outcome| {
        if s.result.with_untracked(|r| r.as_ref() != Some(&o.id)) {
            s.result.set(Some(o.id.clone()));
        }
        s.typed.set(Some(o));
    };
    view! {
        <ResultDetail phone=s.phone res=res from=from pin=pin pics=pics on_photo=move |src: String| s.take_photo(id(), src) on_file=move |f| s.upload_photo(id(), f) on_text=on_text on_project=on_project on_task=on_task on_pin=on_pin on_cv=on_cv on_drop=move |_| s.drop_result(id())
            {..} on:focusout=move |_| s.save_typed() />
    }
}
