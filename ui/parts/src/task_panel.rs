//! Từ TaskPanel.dc.html của bản vẽ.
use crate::draft::Draft;
use crate::prelude::*;
use blitz_core::act::Edit;
use blitz_core::time::{Hours, retime};
use blitz_core::{Count, Form, Id, Spot, Status, Tag, Task, fmt};

/// Bảng chọn đang mở trong [`TaskPanel`]. Màn hình giữ nó, để nút quay lại của điện thoại đóng được.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TaskPop {
    #[default]
    Shut,
    Place,
    Date,
    Matrix,
    Tag,
    Pic,
    File,
    Board,
    /// Ngày giờ của một Sub-task.
    Sub,
}

impl TaskPop {
    /// Ngăn mở sẵn của [`AttachMenu`]. Trống khi đây không phải bảng đính kèm.
    fn clip(self) -> &'static str {
        match self {
            TaskPop::Pic => "pic",
            TaskPop::File => "file",
            TaskPop::Board => "board",
            _ => "",
        }
    }
}

const QUIET: &str = "height: 44px; padding: 0 8px; border: 0; border-radius: 12px; background: transparent; display: flex; align-items: center; gap: 7px; color: var(--ink-2); font: 800 15px/1 Nunito, sans-serif; white-space: nowrap; cursor: pointer";

