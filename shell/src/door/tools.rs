//! Những việc hệ thống ngoài làm được trong app. Không có xóa hẳn và không có cài đặt.
//!
//! Tên, lời giới thiệu và câu lỗi viết bằng tiếng Anh vì người đọc là AI ở bên kia; người dùng chỉ thấy câu báo trong app.

use crate::home::Home;
use blitz_core::act::{Action, Draft, Edit};
use blitz_core::flow::Flow;
use blitz_core::fmt::{self, fold};
use blitz_core::scene::{PIECES, Scene, TIES};
use blitz_core::time::{add_days, days_between};
use blitz_core::wire::{Done, Oops};
use blitz_core::{Data, Day, Every, Hue, Id, Minute, Plan, Repeat, Status, Task, habits, myself, shape, t};
use serde::de::DeserializeOwned;
use serde_json::{Map, Value, json};

/// Lần đổi vừa rồi, và câu báo cho người dùng.
pub type Did = Option<(Done, String)>;

pub fn all() -> Vec<Value> {
    let text = |note: &str| json!({"type": "string", "description": note});
    let or_null = |note: &str| json!({"type": ["string", "null"], "description": note});
    let one_of = |all: &[&str], note: &str| {
        let all: Vec<Value> = all.iter().map(|x| json!(x)).chain([Value::Null]).collect();
        json!({"type": ["string", "null"], "enum": all, "description": note})
    };
    let ids = |note: &str| json!({"type": "array", "items": {"type": "string"}, "description": note});
    let fields = json!({
        "title": text("Short name of the task."),
        "note": text("Markdown details."),
        "folder_id": or_null("Folder id from list_places. \"inbox\" or null is the Inbox."),
        "section_id": or_null("Section id from list_places. It brings its own folder."),
        "start": or_null("Day to do it, YYYY-MM-DD. Not the deadline."),
        "end": or_null("Last day, for a task that runs several days."),
        "time": or_null("Start time, HH:MM, 24-hour. The app reminds the user at this time. A new task with a time and no start is planned today."),
        "until": or_null("End time, HH:MM, later than time."),
        "deadline": or_null("Day it is due, YYYY-MM-DD. Only when there is a real due date. It has no hour: put the hour in `time` and that day in `start`."),
        "priority": one_of(&["none", "low", "medium", "high"], "Priority."),
        "effort": one_of(&["15m", "1h", "half", "day"], "Work it takes: 15 minutes, 1 hour, half a day, a full day."),
        "repeat": one_of(&["day", "week", "month", "year"], "How often it repeats."),
        "tag_ids": ids("Tag ids from list_places. Replaces all tags of the task."),
    });
    let with = |more: Value| {
        let mut all = fields.as_object().cloned().unwrap_or_default();
        all.extend(more.as_object().cloned().unwrap_or_default());
        Value::Object(all)
    };
    let hues: Vec<&str> = std::iter::once("none").chain(Hue::PICK.iter().map(|h| h.as_str())).collect();
    let step = json!({"type": "object", "required": ["key", "text"], "properties": {
        "key": text("Short unique name that links use."),
        "text": text("What the box says, under 8 words."),
        "shape": {"type": "string", "enum": ["round", "oval", "diamond", "rect"], "description": "oval: start or end. diamond: a question that branches. round: a normal step (default). rect: data or a screen."},
        "hue": {"type": "string", "enum": hues}}});
    let link = json!({"type": "object", "required": ["from", "to"], "properties": {
        "from": text("Key of a step."), "to": text("Key of a step."), "label": text("Short text on the arrow, such as Yes or No.")}});
    let number = |note: &str| json!({"type": "number", "description": note});
    let looks: Vec<&str> = shape::LIBRARY.iter().flat_map(|(_, shapes)| shapes.iter().map(|(look, _)| *look)).collect();
    let piece = json!({"type": "object", "required": ["kind", "x", "y"], "additionalProperties": false, "properties": {
        "key": text("Short unique name that arrows use."),
        "kind": {"type": "string", "enum": ["note", "text", "shape", "frame"], "description": "note: a sticky note, Markdown. text: loose words, good for titles. shape: a box with words. frame: a titled section; every item whose top left corner is inside it belongs to it and moves with it."},
        "text": text("What it says. For a frame, its title."),
        "x": number("Left edge, in pixels."), "y": number("Top edge, in pixels. Down is larger."),
        "w": number("Width. Default: note 180, shape 170, frame 320; text fits its words."),
        "h": number("Height. Items grow taller when their words need it."),
        "hue": {"type": "string", "enum": Hue::PICK.map(|h| h.as_str()), "description": "Colour of a note, shape or frame."},
        "shape": {"type": "string", "enum": looks, "description": "For kind shape. Default: round."},
        "size": number("Font size, for kind text. Default 18; 32 is a good title.")}});
    let arrow = json!({"type": "object", "required": ["from", "to"], "additionalProperties": false, "properties": {
        "from": text("Key of a note or shape."), "to": text("Key of a note or shape.")}});

    vec![
        tool("list_tasks", true, "List tasks, 100 at most unless limit says otherwise. `total` counts every match.", &[], json!({
            "query": text("Only tasks whose title has this text. Vietnamese accents do not matter."),
            "state": {"type": "string", "enum": ["open", "done", "someday"], "description": "Default: open."},
            "folder_id": text("Only this folder. \"inbox\" is the Inbox."),
            "from": text("Only tasks planned on or after this day, YYYY-MM-DD."),
            "to": text("Only tasks planned on or before this day, YYYY-MM-DD."),
            "limit": {"type": "integer", "minimum": 1, "maximum": 500},
        })),
        tool("list_places", true, "List folders with their sections, and tags. Use their ids in other tools.", &[], json!({})),
        tool("add_task", false, "Add a task.", &["title"], with(json!({"parent_id": text("Id of the parent task, to add a sub-task.")}))),
        tool("edit_task", false, "Change a task. Only the fields you send change; null clears a field.", &["id"], with(json!({"id": text("Task id.")}))),
        tool("complete_task", false, "Mark a task done, or open it again.", &["id"], json!({
            "id": text("Task id."), "done": {"type": "boolean", "description": "Default: true."}})),
        tool("list_habits", true, "List habits, with how many times each was done today.", &[], json!({})),
        tool("log_habit", false, "Record that a habit was done once.", &["id"], json!({
            "id": text("Habit id."), "day": text("Day it was done, YYYY-MM-DD. Default: today.")})),
        tool("list_boards", true, "List whiteboards.", &[], json!({})),
        tool("read_board", true, "Read what is on a whiteboard: notes, shapes, arrows and their positions.", &["id"], json!({"id": text("Board id.")})),
        tool("draw_flow", false, "Draw a workflow, user flow or process on a whiteboard. The app places the boxes and arrows by itself, in free space.",
            &["name", "steps", "links"], json!({
            "name": text("Name of the flow."),
            "board_id": text("Board to draw on. Leave out to make a new board."),
            "across": {"type": "boolean", "description": "true: left to right. false: top to bottom (default)."},
            "steps": {"type": "array", "items": step, "maxItems": blitz_core::flow::STEPS},
            "links": {"type": "array", "items": link}})),
        tool("draw_board", false, "Fill a whiteboard with notes, words, shapes, frames and arrows that you place yourself: a mood board, a plan, a canvas. For a process with steps, use draw_flow. \
            Positions only matter relative to each other: the drawing goes to free space on the board. A frame grows around its items, and an item that would cover the one above it is pushed down. Leave about 16 pixels between items and 48 between frames. One undo removes the whole drawing.",
            &["name", "items"], json!({
            "name": text("Name of the board, when a new one is made."),
            "board_id": text("Board to draw on. Leave out to make a new board."),
            "items": {"type": "array", "items": piece, "minItems": 1, "maxItems": PIECES},
            "arrows": {"type": "array", "items": arrow, "maxItems": TIES}})),
        tool("read_profile", true, "Read the user's Profile page (name, contact lines, and blocks such as skills and work) as Markdown, in the same format write_profile takes.", &[], json!({})),
        tool("write_profile", false, "Write blocks on the user's Profile page, for example from their CV. A block with the same title is replaced whole, so call read_profile first and keep what should stay. Other blocks are not touched. Never invent facts about the user.",
            &["markdown"], json!({"markdown": text("Format:\n\
            # Name\nOne line about the user\n- Email: a@example.com\n\
            ## Work\n### Job title, Company\n6/2026 to now\n- What they did\n\
            ## Skills\n- Design: Figma, Prototyping (low, high)\n- Code: Rust\n\
            ## Languages\n- English: fluent\n\
            ## Hobbies\n- Pottery\n\
            Each ## is one block, and how it is written picks its look: ### entries make a timeline, `- Group: a, b` makes chips (a comma inside parentheses does not split), `- Name: words` makes two columns, short bullets make tiles, anything else is text. The name, the line and the contact lines are optional.")})),
    ]
}

