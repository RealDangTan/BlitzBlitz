//! Thả một món vào đâu thì sửa điều gì.
use crate::prelude::*;
use blitz_core::list::{Group, Place, Sort, sort_of};
use blitz_core::rules::PICKS_A_DAY;
use blitz_core::time::add_days;
use blitz_core::{Form, Memo as Bit, Repeat, fmt};

/// Chỗ rơi của một ghi chú hay ảnh mới.
#[derive(Clone)]
pub enum Drop {
    In(Id),
    /// Trong một Task folder hoặc Inbox, nhưng chưa vào Section nào.
    Loose(Option<Id>),
    /// Section đầu của một Task folder, cho ảnh đang có được chuyển sang đó.
    Folder(Option<Id>),
    /// Section cuối của nơi đang mở.
    Last,
    /// Cùng chỗ với việc mới: [`State::home`].
    Home,
}

/// Hôm nay còn chọn thêm được mấy việc trọng tâm.
fn picks_left(d: &Data, day: Day) -> usize {
    let open = |task: &Id| d.tasks.get(task).is_some_and(blitz_core::Task::is_open);
    PICKS_A_DAY.saturating_sub(blitz_core::today::picks_on(d, day).iter().filter(|p| open(&p.task)).count())
}

/// Task folder của một chỗ thả ở dock, viết sau `folder:`. `None` là Inbox.
fn dock_folder(value: &str) -> Option<Id> {
    (value != blitz_core::INBOX).then(|| value.to_owned())
}

impl State {
    pub fn put_down(self, what: &Carry, key: &str, gap: &Gap) {
        let (kind, value) = key.split_once(':').unwrap_or((key, ""));
        let lane = (kind == "section").then(|| self.lane_at(value)).flatten();
        match what.what {
            What::Task => self.put_task(what, kind, value, lane, gap),
            // Thả lên một Task folder ở dock cũng là thả vào nhóm của thư mục đó.
            What::Media if kind == "folder" => self.put_bit(&what.id, Some(Key::Folder(dock_folder(value))), gap),
            What::Media => self.put_bit(&what.id, lane, gap),
            What::NewTask => self.new_task_at(what, kind, value, lane),
            What::NewNote => self.new_note(self.bit_drop(key)),
            What::NewMedia => self.add_media(self.bit_drop(key)),
        }
    }

    /// Chỗ rơi của một ghi chú hay ảnh mới, thả lên chỗ nhận `key`.
    pub fn bit_drop(self, key: &str) -> Drop {
        match key.strip_prefix("section:").and_then(|id| self.lane_at(id)) {
            Some(Key::Section(id)) => Drop::In(id),
            Some(Key::Loose(folder) | Key::Folder(folder)) => Drop::Loose(folder),
            _ => Drop::Last,
        }
    }

    /// Thả một ảnh hay file vào một nhóm: đổi Section hoặc Task folder nếu cần, rồi nằm đúng chỗ hở vừa chừa.
    fn put_bit(self, id: &str, to: Option<Key>, gap: &Gap) {
        let Some(b) = self.app.peek(|d| d.memos.get(id).cloned()) else { return };
        let old = self.app.peek(|d| Seat { folder: d.folder_of_memo(&b).map(Id::from), section: d.section_of_memo(&b).map(Id::from) });
        let seat = match to {
            Some(Key::Section(id)) => self.bit_seat(Drop::In(id)),
            Some(Key::Loose(folder)) => self.bit_seat(Drop::Loose(folder)),
            // Trong All mỗi nhóm là cả một thư mục, nên thả lại vào đó thì Section giữ nguyên.
            Some(Key::Folder(folder)) if folder != old.folder => self.bit_seat(Drop::Folder(folder)),
            Some(Key::Folder(_)) => old.clone(),
            _ => return,
        };
        let home = self.place.get_untracked().order_home(self.group.get_untracked(), seat.folder.as_deref());
        let (away, label) = (seat.folder != old.folder, b.text.clone());
        let name = self.app.peek(|d| d.folder_name(seat.folder.as_deref()));
        let mut steps = vec![];
        if seat != old {
            steps.push(Action::Save(vec![Bit { folder: seat.folder, section: seat.section, ..b }.into()]));
        }
        let turned = self.order_step(id, gap, &home, &mut steps);
        if steps.is_empty() {
            return;
        }
        let said = match () {
            _ if away => t!("Đã chuyển sang {name}", name),
            _ if turned => self.by_hand_text(&home),
            _ => t!("Đã dời “{}”", label),
        };
        self.app.send_undoable(Action::Many(steps), move |_| said);
    }

