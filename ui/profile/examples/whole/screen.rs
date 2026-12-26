//! Cả màn Profile với một bộ trạng thái của bản vẽ: `{"set": {...}, "phone": true}`.
use blitz_core::wire::{Local, Snapshot};
use kit::bridge::web;
use kit::demo::Props;
use profile::prelude::*;

pub fn show(p: &Props) -> AnyView {
    let clock = demo::clock();
    let set = Props(p.0["set"].clone());
    let phone = p.flag("phone");
    let new = set.flag("starter");
    let stored = demo::stored(if new { demo::profile::starter() } else { demo::profile::alone() });
    let paths = if new { Default::default() } else { demo::profile::paths(phone) };
    let disk = demo::profile::disk(phone);
    web::disk::put(disk.roots, disk.dirs, disk.files, disk.skipped);
    web::seed(clock, stored.clone(), Local::default(), paths.clone());
    let paths = paths.into_iter().collect();
    let app = App::new(Snapshot { device: "web".into(), stored, paths, ..Snapshot::default() }, clock, true);
    provide_context(app);
    let s = State::new();
    provide_context(s);
    apply(s, &set);
    view! { <ProfileScreen /> }.into_any()
}

fn apply(s: State, set: &Props) {
    // Bản vẽ mở sẵn hai nhóm đầu ở dock.
    s.opened.update(|o| {
        o.insert("behance".into());
    });
    match set.text("view").as_str() {
        "main" => s.view.set(Area::Main),
        "results" => s.view.set(Area::Results),
        "wins" => s.view.set(Area::Wins),
        "levels" => s.view.set(Area::Levels),
        "shop" => s.view.set(Area::Shop),
        _ => {}
    }
    s.arrange.set(set.flag("arrange"));
    s.cover_open.set(set.flag("coverOpen"));
    let file = set.text("file");
    if !file.is_empty() {
        // Cây thư mục đọc xong thì mới biết file nào mang tên đó.
        Effect::new(move |done: Option<bool>| {
            let key = s.items(&s.place.get_untracked()).into_iter().find(|i| i.title == file).map(|i| i.key);
            if done == Some(true) || key.is_none() {
                return done.unwrap_or_default();
            }
            s.file.set(key);
            true
        });
    }
    if set.flag("adding") {
        let at = if s.phone { "Bộ nhớ trong/Dự án" } else { r"D:\Dự án" }.to_owned();
        let pick = if s.phone { String::new() } else { r"D:\Dự án\Quán Gió".to_owned() };
        if !pick.is_empty() {
            s.try_folder(pick.clone());
        }
        s.adding.set(Some(Adding { at: at.clone(), title: last_of(&pick).to_owned(), pick, hue: Hue::Mint, ..Adding::default() }));
        s.load_roots(at);
    }
}
