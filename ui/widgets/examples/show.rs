//! Trang trưng bày của widget: `bash .tools/show.sh widgets`, rồi `node .tools/pw/same.mjs widgets TodayWidget Widget-ghim`.
use kit::demo::{Props, run};
use widgets::prelude::*;

mod scene;
#[path = "whole/screen.rs"]
mod whole;

fn show(name: &str, p: &Props) -> Option<AnyView> {
    if name == "WidgetScreen" { Some(whole::show(p)) } else { small(name, p) }
}

fn small(name: &str, p: &Props) -> Option<AnyView> {
    let (t, w, n, f) = (|k: &str| p.text(k), |k: &str| p.word(k), |k: &str| p.num(k), |k: &str| p.flag(k));
    Some(match name {
        "AddLine" => view! { <AddLine hint=t("hint") value=t("value") on_text=p.on("onText") /> }.into_any(),
        "CoinTag" => view! { <CoinTag text=t("text") kind=w("kind") /> }.into_any(),
        "Curio" => view! { <Curio art=t("art") shade=f("shade") size=n("size") /> }.into_any(),
        "EdgeTab" => view! {
            <EdgeTab edge=w("edge") hue=w("hue") icon=t("icon") text=t("text") ring=f("ring") value=n("value") lit=f("lit") say=t("say") on_press=p.on("onPress") />
        }
        .into_any(),
        "EnergyTag" => view! { <EnergyTag n={t("text").parse::<i64>().unwrap_or_default()} bare=f("bare") /> }.into_any(),
        "HabitDot" => view! {
            <HabitDot title=t("title") icon=t("icon") hue=w("hue") done=f("done") times=n("times") goal=n("goal") burst=t("burst") on_hold=p.on("onHold") on_press=p.on("onPress") phone=f("phone") />
        }
        .into_any(),
        "HabitWidget" => view! {
            <HabitWidget habits=p.json("habits").unwrap_or_else(habits) float=f("float") pinned=f("pinned") on_pin=p.on("onPin") phone=f("phone") href=t("href") />
        }
        .into_any(),
        "InboxPop" => view! {
            <InboxPop tasks=p.json("tasks").unwrap_or_else(inbox) tall=n("tall") tail=n("tail") under=f("under") value=t("value") name=t("name") on_close=p.on("onClose") on_act=p.on("onAct") />
        }
        .into_any(),
        "JumpGame" => view! { <JumpGame on_close=p.on("onClose") phone=f("phone") /> }.into_any(),
        "NotePin" => view! {
            <NotePin id=t("id") text=t("text") hue=w("hue") width=n("width") height=n("height") fixed=f("fixed") tilt=n("tilt") place=t("place") done=f("done")
                picked=f("picked") under=f("under") back=f("back") can_size=f("canSize") on_make=p.on("onMake") on_stow=p.on("onStow") on_tick=p.on("onTick") on_text=p.on("onText") on_remove=p.on("onRemove") />
        }
        .into_any(),
        "NoteTray" => view! { <NoteTray notes=p.json("notes").unwrap_or_else(notes) on_add=p.on("onAdd") /> }.into_any(),
        "Pet" => view! { <Pet sp=t("sp") stage=w("stage") mood=w("mood") flip=f("flip") size=n("size") /> }.into_any(),
        "PetLand" => view! { <PetLand h=n("h") /> }.into_any(),
        "PomoAsk" => view! { <PomoAsk task=t("task") on_done=p.on("onDone") on_not_yet=p.on("onNotYet") /> }.into_any(),
        "PomoChips" => view! {
            <PomoChips label=t("label") say=t("say") list=p.json("list").unwrap_or_else(pills) cols=n("cols") steps=f("steps") can_less=f("canLess")
                can_more=f("canMore") on_less=p.on("onLess") on_more=p.on("onMore") />
        }
        .into_any(),
        "PomoMini" => view! {
            <PomoMini mode=w("mode") on=f("on") clock=t("clock") value=n("value") task=t("task") picking=f("picking") more=f("more") on_play=p.on("onPlay")
                on_task=p.on("onTask") on_more=p.on("onMore") on_pin=p.on("onPin") />
        }
        .into_any(),
        "PomoPick" => view! {
            <PomoPick rows=p.json("rows").unwrap_or_else(choices) tall=n("tall") free=f("free") can_find=f("canFind") find=t("find") on_find=p.on("onFind")
                on_free=p.on("onFree") />
        }
        .into_any(),
        "PomoWidget" => view! {
            <PomoWidget mode=w("mode") on=f("on") clock=t("clock") value=n("value") task=t("task") round=t("round") gaming=f("gaming") float=f("float")
                pinned=f("pinned") picking=f("picking") more=f("more") on_play=p.on("onPlay") on_task=p.on("onTask") on_more=p.on("onMore") on_game=p.on("onGame")
                phone=f("phone") />
        }
        .into_any(),
        "Ring" => view! { <Ring value=n("value") size=n("size") w=n("w") hue=w("hue") say=t("say")>""</Ring> }.into_any(),
        "TodayWidget" => view! {
            <TodayWidget tasks=p.json("tasks").unwrap_or_else(tasks) float=f("float") pinned=f("pinned") tall=n("tall") value=t("value") on_text=p.on("onText")
                on_pin=p.on("onPin") add_href=t("addHref") phone=f("phone") href=t("href") />
        }
        .into_any(),
        "WidgetBar" => view! {
            <WidgetBar date=t("date") right=f("right") keep=f("keep") on_keep=p.on("onKeep") on_settings=p.on("onSettings")>
                <TodayWidget tasks=tasks() />
                <PomoWidget />
                <HabitWidget habits=habits() />
                <NoteTray notes=notes() />
            </WidgetBar>
        }
        .into_any(),
        "WidgetBox" => view! {
            <WidgetBox title=t("title") icon=t("icon") hue=w("hue") note=t("note") tone=w("tone") float=f("float") pinned=f("pinned") can_pin=f("canPin")
                add_label=t("addLabel") on_add=p.on("onAdd") on_pin=p.on("onPin") on_open=p.on("onOpen") phone=f("phone") href=t("href") />
        }
        .into_any(),
        "ZetSay" => view! { <ZetSay text=t("text") tail=n("tail") flip=f("flip") under=f("under") /> }.into_any(),
        "DeskScene" => view! { <scene::DeskScene app=f("app") time=t("time") on_app=p.on("onApp") /> }.into_any(),
        _ => return None,
    })
}