#[component]
pub fn TaskPanel(
    #[prop(into)] task: Signal<Task>,
    #[prop(into)] today: Signal<Day>,
    /// Chỗ của việc, như "Inbox, Quan trọng".
    #[prop(into)]
    place: Signal<String>,
    /// Như `value` và `folders` của [`PlaceMenu`]. Chỉ cần khi bảng ấy đang mở.
    #[prop(into, optional)]
    place_id: Signal<String>,
    #[prop(into, optional)] places: Signal<Vec<PlaceFolder>>,
    /// Mọi tag trong app.
    #[prop(into, optional)]
    tags: Signal<Vec<Tag>>,
    /// Kết quả của việc đã xong. `None` là không hiện ô này.
    #[prop(into, optional)]
    result: Signal<Option<String>>,
    /// Như của [`AttachMenu`].
    #[prop(into, optional)]
    pics: Signal<Vec<Attach>>,
    #[prop(into, optional)] files: Signal<Vec<Attach>>,
    #[prop(into, optional)] boards: Signal<Vec<Attach>>,
    #[prop(into, default = t!("Tự lưu").into())] saved: Signal<String>,
    #[prop(into, optional)] pop: Signal<TaskPop>,
    /// Thanh đầu cao bao nhiêu px. 0 là như bản vẽ.
    #[prop(into, optional)]
    head: Signal<f64>,
    /// Nằm trong [`Page`] không có thanh đầu: bảng chọn thành Sheet.
    #[prop(into, optional)]
    phone: Signal<bool>,
    /// Hiện thêm hạn chót, Để sau, Thôi, và `full` của [`DatePicker`].
    #[prop(into, optional)]
    full: Signal<bool>,
    #[prop(into, optional)] on_pop: On<TaskPop>,
    /// Sửa việc này. Luôn dùng id đi kèm: chữ gõ dở có thể tới sau khi đã mở việc khác.
    #[prop(into, optional)]
    on_edit: On<(Id, Vec<Edit>)>,
    /// Các Sub-task của việc này, lấy bằng [`subs_of`].
    #[prop(into, optional)]
    subs: Signal<Vec<SubRow>>,
    /// Xóa một Sub-task. Có hàm này thì mỗi dòng Sub-task có nút đặt giờ nhắc và nút xóa.
    #[prop(into, optional)]
    on_sub_delete: On<Id>,
    #[prop(into, optional)] on_result: On<(Id, String)>,
    /// Việc này và chỗ mới, như `on_pick` của [`PlaceMenu`].
    #[prop(into, optional)]
    on_place: On<(Id, String)>,
    #[prop(into, optional)] on_toggle: On,
    #[prop(into, optional)] on_delete: On,
    #[prop(into, optional)] on_close: On,
    /// Như của [`TagMenu`].
    #[prop(into, optional)]
    on_tag_make: On<Tag>,
    #[prop(into, optional)] on_tag_save: On<Tag>,
    #[prop(into, optional)] on_tag_drop: On<Id>,
    #[prop(into, optional)] on_open_file: On<DocLink>,
    /// File vừa dán, thả hoặc chọn, kèm hàm chèn chúng vào trang đang mở. Xem [`clip_to_task`].
    #[prop(into, optional)]
    on_files: On<(Vec<web_sys::File>, On<Vec<Attach>>)>,
    /// Đổi việc này thành ghi chú, hoặc đổi ghi chú và đếm ngày thành việc. Có hàm này thì mới có nút.
    #[prop(into, optional)]
    on_form: On<(Id, Form)>,
    /// Vừa được tạo: con trỏ vào thẳng tên, và tên tạm được bôi đen để gõ đè.
    #[prop(into, optional)]
    fresh: Signal<bool>,
    #[prop(into, optional)] on_later: On<Id>,
    #[prop(into, optional)] on_drop: On<Id>,
    #[prop(into, optional)] on_reopen: On<Id>,
) -> impl IntoView {
    let id = Memo::new(move |_| task.with(|t| t.id.clone()));
    let send = move |edits: Vec<Edit>| on_edit.call((id.get_untracked(), edits));

    // ---- Bảng chọn. Điện thoại: thành Sheet, phủ lên cả thanh trạng thái.
    let is = move |w: TaskPop| calc(move || pop.get() == w);
    let clip = calc(move || pop.get().clip());
    let desk = calc(move || !phone.get());
    let only = move |on: Signal<bool>| calc(move || !phone.get() && on.get());
    let more = move |on: Signal<bool>| calc(move || phone.get() && on.get());
    let (place_open, date_open, matrix_open, tag_open) = (is(TaskPop::Place), is(TaskPop::Date), is(TaskPop::Matrix), is(TaskPop::Tag));
    let (clip_open, any_open) = (calc(move || !clip.get().is_empty()), calc(move || pop.get() != TaskPop::Shut));
    let (pop_place, pop_date, pop_matrix, pop_tag, pop_clip, cover) =
        (only(place_open), only(date_open), only(matrix_open), only(tag_open), only(clip_open), only(any_open));
    let (in_place, in_date, in_matrix, in_tag, in_clip, sheet) =
        (more(place_open), more(date_open), more(matrix_open), more(tag_open), more(clip_open), more(any_open));
    let sheet_title = calc(move || match pop.get() {
        TaskPop::Place => t!("Chuyển tới"),
        TaskPop::Date => t!("Ngày"),
        TaskPop::Matrix => t!("Mức quan trọng và effort"),
        TaskPop::Tag => "Tag",
        TaskPop::Sub => t!("Giờ nhắc"),
        _ => t!("Đính kèm"),
    }.to_owned());
    let sheet_pad = calc(move || if in_tag.get() { "0 2px 0" } else { "0 16px 28px" }.to_owned());
    let flip = move |w: TaskPop| On::from(move |_: ev::MouseEvent| on_pop.call(if pop.get_untracked() == w { TaskPop::Shut } else { w }));
    let (on_move, on_date, on_matrix, on_tag) = (flip(TaskPop::Place), flip(TaskPop::Date), flip(TaskPop::Matrix), flip(TaskPop::Tag));
    // Bảng đầy đủ cao hơn cửa sổ nên phải bắt đầu từ trên cùng, nếu không thì phần đáy không cuộn tới được.
    let date_top = calc(move || if full.get() { "8px" } else { "min(calc(100% - 4px), max(8px, calc(100vh - 708px)))" });
    let shut = move |_: ev::MouseEvent| on_pop.call(TaskPop::Shut);

    let size = move |phone_px: f64, desk_px: f64| calc(move || if phone.get() { phone_px } else { desk_px });
    let word = move |phone_css: &'static str, desk_css: &'static str| calc(move || if phone.get() { phone_css } else { desk_css });
    let side = word("", "border-left: 2px solid var(--line)");
    let (head_pad, chip_pad) = (word("0 8px 0 4px", "0 12px 0 22px"), word("12px 16px 8px", "14px 20px 10px"));
    let (head_gap, place_gap, tap, chip_gap, inset) = (size(6.0, 2.0), size(0.0, 6.0), size(44.0, 42.0), size(8.0, 6.0), size(16.0, 22.0));
    let head_h = calc(move || match (head.get(), phone.get()) {
        (0.0, true) => 56.0,
        (0.0, false) => 70.0,
        (h, _) => h,
    });
    let lift = move |on: Signal<bool>| calc(move || if on.get() { 4 } else { 1 });
    let z_head = lift(pop_place);
    let z_chips = lift(calc(move || pop_date.get() || pop_matrix.get() || pop_tag.get()));
    let z_bar = lift(pop_clip);
    let add_rim = calc(move || if tag_open.get() { "#4cc3ff" } else { "var(--dash)" });
    let add_bg = calc(move || if tag_open.get() { "var(--sky)" } else { "transparent" });

    // ---- Các chip
    let done = calc(move || task.with(Task::is_done));
    // Ghi chú và đếm ngày không bao giờ xong, nên không có ô tick, mức quan trọng, Effort, Để sau và Thôi.
    let form = calc(move || task.with(|t| t.form));
    let todo = calc(move || form.get() == Form::Todo);
    let still = calc(move || !todo.get());
    let noted = calc(move || form.get() == Form::Note);
    let paper_hue = calc(move || task.with(|t| t.paper().as_str()));
    let head_hue = calc(move || if todo.get() { "" } else { paper_hue.get() });
    let form_icon = calc(move || task.with(|t| t.counting().map_or("sticky-note".to_owned(), |c| count_icon(&c.icon).to_owned())));
    let head_look = calc(move || if noted.get() { "background: var(--halo); border-bottom: 2px solid var(--light)" } else { "border-bottom: 2px solid var(--line)" });
    let on_hue = move |hue: &'static str| send(vec![Edit::Hue(Hue::parse(hue))]);
    let bin_label = calc(move || t!("Xóa {}", form.get().label().to_lowercase()));
    let name_label = calc(move || t!("Tên {}", form.get().label().to_lowercase()));
    let level = calc(move || task.with(|t| t.priority));
    let priority = calc(move || level.get().as_str());
    let effort = calc(move || task.with(|t| t.effort));
    let counting = Memo::new(move |_| task.with(|t| t.form == Form::Count));
    let date_label = calc(move || {
        if let Some(r) = task.with(|t| t.reading(today.get())) {
            return r.chip();
        }
        let when = task.with(|t| fmt::when(t, today.get()));
        if when.is_empty() { t!("Chưa có ngày").into() } else { when }
    });
    let matrix_label = calc(move || format!("{}, {}", level.get().label(), effort.get().label()));
    let date_on = calc(move || date_open.get() || task.with(|t| t.form == Form::Count || t.plan.is_some()));
    let date_icon = calc(move || if counting.get() { "hourglass" } else { "calendar" });
    let count_hue = calc(move || task.with(|t| t.paper().as_str()));
    let date_hue = calc(move || if counting.get() { count_hue.get() } else { "sky" });
    let matrix_on = calc(move || matrix_open.get() || level.get() != Priority::None);
    let matrix_hue = calc(move || match level.get() {
        Priority::High => "coral",
        Priority::Medium => "yellow",
        _ => "sky",
    });
    let mine = Memo::new(move |_| {
        let ids = task.with(|t| t.tags.clone());
        tags.with(|all| ids.iter().filter_map(|id| all.iter().find(|g| g.id == *id).cloned()).collect::<Vec<_>>())
    });
    let picked = calc(move || task.with(|t| t.tags.clone()));
    let pin = move |tag: Id| {
        let mut ids = task.with_untracked(|t| t.tags.clone());
        match ids.iter().position(|x| *x == tag) {
            Some(i) => _ = ids.remove(i),
            None => ids.push(tag),
        }
        send(vec![Edit::Tags(ids)]);
    };
    let due = calc(move || full.get() && task.with(|t| t.deadline.is_some()));
    let due_day = calc(move || task.with(|t| t.deadline.map(|d| fmt::date(d, today.get()))).unwrap_or_default());
    let due_label = calc(move || t!("Hạn {}", due_day.get()));

    let on_place = move |to: String| {
        on_pop.call(TaskPop::Shut);
        on_place.call((id.get_untracked(), to));
    };
    let on_pick = move |(p, e, z): (Priority, Effort, Spot)| send(vec![Edit::Priority(p), Edit::Effort(e), Edit::Spot(Some(z))]);
    // Chưa đếm lần nào thì đếm từ ngày định làm. Cách đếm cũ vẫn được giữ, để đổi qua đổi lại không mất gì.
    let count = calc(move || task.with(|t| t.count.clone().unwrap_or_else(|| Count::on(t.plan.map_or(today.get(), |p| p.start)))));
    let on_turn = move |to: bool| send(vec![if to { Edit::Count(count.get_untracked()) } else { Edit::Form(Form::Todo) }]);
    let days = move |phone: bool, top: ChildrenFn| {
        view! {
            <CountPicker phone=phone tall="calc(var(--panel-h, 100vh) - 90px)" today=today count=count title=calc(move || task.with(|t| t.title.clone())) hue=count_hue time=calc(move || task.with(|t| t.time))
                on_count=move |c| send(vec![Edit::Count(c)]) on_hue=move |h| send(vec![Edit::Hue(Some(h))]) on_time=move |t| send(vec![Edit::Time(Some(t), None)])
                loud=calc(move || task.with(|t| t.loud)) on_loud=move |on| send(vec![Edit::Loud(on)])>
                {top()}
            </CountPicker>
        }
    };
    let plans = move |phone: bool, top: ChildrenFn| {
        view! {
            <DatePicker phone=phone tall="calc(var(--panel-h, 100vh) - 90px)" today=today plan=calc(move || task.with(|t| t.plan)) time=calc(move || task.with(|t| t.time)) repeat=calc(move || task.with(|t| t.repeat.clone()))
                on_plan=move |p| send(vec![Edit::Plan(p)]) on_time=move |(a, b)| send(vec![Edit::Time(a, b)]) on_repeat=move |r| send(vec![Edit::Repeat(r)])
                full=full until=calc(move || task.with(|t| t.until)) remind=calc(move || task.with(|t| t.remind)) deadline=calc(move || task.with(|t| t.deadline))
                on_remind=move |r| send(vec![Edit::Remind(r)]) on_deadline=move |d| send(vec![Edit::Deadline(d)])
                loud=calc(move || task.with(|t| t.loud)) on_loud=move |on| send(vec![Edit::Loud(on)])>
                {top()}
            </DatePicker>
        }
    };
    // Sub-task mở thành một trang riêng thì vẫn chỉ là một bước của việc khác, không thành đếm ngày được. Việc đã xong,
    // để sau hay thôi cũng vậy: lỡ tay đổi trang là mất dấu đã xong cùng XP của nó.
    let single = calc(move || task.with(|t| t.form == Form::Note || t.is_sub() || t.is_done() || t.status != Status::Open));
    let dates = move |phone: bool| {
        let page = move |(count, top): (bool, ChildrenFn)| if count { days(phone, top).into_any() } else { plans(phone, top).into_any() };
        view! { <DatePager count=counting single=single on_turn=on_turn page=page /> }
    };
    let matrix = move |phone: bool| view! { <MiniMatrix phone=phone priority=level effort=effort spot=calc(move || task.with(|t| t.spot)) fluid=true on_pick=on_pick /> };
    let tag_menu = move |phone: bool| view! { <TagMenu phone=phone tags=tags picked=picked on_toggle=pin on_make=on_tag_make on_save=on_tag_save on_drop=on_tag_drop /> };

    // ---- Giờ nhắc của một Sub-task: bảng mở ngay dưới dòng của nó
    let aside = NodeRef::<html::Aside>::new();
    let (sub_id, sub_top) = (RwSignal::new(Id::new()), RwSignal::new(0.0));
    let sub = Memo::new(move |_| subs.with(|all| all.iter().find(|s| s.task.id == sub_id.get()).map(|s| s.task.clone())));
    let sub_open = is(TaskPop::Sub);
    let (pop_sub, in_sub) = (only(sub_open), more(sub_open));
    Effect::new(move |_| {
        if sub_open.get() && sub.with(Option::is_none) {
            on_pop.call(TaskPop::Shut);
        }
    });
    // Chưa chọn ngày thì giờ tự tìm ngày gần nhất. Bánh xe gửi từng nấc một, nên nấc nào cũng phải tìm lại từ đầu.
    let free = StoredValue::new(false);
    let on_alarm = move |(id, bottom): (Id, f64)| {
        if let Some(el) = aside.get_untracked() {
            let (rect, own) = (el.get_bounding_client_rect(), f64::from(el.offset_height()));
            sub_top.set((bottom - rect.top()) * own / rect.height());
        }
        free.set_value(!subs.with_untracked(|all| all.iter().any(|s| s.task.id == id && s.task.plan.is_some())));
        sub_id.set(id);
        on_pop.call(TaskPop::Sub);
    };
    let alarms = calc(move || {
        let today = today.get();
        let row = |s: &SubRow| SubAlarm { id: s.task.id.clone(), label: fmt::slot(&s.task, today), rings: s.rings };
        subs.with(|all| all.iter().filter(|s| s.task.plan.is_some()).map(row).collect::<Vec<_>>())
    });
    let sub_time = move |phone: bool| {
        fn part<T: Send + Sync + 'static>(sub: Memo<Option<Task>>, f: fn(&Task) -> Option<T>) -> Signal<Option<T>> {
            calc(move || sub.with(|t| t.as_ref().and_then(f)))
        }
        let send = move |edits: Vec<Edit>| on_edit.call((sub_id.get_untracked(), edits));
        let name = calc(move || sub.with(|t| t.as_ref().map(|t| t.title.clone())).unwrap_or_default());
        let plan = part(sub, |t| t.plan);
        let has_plan = calc(move || plan.get().is_some());
        let frame = if phone { "margin: -4px 0 6px 4px" } else { "margin-bottom: 6px; padding: 0 4px 0 16px; background: var(--paper); border: 2px solid var(--line-2); border-radius: 16px" };
        let on_day = move |e: Edit| {
            free.set_value(false);
            send(vec![e]);
        };
        let on_time = move |to: Hours| {
            let (a, b) = sub.with_untracked(|t| t.as_ref().map_or(to, |t| retime((t.time, t.until), to)));
            let mut edits = vec![Edit::Time(a, b)];
            if free.get_value() {
                edits.insert(0, Edit::Plan(None));
            }
            send(edits);
        };
        let clear = move |_: ev::MouseEvent| {
            send(vec![Edit::Plan(None), Edit::Remind(None)]);
            on_pop.call(TaskPop::Shut);
        };
        view! {
            <div style=format!("flex: none; min-height: 44px; {frame}; display: flex; align-items: center; gap: 8px")>
                <span style="flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-size: 15px; font-weight: 800; color: var(--ink-2)">
                    <span>{txt!(name)}</span>
                </span>
                <Show when=yes!(has_plan)>
                    <Button label=t!("Bỏ nhắc") kind="plain" on_press=clear />
                </Show>
            </div>
            <div style="flex: 0 1 auto; min-height: 0; overflow: auto; border-radius: 20px">
                <DatePicker phone=phone today=today plan=plan time=part(sub, |t| t.time) repeat=part(sub, |t| t.repeat.clone())
                    on_plan=move |p| on_day(Edit::Plan(p)) on_time=on_time on_repeat=move |r| on_day(Edit::Repeat(r))
                    full=true until=part(sub, |t| t.until) remind=part(sub, |t| t.remind) deadline=part(sub, |t| t.deadline)
                    on_remind=move |r| send(vec![Edit::Remind(r)]) on_deadline=move |d| send(vec![Edit::Deadline(d)])
                    loud=calc(move || sub.with(|t| t.as_ref().is_some_and(|t| t.loud))) on_loud=move |on| send(vec![Edit::Loud(on)]) />
            </div>
        }
    };

    // ---- Trang mô tả
    let page = StoredValue::new(None::<DocHandle>);
    let ready = move |api: DocHandle| page.set_value(Some(api));
    let to_page = move || {
        if let Some(page) = page.get_value() {
            page.first.call(());
        }
    };
    let on_tool = move |what: &'static str| match what {
        "image" => on_pop.call(if pop.get_untracked() == TaskPop::Pic { TaskPop::Shut } else { TaskPop::Pic }),
        "file" => on_pop.call(if pop.get_untracked() == TaskPop::File { TaskPop::Shut } else { TaskPop::File }),
        "board" => on_pop.call(if pop.get_untracked() == TaskPop::Board { TaskPop::Shut } else { TaskPop::Board }),
        _ => {
            if clip_open.get_untracked() {
                on_pop.call(TaskPop::Shut);
            }
            if let Some(page) = page.get_value() {
                page.tool.call(what);
            }
        }
    };
    let put = move |a: &Attach| {
        if let Some(page) = page.get_value() {
            page.insert.call(a.line());
        }
    };
    let on_insert = move |a: Attach| {
        put(&a);
        on_pop.call(TaskPop::Shut);
    };
    let give_files = move |files: Vec<web_sys::File>| {
        // Cất ảnh có khi mất vài giây. Bảng khép lại ngay để câu báo không bị nó che.
        on_pop.call(TaskPop::Shut);
        on_files.call((files, On::from(move |list: Vec<Attach>| list.iter().for_each(put))));
    };
    let clips = move |phone: bool| view! { <AttachMenu phone=phone start=clip pics=pics files=files boards=boards on_pick=on_insert on_files=give_files /> };
    let on_key = move |e: ev::KeyboardEvent| {
        if e.key() == "Escape" && any_open.get_untracked() {
            e.stop_propagation();
            on_pop.call(TaskPop::Shut);
        }
    };

    // ---- Để sau, Thôi
    let asking = RwSignal::new(false);
    Effect::new(move |_| {
        id.track();
        asking.set(false);
    });
    let status = calc(move || task.with(|t| t.status));
    let can_turn = calc(move || on_form.is_set() && !done.get() && status.get() == Status::Open && !asking.get() && !task.with(Task::is_sub));
    let can_leave = calc(move || full.get() && todo.get() && !done.get() && status.get() == Status::Open && !asking.get());
    let has_foot = calc(move || can_leave.get() || can_turn.get());
    let (turn_icon, turn_say) = (calc(move || if todo.get() { "sticky-note" } else { "square-check" }.to_owned()), calc(move || if todo.get() { t!("Đổi thành ghi chú") } else { t!("Đổi thành task") }));
    let turn = move |_: ev::MouseEvent| on_form.call((id.get_untracked(), if todo.get_untracked() { Form::Note } else { Form::Todo }));
    let away = calc(move || full.get() && status.get() != Status::Open);
    let away_say = calc(move || if status.get() == Status::Someday { t!("Đang để sau") } else { t!("Đã thôi việc này") });
    let ask = calc(move || full.get() && asking.get() && status.get() == Status::Open);
    let ask_say = calc(move || t!("Việc này có hạn {}. Bỏ hạn và để sau?", due_day.get()));
    let later_now = move |_: ev::MouseEvent| {
        asking.set(false);
        on_later.call(id.get_untracked());
    };
    let later = move |e: ev::MouseEvent| if due.get_untracked() { asking.set(true) } else { later_now(e) };
    let stay = move |_: ev::MouseEvent| asking.set(false);
    // Bảng thấp thì câu hỏi nằm dưới mép: cuộn tới nó.
    let asked = NodeRef::<html::Div>::new();
    Effect::new(move |_| {
        if let Some(el) = asked.get() {
            request_animation_frame(move || crate::dom::show(&el));
        }
    });
    let quit = move |_: ev::MouseEvent| on_drop.call(id.get_untracked());
    let back = move |_: ev::MouseEvent| on_reopen.call(id.get_untracked());

    // Mỗi việc một trang riêng: sang việc khác thì chữ đang gõ được lưu cho việc cũ, rồi mọi ô dựng lại.
    let paper = move || {
        let own_id = id.get();
        let own = {
            let own_id = own_id.clone();
            move |part: fn(&Task) -> String| {
                let own_id = own_id.clone();
                // Việc khác vừa được mở thì giữ nguyên chữ cũ tới khi trang này đóng, để hai việc không lẫn vào nhau.
                Memo::new(move |was: Option<&String>| task.with(|t| if t.id == own_id { part(t) } else { was.cloned().unwrap_or_default() }))
            }
        };
        let note = own(|t| t.note.clone());
        let keep = |to: fn(String) -> Edit| {
            let own_id = own_id.clone();
            On::from(move |s: String| on_edit.call((own_id.clone(), vec![to(s)])))
        };
        let title = Draft::new(own(|t| t.title.clone()).into(), true, keep(Edit::Title));
        let on_note = keep(Edit::Note);
        // Dòng tick trong mô tả của một Sub-task chỉ là chữ, nên không có giờ nhắc hay nút xóa riêng.
        let with_subs = on_sub_delete.is_set() && !task.with_untracked(Task::is_sub);
        let (on_sub_alarm, on_sub_remove) = if with_subs { (On::from(on_alarm), on_sub_delete) } else { (On::default(), On::default()) };
        let has_result = calc(move || result.with(Option::is_some));
        let face = calc(move || CountFace::read(&count.get(), today.get()));
        let rings = calc(move || count.with(|c| c.ahead.is_some()));
        let result = Draft::new(calc(move || result.get().unwrap_or_default()), false, {
            let own_id = own_id.clone();
            On::from(move |s: String| on_result.call((own_id.clone(), s)))
        });
        let (ghost, result_ghost) = (title.ghost(), result.ghost());
        if fresh.get_untracked() {
            Effect::new(move |_| {
                if let Some(el) = title.area.get() {
                    request_animation_frame(move || {
                        let _ = el.focus();
                        el.select();
                    });
                }
            });
        }
        let on_title_key = move |e: ev::KeyboardEvent| {
            if e.key() == "Enter" && !e.is_composing() && e.key_code() != 229 {
                e.prevent_default();
                to_page();
            }
        };
        // Bàn phím điện thoại chỉ báo phím Enter ở đây.
        let on_title_before = move |e: ev::InputEvent| {
            if !e.is_composing() && matches!(e.input_type().as_str(), "insertLineBreak" | "insertParagraph") {
                e.prevent_default();
                to_page();
            }
        };
        view! {
            <div data-scroll style=css!("flex: 1; min-height: 0; overflow: auto; scroll-padding: 16px 0 40px; box-sizing: border-box; padding: 2px {}px 0; display: flex; flex-direction: column", inset)>
                <div style="position: relative; flex: none; margin-bottom: 12px; font-size: 25px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.15; line-height: 1.22">
                    <div aria-hidden="true" style="visibility: hidden; white-space: pre-wrap; overflow-wrap: anywhere">
                        <span>{txt!(ghost)}</span>
                    </div>
                    <textarea aria-label=at!(name_label) rows="1" spellcheck="false" node_ref=title.area on:input=move |e| title.typed(e) on:compositionend=move |e| title.composed(e) on:focusout=move |_| title.leave() on:keydown=on_title_key on:beforeinput=on_title_before style="position: absolute; inset: 0; display: block; width: 100%; height: 100%; box-sizing: border-box; margin: 0; padding: 0; border: 0; outline: 0; resize: none; overflow: hidden; background: transparent; caret-color: var(--blue); color: var(--ink); font: inherit; white-space: pre-wrap; overflow-wrap: anywhere" />
                </div>
                <Show when=yes!(counting)>
                    <button type="button" data-cover title=t!("Chỉnh đếm ngày") aria-expanded=at!(date_open) on:click=fire!(on_date) style="flex: none; width: 100%; margin: 0 0 14px; padding: 0; border: 0; border-radius: 16px; background: transparent; color: inherit; cursor: pointer">
                        <CountPaper face=face hue=count_hue alarm=rings />
                    </button>
                </Show>
                <Show when=yes!(has_result)>
                    <label data-quiet data-hue="mint" style="flex: none; margin: 2px 0 14px; padding: 10px 14px 12px; border-radius: 16px; background: var(--halo); display: block; cursor: text">
                        <span style="display: flex; align-items: center; gap: 7px; font-size: 14px; font-weight: 800; color: var(--tink)">
                            <Icon icon="star" size=17.0 fill="var(--fill)" stroke="var(--tink)" w=2.0 />
                            {t!("Kết quả")}
                        </span>
                        <span style="position: relative; display: block; margin-top: 4px; font-size: 16px; line-height: 1.45; font-weight: 700">
                            <span aria-hidden="true" style="visibility: hidden; white-space: pre-wrap; overflow-wrap: anywhere">
                                <span>{txt!(result_ghost)}</span>
                            </span>
                            <textarea rows="1" placeholder=t!("Một dòng là đủ") node_ref=result.area on:input=move |e| result.typed(e) on:compositionend=move |e| result.composed(e) on:focusout=move |_| result.leave() style="position: absolute; inset: 0; display: block; width: 100%; height: 100%; box-sizing: border-box; margin: 0; padding: 0; border: 0; outline: 0; resize: none; overflow: hidden; background: transparent; color: var(--ink); font: inherit; white-space: pre-wrap; overflow-wrap: anywhere" />
                        </span>
                    </label>
                </Show>
                <MarkdownDoc phone=phone text=note pic_max=240.0 tail=72.0 starters=true on_text=on_note on_ready=ready on_open=on_open_file on_files={give_files} alarms=alarms on_alarm=on_sub_alarm on_remove={on_sub_remove} {..} style="flex: 1 0 auto; display: flex; flex-direction: column" />
                <Show when=yes!(has_foot)>
                    <div style="flex: none; margin: 0 -8px; padding-bottom: 8px; display: flex; flex-wrap: wrap; gap: 0 4px">
                        <Show when=yes!(can_leave)>
                            <button type="button" on:click=later style=QUIET>
                                <Icon icon="clock" size=19.0 fill="none" stroke="var(--ink-2)" w=2.4 />
                                {t!("Để sau")}
                            </button>
                            <button type="button" on:click=quit style=QUIET>
                                <Icon icon="ban" size=19.0 fill="none" stroke="var(--ink-2)" w=2.4 />
                                {t!("Thôi" @ "làm")}
                            </button>
                        </Show>
                        <Show when=yes!(can_turn)>
                            <button type="button" on:click=turn style=QUIET>
                                <Icon icon=turn_icon size=19.0 fill="none" stroke="var(--ink-2)" w=2.4 />
                                <span>{txt!(turn_say)}</span>
                            </button>
                        </Show>
                    </div>
                </Show>
                <Show when=yes!(ask)>
                    <div node_ref=asked role="group" aria-label=at!(ask_say) style="flex: none; margin-bottom: 14px; padding: 12px 14px 14px; border-radius: 16px; background: var(--soft); color: var(--ink); font: 700 15px/1.4 Nunito, sans-serif">
                        <span>{txt!(ask_say)}</span>
                        <div style="margin-top: 10px; display: flex; flex-wrap: wrap; gap: 8px">
                            <Button label=t!("Bỏ hạn, để sau") on_press=later_now />
                            <Button label=t!("Giữ lại") kind="plain" on_press=stay />
                        </div>
                    </div>
                </Show>
                <Show when=yes!(away)>
                    <div style="flex: none; margin-bottom: 14px; padding: 8px 8px 8px 14px; border-radius: 16px; background: var(--soft); display: flex; align-items: center; gap: 10px; color: var(--ink-2); font: 800 15px/1.3 Nunito, sans-serif">
                        <span style="flex: 1; min-width: 0">{txt!(away_say)}</span>
                        <Button label=t!("Lấy lại") kind="soft" icon="undo-2" on_press=back />
                    </div>
                </Show>
            </div>
        }
    };
    view! {
        <div>
            <style>".panel-sheet{top:calc(-1 * var(--safe-top,env(safe-area-inset-top,0px)))!important}"</style>
            <aside node_ref=aside aria-label=t!("Chi tiết task") on:keydown=on_key style=css!("position: relative; width: 100%; height: 100%; box-sizing: border-box; {}; background: var(--paper); display: flex; flex-direction: column", side)>
                <Show when=yes!(cover)>
                    <button type="button" data-cover tabindex="-1" aria-label=t!("Đóng bảng chọn") on:click=shut style="position: absolute; inset: 0; z-index: 3; width: 100%; padding: 0; border: 0; background: transparent; cursor: default" />
                </Show>
                <div data-hue=at!(head_hue) style=css!("position: relative; z-index: {}; height: {}px; flex: none; box-sizing: border-box; padding: {}; {}; display: flex; align-items: center; gap: {}px", z_head, head_h, head_pad, head_look, head_gap)>
                    <Show when=yes!(phone)>
                        <IconButton icon="chevron-left" label=t!("Quay lại") kind="plain" size=44.0 glyph=26.0 w=2.8 on_press=on_close />
                    </Show>
                    <Show when=yes!(todo)>
                        <TaskCheck priority=priority done=done size=28.0 on_press=on_toggle />
                    </Show>
                    <Show when=yes!(still)>
                        <Icon icon=form_icon size=26.0 fill="var(--fill)" stroke="var(--tink)" w=2.0 />
                    </Show>
                    <button type="button" on:click=fire!(on_move) aria-expanded=at!(place_open) title=t!("Chuyển sang chỗ khác") style=css!("min-width: 0; height: 44px; margin-left: {}px; padding: 0 8px; border: 0; border-radius: 12px; background: transparent; display: flex; align-items: center; gap: 6px; color: var(--ink-2); font: 800 15px Nunito, sans-serif; text-align: left; cursor: pointer", place_gap)>
                        <span style="min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap">
                            <span>{txt!(place)}</span>
                        </span>
                        <Icon icon="chevron-down" size=16.0 fill="none" stroke="var(--ink-2)" w=3.0 />
                    </button>
                    <span style="flex: 1" />
                    <IconButton icon="trash-2" label=bin_label kind="plain" size=tap glyph=21.0 on_press=on_delete />
                    <Show when=yes!(desk)>
                        <IconButton icon="x" label=t!("Đóng") kind="plain" size=42.0 glyph=22.0 w=2.8 on_press=on_close />
                    </Show>
                    <Show when=yes!(pop_place)>
                        <div style="position: absolute; z-index: 2; left: 14px; top: 62px; width: 300px; animation: bz-drop .16s ease">
                            <PlaceMenu label=t!("Chuyển tới") tall=480.0 folders=places value=place_id on_pick=on_place />
                        </div>
                    </Show>
                </div>
                <div data-chips style=css!("position: relative; z-index: {}; flex: none; padding: {}; display: flex; flex-wrap: wrap; gap: {}px", z_chips, chip_pad, chip_gap)>
                    <Show when=yes!(noted)>
                        <div style="flex: 0 0 100%; padding-bottom: 4px">
                            <ColorPick phone=phone hue=paper_hue on_pick=on_hue />
                        </div>
                    </Show>
                    <Chip label=date_label icon=date_icon hue=date_hue on=date_on on_press=on_date />
                    <Show when=yes!(todo)>
                        <Chip label=matrix_label icon="grid-2x2" hue=matrix_hue on=matrix_on on_press=on_matrix />
                    </Show>
                    <Show when=yes!(due)>
                        <Chip label=due_label icon="flag" hue="coral" on=true on_press=on_date />
                    </Show>
                    <Each list=mine key=|_, g| g.id.clone() let:g>
                        <TagChip label=sig!(g.name) icon=sig!(g.icon) hue=calc(move || g.with(|g| g.hue.as_str())) on_press=on_tag on_clear=move |_| pin(g.with_untracked(|g| g.id.clone())) />
                    </Each>
                    <button type="button" on:click=fire!(on_tag) aria-expanded=at!(tag_open) style=css!("height: 38px; box-sizing: border-box; padding: 0 12px 0 9px; border: 2px dashed {}; border-radius: 12px; background: {}; display: flex; align-items: center; gap: 5px; color: var(--ink-2); font: 800 14px/1 Nunito, sans-serif; white-space: nowrap; cursor: pointer", add_rim, add_bg)>
                        <Icon icon="plus" size=16.0 fill="none" stroke="var(--ink-2)" w=3.0 />
                        "Add tag"
                    </button>
                    <Show when=yes!(pop_date)>
                        <div style=css!("position: absolute; z-index: 2; left: 14px; right: 14px; top: {}; animation: bz-drop .16s ease", date_top)>
                            {dates(false)}
                        </div>
                    </Show>
                    <Show when=yes!(pop_matrix)>
                        <div style="position: absolute; z-index: 2; left: 14px; right: 14px; top: calc(100% - 4px); animation: bz-drop .16s ease">
                            {matrix(false)}
                        </div>
                    </Show>
                    <Show when=yes!(pop_tag)>
                        <div style="position: absolute; z-index: 2; left: 14px; right: 14px; top: calc(100% - 4px); max-height: max(260px, min(560px, calc(var(--panel-h, 100vh) - 100% - 78px))); display: grid; grid-template: minmax(0, 1fr) / minmax(0, 1fr); animation: bz-drop .16s ease">
                            {tag_menu(false)}
                        </div>
                    </Show>
                </div>
                {paper}
                <div style=css!("position: relative; z-index: {}; flex: none; border-top: 2px solid var(--line)", z_bar)>
                    <Show when=yes!(pop_clip)>
                        <div style="position: absolute; left: 14px; right: 14px; bottom: 62px; max-width: 360px; animation: bz-rise .16s ease">
                            {clips(false)}
                        </div>
                    </Show>
                    <MdBar phone=phone saved=saved on_tool=on_tool />
                </div>
                <Show when=yes!(pop_sub)>
                    // Khoảng đệm phía trên co lại khi dưới dòng không đủ chỗ cho cả bảng.
                    <div style="position: absolute; z-index: 4; inset: 8px 14px; display: flex; flex-direction: column; pointer-events: none">
                        <div style=css!("flex: 0 1 {}px", sub_top) />
                        <div style="flex: none; max-height: 100%; display: flex; flex-direction: column; pointer-events: auto; animation: bz-drop .16s ease">
                            {sub_time(false)}
                        </div>
                    </div>
                </Show>
                <Show when=yes!(sheet)>
                    <div class="panel-sheet" style="position: absolute; left: 0; right: 0; top: -34px; bottom: 0; z-index: 6; --kb: 0px">
                        <Sheet title=sheet_title pad=sheet_pad z=1.0 on_close=shut>
                            <Show when=yes!(in_place)>
                                <PlaceMenu phone=true label=t!("Chuyển tới") folders=places value=place_id on_pick=on_place />
                            </Show>
                            <Show when=yes!(in_date)>
                                {dates(true)}
                            </Show>
                            <Show when=yes!(in_sub)>
                                {sub_time(true)}
                            </Show>
                            <Show when=yes!(in_matrix)>
                                {matrix(true)}
                            </Show>
                            <Show when=yes!(in_tag)>
                                {tag_menu(true)}
                            </Show>
                            <Show when=yes!(in_clip)>
                                {clips(true)}
                            </Show>
                        </Sheet>
                    </div>
                </Show>
            </aside>
        </div>
    }
}
