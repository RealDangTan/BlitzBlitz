//! Các component nhỏ, với dữ liệu mẫu của bản vẽ.
mod calendars;
mod more;

use kit::demo::Props;
use tasks::prelude::*;

pub fn show(name: &str, p: &Props) -> Option<AnyView> {
    if let Some(page) = calendars::show(name, p).or_else(|| more::show(name, p)) {
        return Some(nameless(page));
    }
    let p = p.clone();
    let phone = p.flag("phone");
    Some(match name {
        "AddSection" => view! { <AddSection label=p.text("label") on_press=p.on("onPress") /> }.into_any(),
        "AddTaskBar" => add_task_bar(&p),
        "ArchiveView" => archive(&p),
        "BarButton" => {
            // Mở một mình thì bản vẽ cho nút có sẵn dấu x.
            let on_clear = if p.has("onPress") { p.on("onClear") } else { On::from(|_| ()) };
            view! { <BarButton icon=p.text("icon") text=p.text("text") label=p.text("label") on=p.flag("on") open=p.flag("open") count=p.text("count") more=p.flag("more") clear_label=p.text("clearLabel") on_press=p.on("onPress") on_clear=on_clear /> }.into_any()
        }
        "CornerToolbox" => view! {
            <CornerToolbox compact=p.flag("compact") open=p.flag("open") mood=p.word("mood") phone=phone on_zet=p.on("onZet") on_media=p.on("onMedia") on_task=p.on("onTask") on_note=p.on("onNote")
                on_media_tap=p.on("onMediaTap") on_task_tap=p.on("onTaskTap") on_note_tap=p.on("onNoteTap") />
        }
        .into_any(),
        "DoneCard" => view! {
            <DoneCard title=p.text("title") result=p.text("result") art=p.text("art") place=p.text("place") day=p.text("day") hue=p.word("hue") big=p.flag("big")
                on_toggle=p.on("onToggle") on_open=p.on("onOpen") on_ask=p.on("onAsk") />
        }
        .into_any(),
        "DragTile" => view! { <DragTile label=p.text("label") icon=p.text("icon") hue=p.word("hue") on_grab=p.on("onGrab") on_press=p.on("onPress") /> }.into_any(),
        "FilterMenu" => filter_menu(&p),
        "HabitRow" => view! { <HabitRow title=p.text("title") icon=p.text("icon") hue=p.word("hue") done=p.flag("done") count=p.text("count") on_press=p.on("onPress") /> }.into_any(),
        "ListGroup" => list_group(&p),
        "SectionColumn" => section_column(&p),
        "MediaCard" => view! { <MediaCard art=p.text("art") label=p.text("label") kind=p.text("kind") tall=p.text("tall") lifted=p.flag("lifted") on_grab=p.on("onGrab") on_remove=p.on("onRemove") on_open=p.on("onOpen") /> }.into_any(),
        _ => return None,
    })
}

/// Mô tả mẫu mà bản vẽ tự hiện khi không ai đưa mô tả vào.
const NOTE: &str = "## Cần có\n- 3 hướng **khác hẳn** nhau\n- Dùng một tay được\n\n- [x] Vẽ sơ đồ quán\n- [ ] Chọn 2 góc máy\n![Nháp 3 hướng](wire)\n[[Báo giá v2|PDF]]\nChốt với quán trước *thứ sáu*.";

fn add_task_bar(p: &Props) -> AnyView {
    let note = p.word("noteSize");
    let written = if p.has("noteValue") { p.text("noteValue") } else { NOTE.into() };
    view! {
        <AddTaskBar hint=p.text("hint") note=p.text("note") open=p.flag("open") room={p.json::<f64>("room")} note_size=note note_line=p.num("noteLine") as i32 tall=p.text("tall") big=p.flag("big")
            hearing=p.word("hearing") date_on=p.flag("dateOn") matrix_on=p.flag("matrixOn") clip_on=p.flag("clipOn") value=p.text("value") note_value=written phone=p.flag("phone")
            on_text=p.on("onText") on_key=p.on("onKey") on_send=p.on("onSend") />
    }
    .into_any()
}

fn list_group(p: &Props) -> AnyView {
    let empty = p.flag("empty");
    view! {
        <ListGroup title=p.text("title") hue=p.word("hue") count=p.text("count") folded=p.flag("folded") empty=empty empty_text=p.text("emptyText") over=p.flag("over") movable=p.flag("movable") phone=p.flag("phone")
            on_fold=p.on("onFold") on_add=p.on("onAdd") on_grab=p.on("onGrab") on_menu=p.on("onMenu")>
            {(!empty).then(|| view! {
                <TaskRow wide=true title="Gửi báo giá Company A" priority="high" date="Hôm nay" effort="1 tiếng" />
                <TaskRow wide=true title="Trả sách thư viện" priority="low" date="" effort="15 phút" />
            })}
        </ListGroup>
    }
    .into_any()
}