fn tasks() -> Vec<Row> {
    let row = |id: &str, title: &str, time: &str, done| Row { id: id.into(), title: title.into(), pr: "high", time: time.into(), done, ..Row::default() };
    vec![row("a", "Gửi báo giá Company A", "14:00", true), row("b", "Vẽ 3 phương án màn chọn góc ngồi", "15:00", false), row("c", "Đóng tiền nhà", "", false)]
}

fn inbox() -> Vec<InboxItem> {
    let item = |id: &str, title: &str, pr, date: &str| InboxItem { id: id.into(), title: title.into(), pr, date: date.into(), ..InboxItem::default() };
    vec![
        item("a", "Hỏi giá in tem chai", "medium", ""),
        InboxItem { open: true, ..item("b", "Gọi thợ sửa máy lạnh", "none", "Ngày mai") },
        item("c", "Tìm font cho poster", "none", ""),
    ]
}

fn habits() -> Vec<Dot> {
    let dot = |title: &str, icon: &str, hue, done| Dot { id: title.into(), title: title.into(), icon: icon.into(), hue, done, ..Dot::default() };
    vec![
        dot("Uống nước", "glass-water", "coral", false),
        dot("Tập gym", "dumbbell", "coral", false),
        dot("Đọc sách", "book-open", "sky", false),
        dot("Vẽ mỗi ngày", "brush", "grape", true),
    ]
}

fn notes() -> Vec<Stowed> {
    let note = |id: &str, hue, text: &str, tilt| Stowed { id: id.into(), hue, text: text.into(), tilt, ..Stowed::default() };
    vec![note("1", "pink", "Mua khung ảnh A4 cho góc vẽ", -2.0), note("2", "mint", "Font cho poster: thử Baloo", 1.5)]
}

fn main() {
    run(show);
}

fn pills() -> Vec<Pill> {
    [15, 25, 45, 60].map(|m| Pill { label: m.to_string(), say: format!("{m} phút"), on: m == 25, ..Pill::default() }).to_vec()
}

fn choices() -> Vec<PickRow> {
    let row = |title: &str, head, on| PickRow { id: title.into(), title: title.into(), head, on, ..PickRow::default() };
    vec![
        row("Trọng tâm", true, false),
        row("Vẽ 3 phương án màn chọn góc ngồi", false, true),
        row("Hôm nay", true, false),
        row("Đóng tiền nhà", false, false),
        row("Inbox", true, false),
        row("Mua khung ảnh A4", false, false),
    ]
}
