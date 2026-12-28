//! Cả màn Board trong trạng thái mà bản vẽ đặt sẵn: `props={"set": {...}, "phone": true}`.

use super::thing;
use blitz_core::model::{BoardItem, ItemKind, Project};
use blitz_core::{Data, Id, Record, Task};
use board::geo::seat;
use board::prelude::*;
use board::{BoardScreen, Fit, Options, Page, Shelf, Shot, Side, Sketch, State, Tool};
use kit::demo::Props;
use serde_json::Value;

/// Id, tên Project, và các ảnh trong đó: tên và hình.
type Row = (&'static str, &'static str, &'static [(&'static str, &'static str)]);

/// Ảnh mà bản vẽ coi là có sẵn trong thư mục của từng Project.
const SHELVES: [Row; 6] = [
    ("pc", "Your PC", &[("Poster cà phê", "poster"), ("Wireframe đặt bàn", "wire"), ("Hoa văn gốm", "tile"), ("Góc phòng", "plant"), ("Núi sớm", "mountain"), ("Logo gốm", "logo"), ("Ra khơi", "sea")]),
    ("behance", "Behance", &[("Ảnh bìa hồ sơ", "sea")]),
    ("cafe", "App đặt bàn cà phê", &[("Ba màn chính", "wire"), ("Poster ra mắt", "poster"), ("Góc cạnh cửa sổ", "window")]),
    ("gom", "Bộ nhận diện gốm", &[("Bốn phương án logo", "logo"), ("Hoa văn", "tile"), ("Tách men trắng", "cup")]),
    ("figma", "Figma", &[("Wireframe đặt bàn", "wire"), ("Khung logo", "logo"), ("Góc vẽ ở nhà", "desk")]),
    ("study", "Study Case", &[("Trước và sau", "wire")]),
];

fn ratio(art: &str) -> f64 {
    match art {
        "poster" | "window" => 1.29,
        "tile" | "plant" => 1.25,
        "wire" => 0.73,
        "mountain" => 0.71,
        "logo" => 0.92,
        "sea" => 0.79,
        "cup" => 0.83,
        _ => 0.75,
    }
}

/// `set` nằm trên địa chỉ trang. Đọc trước khi dựng app, vì dữ liệu mẫu tùy vào nó.
fn given() -> Value {
    let search = window().location().search().unwrap_or_default();
    let raw = search.trim_start_matches('?').split('&').find_map(|p| p.strip_prefix("props=")).unwrap_or_default().to_owned();
    let text = js_sys::decode_uri_component(&raw).ok().map(String::from).unwrap_or_default();
    serde_json::from_str::<Value>(&text).map(|v| v["set"].clone()).unwrap_or_default()
}

pub fn records() -> Vec<Record> {
    let set = given();
    if set["starter"] == true {
        return demo::boards::first_day();
    }
    let mut out = demo::boards::alone();
    for (i, (id, name, _)) in SHELVES.into_iter().enumerate() {
        out.retain(|r| !matches!(r, Record::Project(p) if p.id == id));
        out.push(Project { id: id.into(), created: Some(1), name: name.into(), order: i as f64, ..Project::default() }.into());
    }
    let start = &set["start"];
    if start.is_object() {
        let items = start["items"].as_array().into_iter().flatten().map(|v| thing(v).item).collect();
        let project = start["project"].as_str().and_then(|name| SHELVES.iter().find(|s| s.1 == name)).map(|s| s.0);
        out.extend(demo::boards::board("new", "du-an", start["title"].as_str().unwrap_or_default(), project, 9, items));
    }
    // Ghi chú đã thành Task.
    for (i, text) in words(&set["turn"]).into_iter().enumerate() {
        let task: Id = format!("m{i}");
        out.push(Task { id: task.clone(), created: Some(1), title: text.clone(), ..Task::default() }.into());
        for r in &mut out {
            if let Record::BoardItem(item) = r && item.text == text {
                *item = BoardItem { kind: ItemKind::Task, task: Some(task.clone()), ..item.clone() };
            }
        }
    }
    out
}

fn words(v: &Value) -> Vec<String> {
    v.as_array().into_iter().flatten().filter_map(|x| x.as_str().map(str::to_owned)).collect()
}

fn leaked(v: &Value, or: &'static str) -> &'static str {
    v.as_str().map_or(or, |s| s.to_owned().leak())
}

fn options(set: &Value) -> Options {
    let (base, pen) = (Options::default(), &set["opt"]["pen"]);
    Options { pen: leaked(&pen["kind"], base.pen), pen_ink: pen["ink"].as_str().map_or(base.pen_ink, str::to_owned), thick: pen["thick"].as_f64().unwrap_or(base.thick), ..base }
}

pub fn show(p: &Props) -> AnyView {
    let (app, set, phone) = (App::here(), given(), p.flag("phone"));
    app.clock.set(demo::boards::wednesday());
    app.paths.set(SHELVES.iter().map(|(id, ..)| (Id::from(*id), String::new())).collect());

    let st = State::new();
    let start = set["start"].is_object();
    let board = if start {
        "new".into()
    } else {
        let name = set["board"].as_str().unwrap_or_default();
        app.peek(|d| d.boards.values().find(|b| b.name == name).map(|b| b.id.clone())).unwrap_or_default()
    };
    st.board.set(board.clone());
    let here = move |d: &Data, text: &str| d.board_items.values().find(|i| (i.text == text || i.id == text) && (board.is_empty() || i.board == board)).map(|i| i.id.clone());
    let ids = |list: Vec<String>| app.peek(|d| list.iter().filter_map(|t| here(d, t)).collect::<Vec<_>>());
    let mut picked = ids(set["sel"].as_str().map(str::to_owned).into_iter().chain(words(&set["many"])).collect());
    if set["side"]["kind"] == "detail" {
        // Xem Task thì thẻ của nó được chọn theo.
        picked.push("the".into());
    }
    st.picked.set(picked);
    st.options.set(options(&set));
    st.saved.set(leaked(&set["saved"], ""));
    st.can.set((set["past"].as_i64().unwrap_or(0) > 0, false));
    let tool = Tool::parse(set["tool"].as_str().unwrap_or("select"));
    st.tool.set(tool);
    if start && set["naming"] != false {
        st.naming.set(Some(set["start"]["title"].as_str().unwrap_or_default().into()));
    }
    let draft = &set["draft"];
    if draft.is_object() {
        st.sketch.set(Sketch::Ink { d: leaked(&draft["d"], "").into(), ink: leaked(&draft["ink"], "").into(), thick: draft["thick"].as_f64().unwrap_or(3.5), fade: 1.0 });
    }
    if set["view"] == "folder" {
        st.page.set(Page::Folder);
        st.folder.set("du-an".into());
    }
    st.shelves.set(
        SHELVES
            .iter()
            .map(|(id, name, shots)| Shelf {
                id: (*id).into(),
                name: (*name).into(),
                shots: shots.iter().map(|(title, art)| Shot { title: (*title).into(), art: (*art).into(), ratio: ratio(art) }).collect(),
                note: String::new(),
                rev: Some(0),
            })
            .collect(),
    );
    let side = &set["side"];
    st.side.set(match side["kind"].as_str() {
        Some("image") => Some(Side::Image),
        Some("task") => Some(Side::Task),
        // "Vẽ 3 phương án" là t1 trên bản vẽ và t4 trong dữ liệu mẫu chung.
        Some("detail") => Some(Side::Detail("t4".into())),
        _ => None,
    });
    if phone {
        st.size.set(board::Size { w: 412.0, h: 718.0, tall: 718.0 });
    } else if st.side.with_untracked(|s| *s == Some(Side::Image)) {
        st.dock.set(false);
    }
    let aimed = &set["aimed"];
    st.aimed.set(aimed["x"].as_f64().zip(aimed["y"].as_f64()).map(|(x, y)| Spot { x, y }));
    // Trên điện thoại vài màn mở ra là thấy rõ đúng mấy món này.
    let aim = ids(words(&set["aim"]));
    if phone && !aim.is_empty() {
        let bar = !st.picked.with_untracked(Vec::is_empty) || st.tool.get_untracked().has_options();
        let room = 718.0 - 84.0 - 10.0 - if bar { 112.0 } else { 0.0 } - 50.0;
        let list: Vec<_> = app.peek(|d| aim.iter().filter_map(|id| Thing::read(d, d.board_items.get(id)?)).map(|t| t.rect()).collect());
        st.camera.set(seat(list, 26.0, 412.0, room));
        st.fit.set(Fit::Free);
    }
    provide_context(st);
    if set["back"] == true {
        // Thử nút lùi của điện thoại: trang mẫu vốn tắt nó đi.
        provide_context(Frame { fake_keys: 0.0, ..Frame::here() });
    }
    if phone && start {
        // Bản vẽ không để con trỏ trong ô tên, vì bàn phím sẽ che nửa màn.
        set_timeout(
            || {
                let _ = document().active_element().and_then(|a| wasm_bindgen::JsCast::dyn_into::<web_sys::HtmlElement>(a).ok()).map(|a| a.blur());
            },
            std::time::Duration::from_millis(60),
        );
    }
    if set["swap"] == true {
        // Thử rời màn rồi quay lại: trang thử bắn sự kiện `swap`.
        let there = RwSignal::new(true);
        window_event_listener_untyped("swap", move |_| there.update(|t| *t = !*t));
        return view! { <Show when=move || there.get()><BoardScreen /></Show> }.into_any();
    }
    view! { <BoardScreen /> }.into_any()
}
