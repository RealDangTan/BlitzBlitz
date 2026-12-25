//! Các component nhỏ, với dữ liệu mẫu của bản vẽ.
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
        "CvSwitch" => view! { <CvSwitch on=p.flag("on") what=p.text("what") on_press=p.on("onPress") /> }.into_any(),
        "DropVeil" => view! { <DropVeil folder=p.text("folder") path=p.text("path") /> }.into_any(),
        "FileArt" => view! { <FileArt f=look(p, "f", art("poster", "")) playing=p.flag("playing") on_play=p.on("onPlay") /> }.into_any(),
        "FileCard" => file_card(p),
        "FileThumb" => view! { <FileThumb f=look(p, "f", art("mountain", "JPG")) mark=p.num("mark") /> }.into_any(),
        "HobbyTile" => view! { <HobbyTile label=p.text("label") icon=p.text("icon") hue=p.word("hue") tilt=p.num("tilt") on_press=p.on("onPress") /> }.into_any(),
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
            <ResultCard text=p.text("text") from=p.text("from") big=p.flag("big") cv=p.flag("cv") editing=p.flag("editing") look=look(p, "look", art("mountain", "JPG")) phone=phone
                on_cv=p.on("onCv") on_edit=p.on("onEdit") on_text=p.on("onText") on_key=p.on("onKey") on_done=p.on("onDone") />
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

fn hero(p: &Props) -> AnyView {
    let sample = serde_json::json!({
        "still": true, "title": "Tên của bạn", "intro": "Vẽ giao diện app, mê cà phê và đồ gốm", "mood": "happy", "done": "46", "doneText": "việc đã xong",
        "projects": "6", "projectsText": "project", "habits": "10", "habitsText": "habit đang giữ"
    });
    let d = Props(if p.has("data") { p.0["data"].clone() } else { sample });
    view! {
        <ProfileHero title=d.text("title") intro=d.text("intro") mood=d.word("mood") done=d.text("done") done_text=d.text("doneText") projects=d.text("projects")
            projects_text=d.text("projectsText") habits=d.text("habits") habits_text=d.text("habitsText") editing=d.flag("editing") phone=p.flag("phone")
            on_zet=d.on("onZet") on_edit=d.on("onEdit") on_title=d.on("onTitle") on_intro=d.on("onIntro") on_key=d.on("onKey") on_save=d.on("onSave") />
    }
    .into_any()
}