    /// Thêm bước xếp vào chỗ hở vừa chừa, nếu có. Trả về nơi đó có vì vậy mà chuyển sang "Tự kéo" không.
    fn order_step(self, id: &str, gap: &Gap, home: &Place, steps: &mut Vec<Action>) -> bool {
        let before = match gap {
            Gap::None => return false,
            Gap::Before(id) => Some(id.clone()),
            Gap::End => None,
        };
        steps.push(Action::Reorder { id: id.into(), before, place: self.place.get_untracked(), group: self.group.get_untracked() });
        self.app.peek(|d| sort_of(d, home)) != Sort::Manual
    }

    fn by_hand_text(self, home: &Place) -> String {
        match home {
            Place::Today => t!("Hôm nay giờ xếp theo tay bạn kéo").into(),
            Place::All => t!("All giờ xếp theo tay bạn kéo").into(),
            p => t!("{} giờ xếp theo tay bạn kéo", self.app.peek(|d| d.folder_name(p.folder()))),
        }
    }

    fn put_task(self, what: &Carry, kind: &str, value: &str, lane: Option<Key>, gap: &Gap) {
        let Some(t) = self.task(&what.id) else { return };
        let today = self.today();
        let day_of = |n: &str| n.parse::<i64>().ok().map(|n| add_days(today, n));
        match (kind, lane) {
            ("cell", _) => {
                let Some(spot) = self.aim.get_value() else { return };
                let (priority, effort) = mark(spot);
                self.light(t.id.clone());
                self.edit(&t.id, vec![Edit::Priority(priority), Edit::Effort(effort), Edit::Spot(Some(spot))]);
            }
            ("folder", _) if value == "today" => self.to_today(&t.id),
            ("folder", _) => self.move_folder(&t, dock_folder(value)),
            ("section", Some(key)) => self.put_in_lane(&t, &key, gap),
            ("hour", _) => {
                let mut parts = value.split(':');
                let Some(day) = parts.next().and_then(day_of) else { return };
                let time = parts.next().and_then(|m| self.hour_for(Some(&t), what, day, m));
                if t.plan == Some(Plan::on(day)) && t.time == time {
                    return;
                }
                let after = blitz_core::Task { plan: Some(Plan::on(day)), time, until: None, repeat: None, ..t.clone() };
                let said = t!("“{}” vào {}", t.title, fmt::when(&after, today));
                self.edit_said(&t.id, vec![Edit::Plan(Some(Plan::on(day))), Edit::Time(time, None)], said);
            }
            ("day", _) => {
                let Some(to) = day_of(value) else { return };
                let plan = match (t.plan, what.from) {
                    // Cầm vào giữa một việc nhiều ngày: dời đúng số ngày đã kéo.
                    (Some(p), Some(from)) => {
                        let moved = (to - add_days(today, from)).num_days();
                        Plan::span(add_days(p.start, moved), add_days(p.end, moved))
                    }
                    (Some(p), None) => Plan::span(to, add_days(to, p.days() - 1)),
                    (None, _) => Plan::on(to),
                };
                if t.plan != Some(plan) {
                    self.edit_said(&t.id, vec![Edit::Plan(Some(plan))], t!("“{}” vào {}", t.title, fmt::plan(plan, today)));
                }
            }
            ("noday", _) if t.plan.is_some() => {
                self.edit_said(&t.id, vec![Edit::Plan(None)], t!("Đã bỏ ngày của “{}”", t.title));
            }
            _ => {}
        }
    }