fn section_column(p: &Props) -> AnyView {
    let c = p.json("g").unwrap_or_else(|| {
        let task = |id: &str, title: &str, pr, date: &str, note| TaskLine { id: id.into(), title: title.into(), pr, date: date.into(), note, ..Default::default() };
        let photo = TaskLine { id: "c".into(), form: "media", art: "window".into(), title: "Góc ngồi cửa sổ".into(), kind: "JPG".into(), ..Default::default() };
        let tasks = vec![task("a", "Gửi báo giá Company A", "high", "Hôm nay, 14:00", true), task("b", "Đặt lịch khám răng", "medium", "", false), photo];
        ColumnLine { title: "Quan trọng".into(), hue: "coral", count: "2".into(), tasks, ..Default::default() }
    });
    view! { <SectionColumn c=c movable=p.flag("movable") most=p.text("most") phone=p.flag("phone") /> }.into_any()
}

fn archive(p: &Props) -> AnyView {
    let done = |id: &str, title: &str, hue, place: &str| DoneLine { id: id.into(), title: title.into(), hue, place: place.into(), ..DoneLine::default() };
    let groups = p.json("groups").unwrap_or_else(|| {
        let shot = DoneLine { art: "window".into(), result: "12 ảnh, quán chọn 4 để vẽ.".into(), ..done("mau-1", "Chụp ảnh góc ngồi ở quán", "sky", "Inbox, Tuần này") };
        let rest = vec![done("mau-2", "Nộp hồ sơ thuế", "coral", "Inbox, Quan trọng"), done("mau-3", "Tưới cây", "mint", "Inbox, Nhà cửa")];
        vec![DoneGroup { id: "a".into(), wd: "T4".into(), day: "23".into(), title: "Hôm nay".into(), count: "3 việc".into(), hue: "mint", cols: vec![vec![shot], rest], more: true }]
    });
    let filter = |label: &str, icon: &str, on| FilterChip { key: label.into(), label: label.into(), icon: icon.into(), hue: "mint", on };
    let filters = vec![filter("Tất cả", "", true), filter("Có kết quả", "star", false)];
    nameless(view! { <ArchiveView title="Tháng 12 bạn xong 5 việc" filters=filters groups=groups phone=p.flag("phone") /> }.into_any())
}

fn filter_menu(p: &Props) -> AnyView {
    let on = RwSignal::new(vec!["High".to_owned(), "Khách hàng".to_owned()]);
    let parts = move || {
        let part = |title: &str, chips: &[(&str, &str, &'static str)]| FilterPart {
            title: title.into(),
            hint: String::new(),
            chips: chips.iter().map(|&(label, icon, hue)| FilterChip { key: label.into(), label: label.into(), icon: icon.into(), hue, on: on.with(|on| on.iter().any(|x| x == label)) }).collect(),
        };
        vec![
            part("Mức quan trọng", &[("High", "flag", "coral"), ("Medium", "flag", "yellow"), ("Low", "flag", "sky"), ("None", "flag", "gray")]),
            part("Ngày", &[("Từ hôm trước", "", "grape"), ("Hôm nay", "", "yellow"), ("Tuần này", "", "mint"), ("Chưa có ngày", "", "gray")]),
            part("Tag", &[("Khách hàng", "briefcase", "sky"), ("Ở nhà", "house", "mint"), ("Chờ", "hourglass", "yellow")]),
            part("Đính kèm", &[("Có ảnh hoặc file", "paperclip", "sky")]),
        ]
    };
    let pick = move |key: String| {
        on.update(|on| match on.iter().position(|x| *x == key) {
            Some(i) => {
                on.remove(i);
            }
            None => on.push(key),
        })
    };
    let can_clear = Signal::derive(move || on.with(|on| !on.is_empty()));
    view! { <FilterMenu title=p.text("title") label=p.text("label") parts=Signal::derive(parts) bare=p.flag("bare") can_clear=can_clear on_clear=move |_| on.set(vec![]) on_pick=pick /> }.into_any()
}

/// Dữ liệu mẫu của bản vẽ không có id. App cần id để giữ đúng dòng, nên bỏ các id mẫu khỏi trang rồi mới so.
fn nameless(page: AnyView) -> AnyView {
    request_animation_frame(|| {
        for name in ["data-task", "data-note"] {
            let Ok(all) = document().query_selector_all(&format!("[{name}^=mau-]")) else { continue };
            for i in 0..all.length() {
                if let Some(e) = all.item(i).and_then(|n| wasm_bindgen::JsCast::dyn_into::<web_sys::Element>(n).ok()) {
                    let _ = e.remove_attribute(name);
                }
            }
        }
    });
    page
}
