//! Trang trưng bày của `kit`: `bash .tools/show.sh kit`, rồi `node .tools/pw/same.mjs kit Button`.
use kit::demo::{Props, run};
use blitz_core::Tag;
use kit::prelude::*;
use serde::Deserialize;

fn show(name: &str, p: &Props) -> Option<AnyView> {
    let p = p.clone();
    Some(match name {
        "AddButton" => view! { <AddButton label=p.text("label") on_press=p.on("onPress") /> }.into_any(),
        "Avatar" => view! { <Avatar who=p.text("who") hue=p.word("hue") size=p.num("size") photo=p.text("photo") bare=p.flag("bare") /> }.into_any(),
        "AvatarPick" => view! { <AvatarPick who=p.text("who") hue=p.word("hue") photo=p.text("photo") tile=p.num("tile") phone=p.flag("phone") on_pick=p.on("onPick") /> }.into_any(),
        "BarLine" => view! { <BarLine /> }.into_any(),
        "Button" => view! { <Button label=p.text("label") kind=p.word("kind") hue=p.word("hue") icon=p.text("icon") on_press=p.on("onPress") /> }.into_any(),
        "Chip" => view! { <Chip label=p.text("label") icon=p.text("icon") hue=p.word("hue") on=p.flag("on") href=p.text("href") on_press=p.on("onPress") on_clear=p.on("onClear") /> }.into_any(),
        "CloudMark" => view! { <CloudMark /> }.into_any(),
        "ColorPick" => view! { <ColorPick hue=p.word("hue") phone=p.flag("phone") on_pick=p.on("onPick") /> }.into_any(),
        "CountBadge" => view! { <CountBadge n=p.text("n") on=p.flag("on") pale=p.flag("pale") hue=p.word("hue") /> }.into_any(),
        "DateTag" => view! { <DateTag date=p.text("date") /> }.into_any(),
        "DocFile" => view! { <DocFile label=p.text("label") kind=p.text("kind") href=p.text("href") on_open=p.on("onOpen") on_remove=p.on("onRemove") /> }.into_any(),
        "Dock" => view! { 
            <Dock label=p.text("label") phone=p.flag("phone") open=p.flag("open") on_close=p.on("onClose")>
                <DockHeader title="Tasks" />
                <DockItem title="Inbox" icon="inbox" hue="sky" count="33" selected=true pinned=true />
                <DockItem title="Personal" icon="folder" hue="pink" count="50" />
                <AddButton />
            </Dock>
        }.into_any(),
        "DockHeader" => view! { <DockHeader title=p.text("title") sort_on=p.flag("sortOn") keys=p.text("keys") q=p.text("q") on_search=p.on("onSearch") on_sort=p.on("onSort") /> }.into_any(),
        "DockItem" => view! { <DockItem title=p.text("title") icon=p.text("icon") hue=p.word("hue") count=p.text("count") chevron=p.word("chevron") selected=p.flag("selected") pinned=p.flag("pinned") over=p.flag("over") menu_open=p.flag("menuOpen") cloud=p.flag("cloud") phone=p.flag("phone") on_press=p.on("onPress") on_menu=p.on("onMenu") on_more=p.on("onMore") on_fold=p.on("onFold") /> }.into_any(),
        "EffortTag" => view! { <EffortTag effort=p.word("effort") /> }.into_any(),
        "FileRow" => view! { <FileRow title=p.text("title") ext=p.text("ext") sub=p.text("sub") selected=p.flag("selected") menu_open=p.flag("menuOpen") cloud=p.flag("cloud") hue=p.word("hue") phone=p.flag("phone") on_press=p.on("onPress") on_menu=p.on("onMenu") /> }.into_any(),
        "FileTag" => view! { <FileTag kind=p.text("kind") /> }.into_any(),
        "FloatBar" => view! { 
            <FloatBar label=p.text("label") point=p.word("point") tip=p.text("tip") phone=p.flag("phone") wide=p.num("wide")>
                <span style="padding: 10px 12px">"Thành task"</span>
            </FloatBar>
        }.into_any(),
        "FolderForm" => view! { <FolderForm title=p.text("title") hue=p.word("hue") save=p.text("save") hint=p.text("hint") bare=p.flag("bare") icon=p.text("icon") on_icon=p.on("onIcon") on_text=p.on("onText") on_key=p.on("onKey") on_hue=p.on("onHue") on_cancel=p.on("onCancel") on_save=p.on("onSave") /> }.into_any(),
        "FolderGroup" => view! { 
            <FolderGroup title=p.text("title") icon=p.text("icon") hue=p.word("hue") open=p.flag("open") leaf=p.flag("leaf") selected=p.flag("selected") over=p.flag("over") menu_open=p.flag("menuOpen") cloud=p.flag("cloud") bare=p.flag("bare") phone=p.flag("phone") on_press=p.on("onPress") on_menu=p.on("onMenu") on_more=p.on("onMore") on_fold=p.on("onFold")>
                <FileRow title="File thứ nhất" ext="JPG" />
                <FileRow title="File thứ hai" ext="MD" />
            </FolderGroup>
        }.into_any(),
        "HabitBubble" => view! { <HabitBubble title=p.text("title") times=p.num("times") size=p.num("size") tag=p.text("tag") icon=p.text("icon") hue=p.word("hue") today=p.num("today") goal=p.num("goal") hold=p.num("hold") ring=p.flag("ring") ghost=p.flag("ghost") selected=p.flag("selected") center=p.flag("center") say=p.text("say") tip=p.text("tip") hand=p.text("hand") burst=p.text("burst") phone=p.flag("phone") on_press=p.on("onPress") on_hold=p.on("onHold") on_menu=p.on("onMenu") on_grab=p.on("onGrab") /> }.into_any(),
        "Icon" => view! { <Icon icon=p.text("icon") size=p.num("size") fill=p.word("fill") stroke=p.word("stroke") w=p.num("w") /> }.into_any(),
        "IconButton" => view! { <IconButton icon=p.text("icon") label=p.text("label") kind=p.word("kind") size=p.num("size") glyph=p.num("glyph") w=p.num("w") on=p.flag("on") on_press=p.on("onPress") /> }.into_any(),
        "InlineTask" => view! { <InlineTask value=p.text("value") on_text=p.on("onText") on_key=p.on("onKey") on_blur=p.on("onBlur") /> }.into_any(),
        "MarkdownText" => view! { <MarkdownText text=p.text("text") room=p.has("room").then(|| p.num("room")) quiet=p.flag("quiet") /> }.into_any(),
        "MarkdownView" => view! {
            <div style="font-size: 15px; line-height: 1.5; font-weight: 600; color: #23284a">
                <MarkdownText text=p.text("text") />
            </div>
        }.into_any(),
        "MdBar" => view! { <MdBar saved=p.text("saved") phone=p.flag("phone") on_tool=p.on("onTool") /> }.into_any(),
        "Menu" => view! { <Menu label=p.text("label") items=menu(&p) /> }.into_any(),
        "Page" => view! { <Page title=p.text("title") bare=p.flag("bare") z=p.num("z") act_icon=p.text("actIcon") act_label=p.text("actLabel") on_back=p.on("onBack") on_act=p.on("onAct")>""</Page> }.into_any(),
        "PeriodNav" => view! { <PeriodNav title=p.text("title") prev_label=p.text("prevLabel") next_label=p.text("nextLabel") no_prev=p.flag("noPrev") no_next=p.flag("noNext") least=p.num("least") high=p.num("high") off=p.flag("off") on_prev=p.on("onPrev") on_next=p.on("onNext") on_today=p.on("onToday") /> }.into_any(),
        "Pic" => view! { <Pic art=p.text("art") height=p.text("height") radius=p.num("radius") /> }.into_any(),
        "PlayButton" => view! { <PlayButton on=p.flag("on") hue=p.word("hue") size=p.num("size") glyph=p.num("glyph") on_press=p.on("onPress") /> }.into_any(),
        "PriorityFlag" => view! { <PriorityFlag priority=p.word("priority") /> }.into_any(),
        "Rail" => view! { <Rail active=p.word("active") me=face(&p).unwrap_or_default() on_go=p.on("onGo") /> }.into_any(),
        "RailItem" => view! { <RailItem label=p.text("label") icon=p.text("icon") hue=p.word("hue") on=p.flag("on") icon_only=p.flag("iconOnly") href=p.text("href") me=face(&p) on_press=p.on("onPress") /> }.into_any(),
        "SearchField" => view! { <SearchField hint=p.text("hint") keys=p.text("keys") value=p.text("value") on_text=p.on("onText") on_key=p.on("onKey") /> }.into_any(),
        "SegItem" => view! { <SegItem label=p.text("label") icon=p.text("icon") hue=p.word("hue") on=p.flag("on") pad=p.num("pad") fill=p.flag("fill") on_press=p.on("onPress") /> }.into_any(),
        "Segmented" => view! { 
            <Segmented label=p.text("label") raised=p.flag("raised") fill=p.flag("fill")>
                <SegItem icon="list" label="List" on=false />
                <SegItem icon="square-kanban" label="Kanban" on=true />
                <SegItem icon="grid-2x2" label="Priority Matrix" on=false />
                <SegItem icon="calendar" label="Calendar" on=false />
            </Segmented>
        }.into_any(),
        "Sheet" => view! { <Sheet title=p.text("title") label=p.text("label") tall=p.text("tall") pad=p.text("pad") z=p.num("z") on_close=p.on("onClose")>""</Sheet> }.into_any(),
        "Sticky" => view! { <Sticky text=p.text("text") hue=p.word("hue") width=p.num("width") height=p.num("height") fixed=p.flag("fixed") tilt=p.num("tilt") font=p.num("font") place=p.text("place") done=p.flag("done") on_tick=p.on("onTick") on_text=p.on("onText") on_blur=p.on("onBlur") on_grab=p.on("onGrab") on_remove=p.on("onRemove") /> }.into_any(),
        "Swatch" => view! { <Swatch hue=p.word("hue") on=p.flag("on") phone=p.flag("phone") on_press=p.on("onPress") /> }.into_any(),
        "Switch" => view! { <Switch on=p.flag("on") label=p.text("label") what=p.text("what") phone=p.flag("phone") on_press=p.on("onPress") /> }.into_any(),
        "TabBar" => view! { <TabBar active=p.word("active") me=face(&p).unwrap_or_default() on_go=p.on("onGo") /> }.into_any(),
        "TabItem" => view! { <TabItem label=p.text("label") icon=p.text("icon") hue=p.word("hue") on=p.flag("on") icon_only=p.flag("iconOnly") first=p.flag("first") href=p.text("href") me=face(&p) on_press=p.on("onPress") /> }.into_any(),
        "TagChip" => view! { <TagChip label=p.text("label") icon=p.text("icon") hue=p.word("hue") clear=p.flag("clear") on_press=p.on("onPress") on_clear=p.on("onClear") /> }.into_any(),
        "TagList" => view! { <TagList tags=tags(&p) max=p.num("max") /> }.into_any(),
        "TaskCheck" => view! { <TaskCheck priority=p.word("priority") done=p.flag("done") size=p.num("size") on_press=p.on("onPress") /> }.into_any(),
        "TaskChip" => view! { <TaskChip title=p.text("title") priority=p.word("priority") date=p.text("date") done=p.flag("done") lifted=p.flag("lifted") selected=p.flag("selected") on_toggle=p.on("onToggle") on_open=p.on("onOpen") on_grab=p.on("onGrab") /> }.into_any(),
        "Toast" => view! { <Toast text=p.text("text") kind=p.word("kind") undo=p.flag("undo") phone=p.flag("phone") on_undo=p.on("onUndo") on_close=p.on("onClose") /> }.into_any(),
        "Tool" => view! { <Tool label=p.text("label") art=p.word("art") on=p.flag("on") width=p.num("width") phone=p.flag("phone") scale=p.num("scale") pull=p.flag("pull") on_press=p.on("onPress") /> }.into_any(),
        "ToolArt" => view! { <ToolArt art=p.word("art") /> }.into_any(),
        "ToolTray" => view! { 
            <ToolTray label=p.text("label") width=p.num("width") phone=p.flag("phone")>
                <Tool label="Bút" art="pen" phone=p.flag("phone") on=true />
                <Tool label="Ghi chú" art="note" phone=p.flag("phone") />
                <Tool label="Task" art="task" phone=p.flag("phone") />
            </ToolTray>
        }.into_any(),
        "TopBar" => view! { <TopBar title=p.text("title") compact=p.flag("compact") phone=p.flag("phone") flush=p.flag("flush") on_menu=p.on("onMenu") on_back=p.on("onBack") on_title=p.on("onTitle") title_on=p.flag("titleOn") /> }.into_any(),
        "Zet" => view! { <Zet size=p.num("size") hands=p.flag("hands") mood=p.word("mood") /> }.into_any(),
        "ZetBubble" => view! { <ZetBubble title=p.text("title") text=p.text("text") ask=p.flag("ask") hint=p.text("hint") no=p.text("no") yes_label=p.text("yesLabel") tail=p.num("tail") value=p.text("value") on_text=p.on("onText") on_key=p.on("onKey") on_focus=p.on("onFocus") on_no=p.on("onNo") on_yes=p.on("onYes") /> }.into_any(),
        "ZoomControl" => view! { <ZoomControl zoom=p.num("zoom") on_in=p.on("onIn") on_out=p.on("onOut") on_zoom=p.on("onZoom") /> }.into_any(),
        _ => return None,
    })
}

