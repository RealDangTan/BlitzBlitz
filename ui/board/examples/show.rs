//! Trang trưng bày của `board`: `bash .tools/show.sh board`, rồi `node .tools/pw/same.mjs board NoteBar Whiteboard`.
//! Dữ liệu mẫu của bản vẽ nằm ở đây và trong `demo::boards`, không nằm trong component.
#![recursion_limit = "512"]

use blitz_core::model::{BoardItem, ItemKind};
use blitz_core::{Form, Hue, Spot, Tag};
use board::prelude::*;
use kit::demo::{Props, run_on};
use serde_json::{Value, json};

#[path = "whole/screen.rs"]
mod whole;

fn show(name: &str, p: &Props) -> Option<AnyView> {
    let p = p.clone();
    let phone = p.flag("phone");
    Some(match name {
        "BoardScreen" => whole::show(&p),
        "BoardCard" => view! {
            <BoardCard title=p.text("title") note=p.text("note") place=p.text("place") place_icon=p.text("placeIcon") items=things(&p) fresh=p.flag("fresh") cloud=p.flag("cloud") lifted=p.flag("lifted") menu_open=p.flag("menuOpen") on_open=p.on("onOpen") on_menu=p.on("onMenu") phone=phone />
        }
        .into_any(),
        "BoardThumb" => view! { <BoardThumb items=things(&p) /> }.into_any(),
        "FlowBox" => view! {
            <FlowBox text=p.text("text") hue=p.word("hue") shape=p.word("shape") height=p.num("height") on_text=p.on("onText") on_blur=p.on("onBlur") />
        }
        .into_any(),
        "InkDot" => view! { <InkDot ink=p.text("ink") on=p.flag("on") on_press=p.on("onPress") phone=phone /> }.into_any(),
        "InkRow" => view! { <InkRow ink=p.text("ink") on_pick=p.on("onPick") phone=phone /> }.into_any(),
        "KeyGuide" => view! { <KeyGuide groups=board::key_guide()[1..].to_vec() /> }.into_any(),
        "LinkedTask" => view! {
            <LinkedTask title=p.text("title") folder=p.text("folder") priority=p.word("priority") done=p.flag("done") form={p.json::<Form>("form").unwrap_or_default()} hue=p.word("hue") icon=p.text("icon") when=p.text("when") rings=p.flag("rings") due=p.text("due") near=p.flag("near") steps=p.text("steps") tags=tags(&p) on_tick=p.on("onTick") />
        }
        .into_any(),
        "ManyBar" => view! {
            <ManyBar count=p.num("count") notes=p.num("notes") place=p.text("place") place_icon=p.text("placeIcon") place_hue=p.word("placeHue") point=p.word("point") tip=p.text("tip") phone=phone wide=p.num("wide") />
        }
        .into_any(),
        "MoodFrame" => view! {
            <MoodFrame title=p.text("title") hue=p.word("hue") height=p.num("height") on_text=p.on("onText") on_blur=p.on("onBlur") />
        }
        .into_any(),
        "NoteBar" => view! {
            <NoteBar hue=p.word("hue") color=p.flag("color") inks=p.flag("inks") ink=p.text("ink") picking=p.flag("picking") task=p.word("task") place=p.text("place") place_icon=p.text("placeIcon") place_hue=p.word("placeHue") point=p.word("point") tip=p.text("tip") phone=phone wide=p.num("wide") />
        }
        .into_any(),
        "OptButton" => view! { <OptButton art=p.word("art") label=p.text("label") on=p.flag("on") on_press=p.on("onPress") /> }.into_any(),
        "PhotoDrop" => view! { <PhotoDrop phone=phone /> }.into_any(),
        "PicPick" => view! { <PicPick title=p.text("title") art=p.text("art") note=p.text("note") on=p.flag("on") on_press=p.on("onPress") /> }.into_any(),
        "PresetTile" => view! {
            <PresetTile label=p.text("label") hint=p.text("hint") hue=p.word("hue") items=things(&p) on_press=p.on("onPress") phone=phone />
        }
        .into_any(),
        "SelectFrame" => view! {
            <SelectFrame grips=p.flag("grips") sides=p.word("sides") ports=p.text("ports") w=p.text("w") h=p.text("h") many=p.flag("many") radius=p.num("radius") phone=phone few=p.flag("few") />
        }
        .into_any(),
        "SidePanel" => side_panel(&p),
        "TaskPick" => view! {
            <TaskPick title=p.text("title") priority=p.word("priority") date=p.text("date") on=p.flag("on") selected=p.flag("selected") on_press=p.on("onPress") />
        }
        .into_any(),
        _ => return None,
    })
}

