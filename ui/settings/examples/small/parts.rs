//! Các component nhỏ, với dữ liệu mẫu của bản vẽ.
use ::parts::FolderPick;
use kit::demo::Props;
use serde::Deserialize;
use serde_json::json;
use settings::prelude::*;

/// Mã minh họa trên bản vẽ.
const QR: &str = include_str!("qr.txt");

fn read<T: for<'a> Deserialize<'a>>(v: serde_json::Value) -> T {
    serde_json::from_value(v).unwrap_or_else(|e| panic!("{e}"))
}

pub fn show(name: &str, p: &Props) -> Option<AnyView> {
    let phone = p.flag("phone");
    Some(match name {
        "CornerPick" => {
            let corner: Corner = read(p.0["corner"].clone());
            view! { <CornerPick corner=corner all=p.text("screens") == "all" on=p.flag("on") on_pick=On::from(|_| ()) /> }.into_any()
        }
        "KeyCap" => view! { <KeyCap label=p.text("label") /> }.into_any(),
        "KeyCombo" => view! { <KeyCombo keys=p.text("keys") what=p.text("what") fixed=p.flag("fixed") listening=p.flag("listening") on_press=p.on("onPress") on_key=p.on("onKey") /> }.into_any(),
        "Meter" => view! { <Meter value=p.num("value") label=p.text("label") width=p.num("width") hue=p.word("hue") fill=p.flag("fill") /> }.into_any(),
        "PairCard" => {
            let code = PairCode { text: String::new(), svg: format!(r#"<svg viewBox="-2 -2 29 29"><path d="{}"/></svg>"#, QR.trim()) };
            view! { <PairCard code=code say="Mã QR minh họa" phone=phone on_close=p.on("onClose") /> }.into_any()
        }
        "PickButton" => view! { <PickButton label=p.text("label") what=p.text("what") on_press=p.on("onPress") /> }.into_any(),
        "SetCard" => {
            let rows: Vec<Line> = p.json("rows").unwrap_or_else(|| {
                read(json!([
                    { "title": "Mở cùng Windows", "note": "App chạy ngầm để nhắc giờ đúng lúc", "controls": [{ "kind": "switch", "what": "Mở cùng Windows", "on": true }] },
                    { "title": "Ngày mới bắt đầu lúc", "note": "Thức khuya vẫn tính là hôm nay", "controls": [{ "kind": "pick", "what": "Mở cùng Windows", "label": "04:00" }] },
                ]))
            });
            view! { <SetCard title=p.text("title") rows=rows follow=p.flag("follow") phone=phone /> }.into_any()
        }
        "SetControl" => {
            let mut it: Ctl = read(p.0.clone());
            it.press = p.on("press");
            view! { <SetControl it=it phone=phone /> }.into_any()
        }
        "SetRow" => {
            let mut row: Line = read(p.0.clone());
            if !p.has("controls") {
                row.controls = vec![Ctl::switch(row.title.clone(), true, |_| ())];
            }
            view! { <SetRow row=row phone=phone /> }.into_any()
        }
        "StateTag" => view! { <StateTag label=p.text("label") hue=p.word("hue") /> }.into_any(),
        "Stepper" => view! { <Stepper label=p.text("label") what=p.text("what") on_minus=p.on("onMinus") on_plus=p.on("onPlus") /> }.into_any(),
        "WidgetArt" => {
            let art: WidgetKind = read(p.0["art"].clone());
            view! { <WidgetArt art=art /> }.into_any()
        }
        "WidgetCard" => {
            let art: WidgetKind = read(p.0["art"].clone());
            let places: Vec<Place> = p.json("places").unwrap_or_else(|| {
                read(json!([{ "label": "Thanh widget", "icon": "panel-left", "on": true }, { "label": "Desktop", "icon": "pin", "on": true }]))
            });
            view! { <WidgetCard title=p.text("title") text=p.text("text") art=art on=p.flag("on") places=places phone=phone on_toggle=p.on("onToggle") on_tune=p.on("onTune") /> }.into_any()
        }
        "FolderPick" => view! { <FolderPick title=p.text("title") note=p.text("note") hue=p.word("hue") on=p.flag("on") deep=p.flag("deep") on_press=p.on("onPress") on_enter=p.on("onEnter") /> }.into_any(),
        _ => return None,
    })
}