fn tool(name: &str, reads: bool, about: &str, needs: &[&str], props: Value) -> Value {
    let shape = json!({"type": "object", "properties": props, "required": needs, "additionalProperties": false});
    let hints = json!({"readOnlyHint": reads, "destructiveHint": false, "openWorldHint": false});
    json!({"name": name, "description": about, "inputSchema": shape, "annotations": hints})
}

pub fn run(home: &mut Home, name: &str, args: &Value) -> Result<(Value, Did), Oops> {
    let empty = Map::new();
    let args = match args {
        Value::Null => &empty,
        Value::Object(o) => o,
        _ => return no("`arguments` must be an object"),
    };
    check(name, args)?;
    let args = Args(args);
    match name {
        "list_tasks" => Ok((tasks(home.data(), &args)?, None)),
        "list_places" => Ok((places(home.data()), None)),
        "add_task" => add(home, &args),
        "edit_task" => edit(home, &args),
        "complete_task" => complete(home, &args),
        "list_habits" => Ok((list_habits(home), None)),
        "log_habit" => log_habit(home, &args),
        "list_boards" => Ok((boards(home.data()), None)),
        "read_board" => Ok((board(home.data(), args.need("id")?)?, None)),
        "draw_flow" => draw(home, &args),
        "draw_board" => stage(home, &args),
        "read_profile" => Ok((profile(home.data()), None)),
        "write_profile" => write_profile(home, &args),
        _ => no("Unknown tool"),
    }
}