/// Tag trên bản vẽ gọi tên là `title`.
fn tags(p: &Props) -> Vec<Tag> {
    #[derive(Deserialize)]
    struct Drawn {
        title: String,
        icon: String,
        hue: Hue,
    }
    let drawn = |title: &str, icon: &str, hue| Drawn { title: title.into(), icon: icon.into(), hue };
    let list = p.json("tags").unwrap_or_else(|| {
        vec![drawn("Khách hàng", "briefcase", Hue::Sky), drawn("Ở nhà", "house", Hue::Mint), drawn("Chờ", "hourglass", Hue::Yellow)]
    });
    list.into_iter()
        .enumerate()
        .map(|(i, t)| Tag { id: Id::from(i.to_string().as_str()), name: t.title, icon: t.icon, hue: t.hue, ..Tag::default() })
        .collect()
}

/// Bốn dòng mẫu của bản vẽ khi không đưa `items`. Mỗi dòng gắn một hàm trống để thử bấm.
fn menu(p: &Props) -> Vec<MenuItem> {
    p.json("items").unwrap_or_else(|| {
        vec![
            MenuItem::new("Thêm task vào đây", "plus", |_| {}),
            MenuItem::new("Đổi tên, đổi màu", "pencil", |_| {}),
            MenuItem::new("Theo ngày", "calendar", |_| {}).with_sub("Gần nhất trước").on(true),
            MenuItem::new("Xóa section", "trash-2", |_| {}).danger(),
        ]
    })
}

fn face(p: &Props) -> Option<Face> {
    p.json("me")
}

fn main() {
    run(show);
}