    /// Giờ mới khi thả vào lịch ngày: việc đã có giờ thì dời đúng đoạn vừa kéo, chưa có giờ thì lấy giờ dưới con trỏ.
    /// `minute` là "all" thì không có giờ.
    fn hour_for(self, t: Option<&blitz_core::Task>, what: &Carry, day: Day, minute: &str) -> Option<Minute> {
        let m: i64 = minute.parse().ok()?;
        let old = t.filter(|t| t.plan.is_some_and(|p| p.start == day)).and_then(|t| t.time);
        let at = old.zip(what.at).map_or(m, |(old, from)| old as i64 + m - from);
        Some((((at as f64 / 15.0).round() as i64) * 15).clamp(0, 1425) as Minute)
    }

    pub fn to_today(self, id: &str) {
        let (Some(t), today) = (self.task(id), self.today()) else { return };
        if t.plan != Some(Plan::on(today)) {
            self.edit_said(&t.id, vec![Edit::Plan(Some(Plan::on(today)))], t!("“{}” vào Hôm nay", t.title));
        }
    }

    fn move_folder(self, t: &blitz_core::Task, folder: Option<Id>) {
        if self.app.peek(|d| d.folder_of(t) == folder.as_deref()) {
            return;
        }
        let (seat, name) = self.app.peek(|d| (first_seat(d, folder.as_deref()), d.folder_name(folder.as_deref())));
        self.edit_said(&t.id, vec![Edit::Place { folder: seat.folder, section: seat.section }], t!("Đã chuyển sang {name}", name));
    }

    /// Thả vào một nhóm: việc nhận điều nhóm đó nói, rồi nằm đúng chỗ hở vừa chừa. Tất cả là một lần, nên một lần
    /// Hoàn tác là về hết.
    fn put_in_lane(self, t: &blitz_core::Task, to: &Key, gap: &Gap) {
        let found = self.lanes.with_untracked(|all| {
            let from = all.iter().find(|l| l.tasks.iter().any(|x| x.id == t.id)).map(|l| l.key.clone())?;
            Some((from, all.iter().find(|l| l.key == *to)?.title.clone()))
        });
        let Some((from, title)) = found else { return };
        let (id, day) = (t.id.clone(), self.today());
        let changed = from != *to;
        let mut steps = vec![];
        if changed {
            if from == Key::Picks {
                steps.push(Action::Unpick { task: id.clone(), day });
            }
            let edits = match to {
                Key::Picks if self.app.peek(|d| picks_left(d, day)) == 0 => {
                    self.ask.set(Some(AskBox::Swap { task: id, day }));
                    return;
                }
                Key::Picks => {
                    steps.push(Action::Pick { task: id.clone(), day });
                    None
                }
                Key::Today if t.plan.is_none_or(|p| !p.covers(day)) => Some(vec![Edit::Plan(Some(Plan::on(day)))]),
                Key::Today | Key::Due => None,
                _ => self.app.peek(|d| to.edits(d, t, &from)),
            };
            steps.extend(edits.map(|edits| Action::Edit { ids: vec![id.clone()], edits }));
        }
        let folder = if let Key::Folder(f) = to { f.as_deref() } else { None };
        let home = self.place.get_untracked().order_home(self.group.get_untracked(), folder);
        // Pick có thứ tự riêng, không theo cách sắp xếp nào.
        let turned = self.order_step(&id, gap, &home, &mut steps) && *to != Key::Picks;
        if steps.is_empty() {
            return;
        }
        let said = match to {
            Key::Picks if changed => t!("“{}” là trọng tâm hôm nay", t.title),
            Key::Today | Key::Due if from == Key::Picks => t!("Đã bỏ “{}” khỏi trọng tâm hôm nay", t.title),
            Key::Today if changed => t!("“{}” vào Hôm nay", t.title),
            Key::Folder(_) if changed => t!("Đã chuyển sang {title}", title),
            Key::Day(None) if changed => t!("Đã bỏ ngày của “{}”", t.title),
            Key::Day(Some(to)) if changed => t!("“{}” vào {}", t.title, fmt::day(*to, day)),
            Key::Priority(_) | Key::Effort(_) | Key::Tag(_) if changed => t!("“{}” sang {title}", t.title, title),
            _ if turned => self.by_hand_text(&home),
            // Lần nào cũng báo, kẻo nút Hoàn tác còn trên màn lại là của lần kéo trước.
            _ => t!("Đã dời “{}”", t.title),
        };
        self.light(id);
        self.ask_if_cold(Action::Many(steps), move |_| said);
    }