fn no<T>(why: impl Into<String>) -> Result<T, Oops> {
    Err(Oops(why.into()))
}

/// Viết sai tên một ô thì báo ngay: lặng lẽ bỏ qua thì bên kia tưởng đã đổi được.
fn check(name: &str, args: &Map<String, Value>) -> Result<(), Oops> {
    let all = all();
    let Some(shape) = all.iter().find(|t| t["name"] == name).map(|t| &t["inputSchema"]) else { return no("Unknown tool") };
    if let Some(odd) = args.keys().find(|k| shape["properties"].get(k.as_str()).is_none()) {
        return no(format!("Unknown argument `{odd}`"));
    }
    let missing = shape["required"].as_array().into_iter().flatten().filter_map(Value::as_str).find(|k| !args.contains_key(*k));
    missing.map_or(Ok(()), |k| no(format!("Missing argument `{k}`")))
}

struct Args<'a>(&'a Map<String, Value>);

impl<'a> Args<'a> {
    fn has(&self, key: &str) -> bool {
        self.0.contains_key(key)
    }

    /// `None` là không gửi, hoặc gửi `null`.
    fn text(&self, key: &str) -> Result<Option<&'a str>, Oops> {
        match self.0.get(key) {
            None | Some(Value::Null) => Ok(None),
            Some(Value::String(s)) => Ok(Some(s.trim())),
            Some(_) => no(format!("`{key}` must be a string")),
        }
    }

    fn need(&self, key: &str) -> Result<&'a str, Oops> {
        self.text(key)?.filter(|s| !s.is_empty()).ok_or_else(|| Oops(format!("Missing argument `{key}`")))
    }

    fn flag(&self, key: &str) -> Result<Option<bool>, Oops> {
        match self.0.get(key) {
            None | Some(Value::Null) => Ok(None),
            Some(Value::Bool(b)) => Ok(Some(*b)),
            Some(_) => no(format!("`{key}` must be true or false")),
        }
    }

    fn day(&self, key: &str) -> Result<Option<Day>, Oops> {
        let read = |s: &str| s.parse::<Day>().map_err(|_| Oops(format!("`{key}` must be a real day, YYYY-MM-DD")));
        self.text(key)?.map(read).transpose()
    }

    fn minute(&self, key: &str) -> Result<Option<Minute>, Oops> {
        self.text(key)?.map(|s| fmt::parse_time(s).ok_or_else(|| Oops(format!("`{key}` must be a time, HH:MM")))).transpose()
    }

    /// Một chữ trong danh sách cho sẵn, đúng tên mà `core` dùng khi lưu.
    fn word<T: DeserializeOwned>(&self, key: &str) -> Result<Option<T>, Oops> {
        let read = |s: &str| serde_json::from_value(json!(s)).map_err(|_| Oops(format!("`{key}` cannot be \"{s}\"")));
        self.text(key)?.map(read).transpose()
    }

    fn tags(&self, data: &Data) -> Result<Vec<Id>, Oops> {
        let all = match self.0.get("tag_ids") {
            None | Some(Value::Null) => return Ok(vec![]),
            Some(all) => all.as_array().ok_or_else(|| Oops("`tag_ids` must be a list".into()))?,
        };
        let mut out: Vec<Id> = vec![];
        for id in all {
            let id = id.as_str().filter(|id| data.live_tags().iter().any(|t| t.id == *id));
            let id = id.ok_or_else(|| Oops("`tag_ids` has an id that is not in list_places".into()))?;
            if !out.iter().any(|o| o == id) {
                out.push(id.into());
            }
        }
        Ok(out)
    }

    /// Thư mục và Section. Section thì kéo theo thư mục của nó.
    fn place(&self, data: &Data) -> Result<(Option<Id>, Option<Id>), Oops> {
        let folder = self.text("folder_id")?.filter(|f| *f != "inbox");
        if let Some(f) = folder.filter(|f| !data.live_folders().iter().any(|x| x.id == *f)) {
            return no(format!("No folder has id \"{f}\""));
        }
        let Some(section) = self.text("section_id")? else { return Ok((folder.map(Id::from), None)) };
        let real = data.sections.get(section).filter(|s| s.trashed.is_none());
        let real = real.filter(|s| !self.has("folder_id") || s.folder.as_deref() == folder);
        let real = real.ok_or_else(|| Oops(format!("No section there has id \"{section}\"")))?;
        Ok((real.folder.clone(), Some(real.id.clone())))
    }

    fn task<'d>(&self, data: &'d Data, key: &str) -> Result<&'d Task, Oops> {
        let id = self.need(key)?;
        data.tasks.get(id).filter(|t| t.trashed.is_none()).ok_or_else(|| Oops(format!("No task has id \"{id}\"")))
    }
}