/// Bản vẽ đặt sẵn vài thứ vào bảng khi nơi gọi không đưa gì, và chỉ ở bản máy tính.
fn side_panel(p: &Props) -> AnyView {
    let full = !p.flag("phone") && !p.flag("bare");
    view! {
        <SidePanel title=p.text("title") bare=p.flag("bare") foot=p.text("foot") link=p.text("link") on_close=p.on("onClose") phone=p.flag("phone") tall=p.text("tall")>
            {full.then(|| view! {
                <PhotoDrop />
                <SearchField hint="Tìm ảnh" />
                <div style="display: grid; grid-template-columns: 1fr 1fr; gap: 12px">
                    <PicPick />
                    <PicPick title="Ra khơi" art="sea" on=true />
                </div>
            })}
        </SidePanel>
    }
    .into_any()
}

/// Tag trên bản vẽ gọi tên là `title`.
fn tags(p: &Props) -> Vec<Tag> {
    let one = |v: &Value| Tag {
        id: v["title"].as_str().unwrap_or_default().into(),
        name: v["title"].as_str().unwrap_or_default().into(),
        icon: v["icon"].as_str().unwrap_or_default().into(),
        hue: serde_json::from_value(v["hue"].clone()).unwrap_or_default(),
        ..Tag::default()
    };
    p.json::<Vec<Value>>("tags").unwrap_or_default().iter().map(one).collect()
}

/// Một món viết theo kiểu của bản vẽ.
fn thing(v: &Value) -> Thing {
    let text = |k: &str| v[k].as_str().unwrap_or_default().to_owned();
    let num = |k: &str| v[k].as_f64().unwrap_or_default();
    let (kind, look) = match v["kind"].as_str().unwrap_or_default() {
        "note" => (ItemKind::Note, String::new()),
        "box" => (ItemKind::Shape, text("shape")),
        "dot" => (ItemKind::Shape, "dot".into()),
        "pic" => (ItemKind::Image, text("art")),
        "text" => (ItemKind::Text, String::new()),
        "path" => (ItemKind::Ink, if num("op") > 0.0 && num("op") < 1.0 { "marker".into() } else { String::new() }),
        "frame" => (ItemKind::Frame, String::new()),
        "link" => (ItemKind::Arrow, text("line")),
        other => panic!("chưa biết món {other}"),
    };
    let end = |k: &str| v[k].as_str().map(str::to_owned);
    let point = |k: &str| v[k]["x"].as_f64().map(|x| Spot { x, y: v[k]["y"].as_f64().unwrap_or_default() });
    let item = BoardItem {
        id: text("id"),
        kind,
        look,
        x: num("x"),
        y: num("y"),
        w: num("w"),
        h: num("h"),
        tilt: num("tilt"),
        text: text("text"),
        hue: v["hue"].as_str().and_then(Hue::parse),
        ink: text("ink"),
        size: if kind == ItemKind::Ink { num("thick") } else { num("size") },
        hand: v["hand"] == true,
        path: text("d"),
        from: end("from"),
        to: end("to"),
        a: point("from"),
        b: point("to"),
        frame: end("in"),
        ..BoardItem::default()
    };
    Thing { item, task: None }
}

/// Các món đưa vào hình thu nhỏ. Bản vẽ có sẵn một bộ khi nơi gọi không đưa gì.
fn things(p: &Props) -> Vec<Thing> {
    let sample = json!([
        { "id": "f", "kind": "frame", "x": 560, "y": 60, "w": 250, "h": 330, "text": "Mood", "hue": "mint" },
        { "kind": "pic", "x": 578, "y": 94, "w": 214, "h": 130, "art": "sea" }, { "kind": "pic", "x": 578, "y": 238, "w": 100, "h": 130, "art": "plant" },
        { "kind": "pic", "x": 692, "y": 238, "w": 100, "h": 130, "art": "cup" },
        { "kind": "note", "x": 20, "y": 40, "text": "Khách ngại gọi điện để giữ chỗ", "hue": "yellow", "tilt": -3 },
        { "kind": "note", "x": 184, "y": 34, "text": "Nhiều người đến một mình", "hue": "pink", "tilt": 2 },
        { "id": "a", "kind": "box", "x": 20, "y": 240, "w": 140, "text": "Mở app" }, { "id": "b", "kind": "box", "x": 220, "y": 240, "w": 140, "text": "Giữ chỗ", "hue": "yellow" },
        { "kind": "link", "from": "a", "to": "b" },
        { "kind": "text", "x": 380, "y": 60, "w": 150, "h": 60, "size": 25, "hand": true, "text": "ảnh phải to, thấy ổ cắm", "ink": "#c2331f", "tilt": -4 }
    ]);
    let list = if p.has("items") { &p.0["items"] } else { &sample };
    list.as_array().into_iter().flatten().map(thing).collect()
}

fn main() {
    run_on(demo::stored(whole::records()), show);
}
