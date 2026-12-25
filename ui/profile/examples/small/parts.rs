//! Các component nhỏ, với dữ liệu mẫu của bản vẽ.
use blitz_core::{Cover, Pair};
use kit::demo::Props;
use profile::prelude::*;

fn art(art: &str, kind: &str) -> Look {
    Look { art: art.into(), kind: kind.into(), ..Look::default() }
}

fn face(p: &Props) -> Face {
    p.json("me").unwrap_or_default()
}

fn look(p: &Props, key: &str, or: Look) -> Look {
    p.json(key).unwrap_or(or)
}

pub fn show(name: &str, p: &Props) -> Option<AnyView> {
    let phone = p.flag("phone");
    Some(match name {
        "Banner" => view! { <Banner look=cover(p, "look") edge=p.flag("edge") {..} style="height: 178px" /> }.into_any(),
        "BannerPick" => view! { <BannerPick look=cover(p, "look") phone=phone on_pick=p.on("onPick") /> }.into_any(),
        "Block" => view! {
            <Block title=p.text("title") icon=p.text("icon") hue=p.word("hue") span=p.num("span") as u8 edit=p.flag("edit") lifted=p.flag("lifted") act=p.text("act") phone=phone
                on_act=p.on("onAct") on_edit=p.on("onEdit") on_size=p.on("onSize") on_hide=p.on("onHide") on_grab=p.on("onGrab")>
                <div style="height: 130px; border-radius: 14px; background: var(--soft)" />
            </Block>
        }
        .into_any(),
        "BlockChip" => view! { <BlockChip title=p.text("title") icon=p.text("icon") hue=p.word("hue") row=p.flag("row") on_press=p.on("onPress") on_grab=p.on("onGrab") on_hide=p.on("onHide") /> }.into_any(),
        "CvSwitch" => view! { <CvSwitch on=p.flag("on") what=p.text("what") on_press=p.on("onPress") /> }.into_any(),
        "DropVeil" => view! { <DropVeil folder=p.text("folder") path=p.text("path") /> }.into_any(),
        "FileArt" => view! { <FileArt f=look(p, "f", art("poster", "")) playing=p.flag("playing") on_play=p.on("onPlay") /> }.into_any(),
        "FileCard" => file_card(p),
        "FileThumb" => view! { <FileThumb f=look(p, "f", art("mountain", "JPG")) mark=p.num("mark") /> }.into_any(),
        "HobbyTile" => view! { <HobbyTile label=p.text("label") icon=p.text("icon") hue=p.word("hue") note=p.text("note") say=p.text("say") tilt=p.num("tilt") on_press=p.on("onPress") /> }.into_any(),
        "MediaBar" => view! { <MediaBar on=p.flag("on") part=p.num("part") time=p.text("time") hue=p.word("hue") on_play=p.on("onPlay") on_seek=p.on("onSeek") /> }.into_any(),
        "NameCard" => view! { <NameCard title=p.text("title") me=face(p) on_avatar=p.on("onAvatar") /> }.into_any(),
        "NotePreview" => view! { <NotePreview text=p.text("text") bg=p.text("bg") lines=p.num("lines") as usize /> }.into_any(),
        "PageSheet" => view! { <PageSheet title=p.text("title") phone=phone /> }.into_any(),
        "ProfileHero" => hero(p),
        "ProjectCard" => {
            let cover = p.json("cover").unwrap_or_else(|| vec![art("wire", "FIG"), art("poster", "JPG"), art("brain", "BOARD")]);
            view! { <ProjectCard title=p.text("title") note=p.text("note") icon=p.text("icon") hue=p.word("hue") cover=cover on_press=p.on("onPress") phone=phone /> }.into_any()
        }
        "ResultCard" => view! {
            <ResultCard text=p.text("text") from=p.text("from") big=p.flag("big") cv=p.flag("cv") pin=p.flag("pin") on=p.flag("on") look=look(p, "look", art("wire", "FIG")) phone=phone on_press=p.on("onPress") />
        }
        .into_any(),
        "SoundWave" => view! { <SoundWave part=p.num("part") height=p.num("height") fit=p.text("fit") /> }.into_any(),
        _ => return None,
    })
}

fn file_card(p: &Props) -> AnyView {
    let props = p.clone();
    let on = move |k| props.on(k);
    let (title, kind, outside) = (p.text("title"), p.text("kind"), p.text("outside"));
    let (fresh, playing, phone) = (p.flag("fresh"), p.flag("playing"), p.flag("phone"));
    match p.json::<Look>("f") {
        Some(f) => view! { <FileCard title kind outside fresh playing phone f=f on_open=on("onOpen") on_menu=on("onMenu") on_play=on("onPlay") /> }.into_any(),
        None => view! {
            <FileCard title kind outside fresh playing phone on_open=on("onOpen") on_menu=on("onMenu") on_play=on("onPlay")>
                <div style="height: 130px; background: #e3f5ff" />
            </FileCard>
        }
        .into_any(),
    }
}

fn cover(p: &Props, key: &str) -> Cover {
    p.json(key).unwrap_or_default()
}

fn hero(p: &Props) -> AnyView {
    let sample = serde_json::json!({
        "title": "Tên của bạn", "intro": "Vẽ giao diện app, mê cà phê và đồ gốm", "mood": "happy", "canArrange": true,
        "links": ["Email: ban@example.com", "Web: example.com", "Nơi ở: Đà Lạt"],
        "stats": [{ "n": "46", "text": "việc đã xong" }, { "n": "5", "text": "project" }, { "n": "10", "text": "habit đang giữ" }]
    });
    let d = Props(if p.has("data") { p.0["data"].clone() } else { sample });
    let links = d.json::<Vec<String>>("links").unwrap_or_default();
    let links: Vec<Pair> = links.iter().filter_map(|l| l.split_once(": ")).map(|(name, text)| Pair { name: name.into(), text: text.into() }).collect();
    let stats = d.json::<Vec<serde_json::Value>>("stats").unwrap_or_default();
    let word = |v: &serde_json::Value| v.as_str().unwrap_or_default().to_owned();
    let stats: Vec<(String, String)> = stats.iter().map(|s| (word(&s["n"]), word(&s["text"]))).collect();
    view! {
        <ProfileHero phone=p.flag("phone") title=d.text("title") intro=d.text("intro") face=d.json::<Face>("face").unwrap_or_default() links=links stats=stats cover=cover(&d, "banner") mood=d.word("mood")
            can_arrange=d.flag("canArrange") on_zet=d.on("onZet") on_banner=d.on("onBanner") on_cover=d.on("onCover") on_face=d.on("onFace") on_edit=d.on("onEdit") on_arrange=d.on("onArrange") />
    }
    .into_any()
}