fn told(data: &Data, t: &Task) -> Value {
    let state = match t.status {
        _ if t.is_done() => "done",
        Status::Open => "open",
        Status::Someday => "someday",
        Status::Dropped => "dropped",
    };
    let mut v = json!({
        "id": t.id,
        "title": t.title,
        "note": (!t.note.is_empty()).then_some(&t.note),
        "state": state,
        "parent_id": t.parent,
        "folder_id": data.folder_of(t),
        "folder": data.folder_name(data.folder_of(t)),
        "section_id": data.section_of(t),
        "start": t.plan.map(|p| p.start),
        "end": t.plan.filter(|p| p.end != p.start).map(|p| p.end),
        "time": t.time.map(fmt::hhmm),
        "until": t.until.map(fmt::hhmm),
        "deadline": t.deadline,
        "priority": t.priority,
        "effort": t.known_effort(),
        "repeat": t.repeat.as_ref().map(|r| r.every),
        "tag_ids": t.tags,
    });
    if let Some(o) = v.as_object_mut() {
        o.retain(|_, v| !v.is_null());
    }
    v
}

fn tasks(data: &Data, args: &Args) -> Result<Value, Oops> {
    let limit = match args.0.get("limit") {
        None | Some(Value::Null) => 100,
        Some(n) => n.as_u64().filter(|n| (1..=500).contains(n)).ok_or_else(|| Oops("`limit` must be 1 to 500".into()))? as usize,
    };
    let state = args.text("state")?.unwrap_or("open");
    let is: fn(&Task) -> bool = match state {
        "open" => Task::is_open,
        "done" => Task::is_done,
        "someday" => |t: &Task| t.status == Status::Someday,
        _ => return no("`state` must be open, done or someday"),
    };
    let query = args.text("query")?.map(fold).unwrap_or_default();
    let folder = match args.text("folder_id")? {
        None => None,
        Some(_) => Some(args.place(data)?.0),
    };
    let (from, to) = (args.day("from")?, args.day("to")?);
    let fits = |t: &&Task| {
        is(t)
            && (query.is_empty() || fold(&t.title).contains(&query))
            && folder.as_ref().is_none_or(|f| data.folder_of(t) == f.as_deref())
            && from.is_none_or(|d| t.plan.is_some_and(|p| p.end >= d))
            && to.is_none_or(|d| t.plan.is_some_and(|p| p.start <= d))
    };
    let mut all: Vec<&Task> = data.live_tasks().filter(fits).collect();
    match state {
        "done" => all.sort_by_key(|t| std::cmp::Reverse(t.done_at)),
        _ => all.sort_by(|a, b| {
            let key = |t: &Task| (t.plan.is_none(), t.plan.map(|p| p.start), t.time);
            key(a).cmp(&key(b)).then(a.order.total_cmp(&b.order))
        }),
    }
    let shown: Vec<Value> = all.iter().take(limit).map(|t| told(data, t)).collect();
    Ok(json!({"total": all.len(), "tasks": shown}))
}

fn places(data: &Data) -> Value {
    let sections = |folder: Option<&str>| -> Vec<Value> { data.sections_of(folder).iter().map(|s| json!({"id": s.id, "name": s.name})).collect() };
    let inbox = json!({"id": "inbox", "name": data.folder_name(None), "sections": sections(None)});
    let folders = data.live_folders().into_iter().map(|f| json!({"id": f.id, "name": f.name, "sections": sections(Some(&f.id))}));
    let tags: Vec<Value> = data.live_tags().iter().map(|t| json!({"id": t.id, "name": t.name})).collect();
    json!({"folders": std::iter::once(inbox).chain(folders).collect::<Vec<_>>(), "tags": tags})
}

/// Ngày định làm, từ ô `start` và `end`. `old` là ngày đang có, để dời một việc nhiều ngày mà giữ nguyên độ dài.
fn plan(args: &Args, old: Option<Plan>) -> Result<Option<Plan>, Oops> {
    let (start, end) = (args.day("start")?, args.day("end")?);
    let first = if args.has("start") { start } else { old.map(|p| p.start) };
    let Some(first) = first else {
        return if end.is_some() { no("`end` needs `start`") } else { Ok(None) };
    };
    let last = match (end, old) {
        (Some(end), _) => end,
        (None, Some(old)) if !args.has("end") => add_days(first, old.days() - 1),
        _ => first,
    };
    match days_between(first, last) {
        0..=366 => Ok(Some(Plan { start: first, end: last })),
        _ => no("`end` must be 0 to 366 days after `start`"),
    }
}

/// Giờ kết thúc phải sau giờ bắt đầu.
fn hours(start: Option<Minute>, until: Option<Minute>) -> Result<(), Oops> {
    match until {
        Some(b) if start.is_none_or(|a| b <= a) => no("`until` needs an earlier `time`"),
        _ => Ok(()),
    }
}