    /// Thả ô "Task" từ góc Zét: mở chỗ gõ, điền sẵn điều mà chỗ thả đã nói.
    fn new_task_at(self, what: &Carry, kind: &str, value: &str, lane: Option<Key>) {
        let today = self.today();
        let day_of = |n: &str| n.parse::<i64>().ok().map(|n| add_days(today, n));
        // Đang soạn dở một đếm ngày mà kéo ô "Task" ra thì thứ sắp thêm là một việc.
        if self.draft.with_untracked(|d| d.form != Form::Todo) {
            self.draft.update(|d| d.turn(Form::Todo, today));
        }
        match (kind, lane) {
            ("section", Some(key @ (Key::Section(_) | Key::Loose(_)))) => {
                self.folded.update(|f| {
                    f.remove(value);
                });
                self.write_in(key);
                return;
            }
            ("section", Some(Key::Folder(folder))) => {
                self.seat.set(Some(Seat { folder, section: None }));
                self.draft.update(|d| (d.folder, d.section) = (None, None));
            }
            ("section", Some(Key::Today)) => self.draft.update(|d| d.plan = Some(Plan::on(today))),
            ("section", Some(key)) => {
                let set = self.app.peek(|d| key.draft(d));
                self.draft.update(|d| {
                    if set.priority != Priority::None {
                        d.priority = set.priority;
                    }
                    d.effort = set.effort.or(d.effort);
                    d.plan = set.plan.or(d.plan);
                    if !set.tags.is_empty() {
                        d.tags = set.tags;
                    }
                });
            }
            ("cell", _) => {
                if let Some(spot) = self.aim.get_value() {
                    let (priority, effort) = mark(spot);
                    self.draft.update(|d| (d.priority, d.effort, d.spot) = (priority, Some(effort), Some(spot)));
                }
            }
            ("day", _) => self.draft.update(|d| d.plan = day_of(value).map(Plan::on)),
            ("hour", _) => {
                let mut parts = value.split(':');
                let Some(day) = parts.next().and_then(day_of) else { return };
                let time = parts.next().and_then(|m| self.hour_for(None, what, day, m));
                self.draft.update(|d| (d.plan, d.time, d.until) = (Some(Plan::on(day)), time, None));
            }
            ("board", _) => {
                let by_section = self.group.get_untracked() == Group::Section && self.place.with_untracked(Place::has_sections);
                let cols = matches!(self.look.get_untracked(), Look::Board | Look::List);
                let first = self.lanes.with_untracked(|l| l.first().map(|l| l.key.clone()));
                if by_section && cols && !self.q.with_untracked(|q| !q.trim().is_empty())
                    && let Some(key @ Key::Loose(_)) = first
                {
                    self.write_in(key);
                    return;
                }
            }
            _ => {}
        }
        self.focus_bar();
    }

    /// Mở ô thêm việc ngay trong một nhóm.
    pub fn write_in(self, key: Key) {
        self.inline_text.set(String::new());
        self.inline.set(Some(key));
    }

    /// Bỏ các ô chỉ có nghĩa với việc nhiều lần, dùng khi kể lại ngày của một việc.
    pub fn plain_when(self, t: &blitz_core::Task) -> String {
        fmt::when(&blitz_core::Task { repeat: None::<Repeat>, ..t.clone() }, self.today())
    }
}