fn add(home: &mut Home, args: &Args) -> Result<(Value, Did), Oops> {
    let data = home.data();
    let (mut folder, mut section) = args.place(data)?;
    let parent = match args.has("parent_id") {
        true => Some(args.task(data, "parent_id")?),
        false => None,
    };
    if let Some(p) = parent {
        (folder, section) = (p.folder.clone(), p.section.clone());
    }
    let (time, until) = (args.minute("time")?, args.minute("until")?);
    hours(time, until)?;
    let title = args.need("title")?.to_owned();
    let draft = Draft {
        title: title.clone(),
        note: args.text("note")?.unwrap_or_default().into(),
        folder,
        section,
        parent: parent.map(|p| p.id.clone()),
        priority: args.word("priority")?.unwrap_or_default(),
        effort: args.word("effort")?,
        plan: plan(args, None)?,
        time,
        until,
        deadline: args.day("deadline")?,
        repeat: args.word::<Every>("repeat")?.map(Repeat::every),
        tags: args.tags(data)?,
        ..Draft::default()
    };
    let done = home.act(Action::Add(draft))?;
    let new = done.reply.made.first().and_then(|id| home.data().tasks.get(id)).map(|t| told(home.data(), t));
    Ok((json!({"task": new}), Some((done, t!("Hệ thống ngoài vừa thêm “{title}”", title)))))
}

fn edit(home: &mut Home, args: &Args) -> Result<(Value, Did), Oops> {
    let data = home.data();
    let t = args.task(data, "id")?;
    let (id, name) = (t.id.clone(), t.title.clone());
    let mut edits: Vec<Edit> = vec![];
    if args.has("title") {
        edits.push(Edit::Title(args.need("title")?.into()));
    }
    if args.has("note") {
        edits.push(Edit::Note(args.text("note")?.unwrap_or_default().into()));
    }
    if args.has("start") || args.has("end") {
        edits.push(Edit::Plan(plan(args, t.plan)?));
    }
    if args.has("time") || args.has("until") {
        let time = if args.has("time") { args.minute("time")? } else { t.time };
        let until = args.minute("until")?;
        hours(time, until)?;
        edits.push(Edit::Time(time, until));
    }
    if args.has("deadline") {
        edits.push(Edit::Deadline(args.day("deadline")?));
    }
    if args.has("priority") {
        edits.push(Edit::Priority(args.word("priority")?.unwrap_or_default()));
    }
    if let Some(effort) = args.word("effort")? {
        edits.push(Edit::Effort(effort));
    }
    if args.has("repeat") {
        edits.push(Edit::Repeat(args.word::<Every>("repeat")?.map(Repeat::every)));
    }
    if args.has("folder_id") || args.has("section_id") {
        let (folder, section) = match args.has("folder_id") || args.text("section_id")?.is_some() {
            true => args.place(data)?,
            // Chỉ bỏ Section thì vẫn ở lại thư mục cũ.
            false => (data.folder_of(t).map(Id::from), None),
        };
        edits.push(Edit::Place { folder, section });
    }
    if args.has("tag_ids") {
        edits.push(Edit::Tags(args.tags(data)?));
    }
    if edits.is_empty() {
        return no("Send at least one field to change");
    }
    let done = home.act(Action::Edit { ids: vec![id.clone()], edits })?;
    let new = home.data().tasks.get(&id).map(|t| told(home.data(), t));
    Ok((json!({"task": new}), Some((done, t!("Hệ thống ngoài vừa sửa “{name}”", name)))))
}

fn complete(home: &mut Home, args: &Args) -> Result<(Value, Did), Oops> {
    let t = args.task(home.data(), "id")?;
    let (id, name, want) = (t.id.clone(), t.title.clone(), args.flag("done")?.unwrap_or(true));
    if want == t.is_done() {
        return Ok((json!({"task": told(home.data(), t)}), None));
    }
    let (action, said) = match want {
        true if !t.is_open() => return no("Only an open task can be completed"),
        true => (Action::Done { id: id.clone(), on: None }, t!("Hệ thống ngoài vừa đánh dấu xong “{name}”", name)),
        false => (Action::Undone { id: id.clone() }, t!("Hệ thống ngoài vừa mở lại “{name}”", name)),
    };
    let done = home.act(action)?;
    let new = home.data().tasks.get(&id).map(|t| told(home.data(), t));
    let xp: i64 = done.reply.gains.iter().map(|g| g.0).sum();
    Ok((json!({"task": new, "xp": xp, "next": done.reply.next}), Some((done, said))))
}

fn list_habits(home: &Home) -> Value {
    let (data, today) = (home.data(), home.clock().today());
    let one = |h: &blitz_core::Habit| {
        json!({
            "id": h.id, "name": h.name, "done_today": habits::times_on(data, &h.id, today), "daily_goal": h.per_day(),
            "weekly_goal": h.weekly_goal, "weekdays": h.weekdays, "streak": habits::streak(data, h, today).long, "settled": h.settled.is_some(),
        })
    };
    json!({"today": today, "habits": data.live_habits().into_iter().map(one).collect::<Vec<_>>()})
}

fn log_habit(home: &mut Home, args: &Args) -> Result<(Value, Did), Oops> {
    let (id, today) = (args.need("id")?, home.clock().today());
    let name = home.data().live_habits().iter().find(|h| h.id == id).map(|h| h.name.clone());
    let name = name.ok_or_else(|| Oops(format!("No habit has id \"{id}\"")))?;
    let on = args.day("day")?;
    if on.is_some_and(|d| d > today) {
        return no("`day` cannot be in the future");
    }
    let done = home.act(Action::Press { habit: id.into(), amount: Default::default(), on })?;
    let times = habits::times_on(home.data(), id, on.unwrap_or(today));
    Ok((json!({"name": name, "times_that_day": times}), Some((done, t!("Hệ thống ngoài vừa ghi một lần “{name}”", name)))))
}

fn boards(data: &Data) -> Value {
    let all = data.live_board_folders().into_iter().flat_map(|f| {
        data.boards_in(&f.id).into_iter().map(move |b| json!({"id": b.id, "name": b.name, "folder": f.name, "items": data.items_of(&b.id).len()}))
    });
    json!({"boards": all.collect::<Vec<_>>()})
}

fn board(data: &Data, id: &str) -> Result<Value, Oops> {
    let b = data.boards.get(id).filter(|b| b.trashed.is_none()).ok_or_else(|| Oops(format!("No board has id \"{id}\"")))?;
    let items = data.items_of(id);
    let one = |i: &&blitz_core::BoardItem| {
        let mut v = json!({
            "id": i.id, "kind": i.kind, "text": (!i.text.is_empty()).then_some(&i.text), "x": i.x.round(), "y": i.y.round(),
            "w": (i.w > 0.0).then_some(i.w.round()), "h": (i.h > 0.0).then_some(i.h.round()), "frame_id": i.frame, "task_id": i.task,
            "from": i.from, "to": i.to,
        });
        if let Some(o) = v.as_object_mut() {
            o.retain(|_, v| !v.is_null());
        }
        v
    };
    Ok(json!({"id": b.id, "name": b.name, "total": items.len(), "items": items.iter().take(300).map(one).collect::<Vec<_>>()}))
}

/// Board để vẽ lên. `None` là tạo board mới.
fn onto(args: &Args) -> Result<Option<Id>, Oops> {
    Ok(args.text("board_id")?.filter(|b| !b.is_empty()).map(Id::from))
}

fn draw(home: &mut Home, args: &Args) -> Result<(Value, Did), Oops> {
    let board = onto(args)?;
    let flow: Flow = serde_json::from_value(Value::Object(args.0.clone())).map_err(|e| Oops(format!("Wrong shape: {e}")))?;
    let name = args.need("name")?.to_owned();
    // Đường nối gọi sai tên thì sơ đồ thiếu mũi tên mà bên kia không biết.
    let known = |key: &str| flow.steps.iter().any(|s| s.key.trim() == key.trim());
    if let Some(w) = flow.links.iter().find(|w| !known(&w.from) || !known(&w.to)) {
        return no(format!("The link \"{}\" to \"{}\" names a step that is not in `steps`", w.from, w.to));
    }
    let done = home.act(Action::Draw { flow, board })?;
    let at = done.reply.drawn.first().cloned().unwrap_or_default();
    Ok((json!({"board_id": at.0, "frame_id": at.1}), Some((done, t!("Hệ thống ngoài vừa vẽ “{name}” lên Board", name)))))
}

fn stage(home: &mut Home, args: &Args) -> Result<(Value, Did), Oops> {
    let (board, name) = (onto(args)?, args.need("name")?.to_owned());
    let mut body = args.0.clone();
    body.remove("board_id");
    let scene: Scene = serde_json::from_value(Value::Object(body)).map_err(|e| Oops(format!("Wrong shape: {e}")))?;
    if scene.items.is_empty() || scene.items.len() > PIECES || scene.arrows.len() > TIES {
        return no(format!("`items` must have 1 to {PIECES} items, and `arrows` {TIES} at most"));
    }
    if let Some(p) = scene.items.iter().find(|p| !p.shape.is_empty() && shape::known(&p.shape) != p.shape) {
        return no(format!("`shape` cannot be \"{}\"", p.shape));
    }
    // Mũi tên gọi sai tên, hay tên trùng nhau, thì hình thiếu mũi tên hoặc nối nhầm mà bên kia không biết.
    let one = |key: &str| !key.trim().is_empty() && scene.items.iter().filter(|p| p.key.trim() == key.trim()).map(|p| p.takes_arrows()).collect::<Vec<_>>() == [true];
    if let Some(w) = scene.arrows.iter().find(|w| !one(&w.from) || !one(&w.to)) {
        return no(format!("The arrow \"{}\" to \"{}\" must join two notes or shapes, each with its own key in `items`", w.from, w.to));
    }
    let done = home.act(Action::Stage { scene, board })?;
    let at = done.reply.drawn.first().cloned().unwrap_or_default();
    Ok((json!({"board_id": at.0}), Some((done, t!("Hệ thống ngoài vừa vẽ “{name}” lên Board", name)))))
}

fn profile(data: &Data) -> Value {
    let ids: Vec<Id> = myself::exports(data).into_iter().map(|s| s.block.id).collect();
    json!({"markdown": myself::write(data, &ids)})
}

fn write_profile(home: &mut Home, args: &Args) -> Result<(Value, Did), Oops> {
    let page = myself::read(args.need("markdown")?);
    if page == myself::Page::default() {
        return no("Found nothing to write. Each block starts with a line like `## Skills`");
    }
    let blocks = myself::preview(home.data(), &page).parts;
    let told: Vec<Value> = blocks.iter().map(|(p, old)| json!({"title": p.title, "kind": p.kind, "replaced": old})).collect();
    let action = myself::take(home.data(), &page);
    let done = home.act(action)?;
    let said = match told.len() {
        0 => t!("Hệ thống ngoài vừa sửa phần đầu trang Profile").into(),
        n => t!("Hệ thống ngoài vừa viết {n} khối vào Profile", n),
    };
    Ok((json!({"blocks": told}), Some((done, said))))
}

#[cfg(test)]
mod tests {
    use super::*;
    use blitz_core::{Folder, Habit, Section, Tag};

    /// Thư mục tạm đứng trước, để dữ liệu được đóng rồi thư mục mới bị xóa.
    fn home(name: &str) -> (impl Drop, Home) {
        struct Gone(std::path::PathBuf);
        impl Drop for Gone {
            fn drop(&mut self) {
                let _ = std::fs::remove_dir_all(&self.0);
            }
        }
        let dir = std::env::temp_dir().join(format!("blitz-cua-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let mut home = Home::open(&dir, &dir.join("backups")).unwrap();
        let all = vec![
            Folder { id: "f".into(), name: "Công ty".into(), ..Folder::default() }.into(),
            Section { id: "s".into(), name: "Tuần này".into(), folder: Some("f".into()), ..Section::default() }.into(),
            Tag { id: "t".into(), name: "Khách".into(), ..Tag::default() }.into(),
            Habit { id: "h".into(), name: "Đọc sách".into(), ..Habit::default() }.into(),
        ];
        home.act(Action::Save(all)).unwrap();
        (Gone(dir), home)
    }

    fn did(home: &mut Home, name: &str, args: Value) -> Value {
        let (v, did) = run(home, name, &args).unwrap();
        assert!(did.is_some_and(|(done, said)| !done.reply.batch.is_empty() && !said.is_empty()), "{name}");
        v
    }

    fn seen(home: &mut Home, name: &str, args: Value) -> Value {
        let (v, did) = run(home, name, &args).unwrap();
        assert!(did.is_none());
        v
    }

    #[test]
    fn a_task_is_added_found_changed_and_done() {
        let (_gone, mut home) = home("viec");
        let new = did(&mut home, "add_task", json!({"title": "Gọi khách", "section_id": "s", "start": "2027-01-04", "end": "2027-01-06",
            "time": "09:00", "until": "10:30", "priority": "high", "effort": "1h", "tag_ids": ["t"]}));
        let id = new["task"]["id"].clone();
        assert_eq!((&new["task"]["folder_id"], &new["task"]["section_id"], &new["task"]["until"]), (&json!("f"), &json!("s"), &json!("10:30")));

        let found = seen(&mut home, "list_tasks", json!({"query": "goi khach", "folder_id": "f", "from": "2027-01-06", "to": "2027-01-10"}));
        assert_eq!((&found["total"], &found["tasks"][0]["id"]), (&json!(1), &id));
        assert_eq!(seen(&mut home, "list_tasks", json!({"folder_id": "inbox"}))["total"], 0);

        // Dời ngày thì giữ nguyên độ dài, `null` là bỏ, ô không gửi thì không đổi.
        let now = did(&mut home, "edit_task", json!({"id": id, "start": "2027-02-01", "time": null, "folder_id": null, "tag_ids": []}))["task"].clone();
        assert_eq!((&now["start"], &now["end"], &now["priority"]), (&json!("2027-02-01"), &json!("2027-02-03"), &json!("high")));
        assert!(now.get("time").is_none() && now.get("folder_id").is_none() && now["tag_ids"] == json!([]));

        assert_eq!(did(&mut home, "complete_task", json!({"id": id}))["task"]["state"], "done");
        assert_eq!(seen(&mut home, "complete_task", json!({"id": id}))["task"]["state"], "done");
        assert_eq!(did(&mut home, "complete_task", json!({"id": id, "done": false}))["task"]["state"], "open");
    }

    #[test]
    fn a_wrong_value_is_told_and_changes_nothing() {
        let (_gone, mut home) = home("sai");
        for (name, args) in [
            ("add_task", json!({})),
            ("add_task", json!({"title": " "})),
            ("add_task", json!({"title": "a", "due": "2027-01-01"})),
            ("add_task", json!({"title": "a", "start": "2027-02-31"})),
            ("add_task", json!({"title": "a", "end": "2027-01-01"})),
            ("add_task", json!({"title": "a", "until": "10:00"})),
            ("add_task", json!({"title": "a", "priority": "urgent"})),
            ("add_task", json!({"title": "a", "folder_id": "x"})),
            ("add_task", json!({"title": "a", "folder_id": null, "section_id": "s"})),
            ("add_task", json!({"title": "a", "tag_ids": ["x"]})),
            ("edit_task", json!({"id": "x", "title": "a"})),
            ("log_habit", json!({"id": "h", "day": "2999-01-01"})),
            ("read_board", json!({"id": "x"})),
            ("draw_flow", json!({"name": "a", "steps": [{"key": "a", "text": "A"}], "links": [{"from": "a", "to": "b"}]})),
            ("draw_flow", json!({"name": "a", "steps": [], "links": []})),
            ("draw_board", json!({"name": "a", "items": []})),
            ("draw_board", json!({"name": "a", "items": [{"kind": "note", "text": "a"}]})),
            ("draw_board", json!({"name": "a", "items": [{"kind": "photo", "x": 0, "y": 0}]})),
            ("draw_board", json!({"name": "a", "items": [{"kind": "note", "x": 0, "y": 0, "color": "red"}]})),
            ("draw_board", json!({"name": "a", "items": [{"kind": "shape", "x": 0, "y": 0, "shape": "cloudy"}]})),
            ("draw_board", json!({"name": "a", "items": [{"key": "a", "kind": "note", "x": 0, "y": 0}, {"key": "b", "kind": "text", "x": 0, "y": 200}], "arrows": [{"from": "a", "to": "b"}]})),
            ("write_profile", json!({"markdown": " "})),
            ("empty_trash", json!({})),
        ] {
            assert!(run(&mut home, name, &args).is_err(), "{name} {args}");
        }
        assert!(home.data().tasks.is_empty() && home.data().boards.is_empty() && home.data().completions.is_empty());
    }

    #[test]
    fn habits_places_and_boards_can_be_read_and_used() {
        let (_gone, mut home) = home("khac");
        assert_eq!(did(&mut home, "log_habit", json!({"id": "h"}))["times_that_day"], 1);
        assert_eq!(seen(&mut home, "list_habits", json!({}))["habits"][0]["done_today"], 1);
        let places = seen(&mut home, "list_places", Value::Null);
        assert_eq!((&places["folders"][1]["sections"][0]["id"], &places["tags"][0]["name"]), (&json!("s"), &json!("Khách")));
        let steps = json!([{"key": "a", "text": "Mở app", "shape": "oval"}, {"key": "b", "text": "Đăng nhập"}]);
        let at = did(&mut home, "draw_flow", json!({"name": "Đăng nhập", "steps": steps, "links": [{"from": "a", "to": "b"}]}));
        let board = seen(&mut home, "read_board", json!({"id": at["board_id"]}));
        assert_eq!((&board["total"], &board["items"][0]["id"]), (&json!(4), &at["frame_id"]));
        assert_eq!(seen(&mut home, "list_boards", json!({}))["boards"][0]["name"], "Đăng nhập");
    }

    #[test]
    fn a_whole_board_is_placed_as_asked() {
        let (_gone, mut home) = home("bang");
        let items = json!([{"kind": "frame", "text": "Màu", "x": 0, "y": 0, "w": 420, "h": 200, "hue": "grape"},
            {"key": "a", "kind": "note", "text": "Ấm", "x": 24, "y": 40, "hue": "coral"}, {"key": "b", "kind": "shape", "text": "Chốt", "x": 600, "y": 40, "shape": "oval"}]);
        let at = did(&mut home, "draw_board", json!({"name": "Moodboard", "items": items, "arrows": [{"from": "a", "to": "b"}]}));
        let board = seen(&mut home, "read_board", json!({"id": at["board_id"]}));
        let all = &board["items"];
        assert_eq!((&board["name"], &board["total"], &all[1]["frame_id"], &all[3]["to"]), (&json!("Moodboard"), &json!(4), &all[0]["id"], &all[2]["id"]));
        assert_eq!(all[2]["x"].as_f64().unwrap() - all[1]["x"].as_f64().unwrap(), 576.0);
        did(&mut home, "draw_board", json!({"name": "Thêm", "board_id": at["board_id"], "items": [{"kind": "text", "text": "Nháp", "x": 0, "y": 0}]}));
        assert_eq!(seen(&mut home, "read_board", json!({"id": at["board_id"]}))["total"], 5);
    }

    #[test]
    fn a_profile_is_written_from_markdown_and_read_back() {
        let (_gone, mut home) = home("toi");
        let md = "# An\nVẽ app\n## Đồ nghề\n- Design: Figma, Prototyping (low, high)\n## Nơi đã làm\n### Thiết kế, Quán Gió\n2026";
        let new = did(&mut home, "write_profile", json!({"markdown": md}));
        assert_eq!((&new["blocks"][0]["kind"], &new["blocks"][1]["kind"], &new["blocks"][0]["replaced"]), (&json!("chips"), &json!("stops"), &json!(false)));
        let again = did(&mut home, "write_profile", json!({"markdown": "## Đồ nghề\n- Design: Figma"}));
        assert_eq!(again["blocks"][0]["replaced"], true);
        let now = seen(&mut home, "read_profile", json!({}));
        let now = now["markdown"].as_str().unwrap();
        assert!(now.starts_with("# An\n") && now.contains("### Thiết kế, Quán Gió") && !now.contains("Prototyping"), "{now}");
    }

    #[test]
    fn every_tool_in_the_list_is_really_there() {
        let (_gone, mut home) = home("du");
        for t in all() {
            let why = run(&mut home, t["name"].as_str().unwrap(), &json!({})).err().map(|e| e.0).unwrap_or_default();
            assert!(!why.contains("Unknown tool"), "{t}");
        }
    }
}
