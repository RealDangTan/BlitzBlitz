//! Trang trưng bày của Cài đặt và màn chào: `bash .tools/show.sh settings`, rồi `node .tools/pw/same.mjs settings SetRow`.
use kit::demo::{Props, run_on};
use settings::prelude::*;

#[path = "small/parts.rs"]
mod small;

fn show(name: &str, p: &Props) -> Option<AnyView> {
    Some(match name {
        "SettingsScreen" => {
            let st = State::new();
            sample(App::here(), st, p.flag("phone"));
            st.page.set(Tab::parse(p.0["set"]["page"].as_str().unwrap_or_default()));
            provide_context(st);
            view! { <SettingsScreen /> }.into_any()
        }
        "OnboardScreen" => {
            let faces = p.0["set"]["step"] == "avatar";
            view! { <OnboardScreen faces=faces /> }.into_any()
        }
        _ => return small::show(name, p),
    })
}

/// Những gì phần nền trả lời trên bản vẽ. Trong trình duyệt không có phần nền nên đặt sẵn.
fn sample(app: App, st: State, phone: bool) {
    const MINUTE: i64 = 60_000;
    let now = app.now().now;
    let four = now - (5 * 60 + 41) * MINUTE;
    st.ai.set(AiState { codex: AiLogin::In, claude: AiLogin::Out, api: AiLogin::Missing, ..AiState::default() });
    let device = |id: &str, name: &str, icon: &str, seen: i64, me: bool| DeviceInfo {
        id: id.into(),
        name: name.into(),
        icon: icon.into(),
        seen: Some(now - seen * MINUTE),
        me,
    };
    let tablet = device("d3", "Tablet", "tablet", 12 * 60 + 1, false);
    let devices = if phone {
        vec![device("d2", "", "smartphone", 0, true), device("d1", "PC", "monitor", 2, false), tablet]
    } else {
        vec![device("d1", "máy chính", "monitor", 0, true), device("d2", "Điện thoại", "smartphone", 2, false), tablet]
    };
    let server = "blitz.example.workers.dev".to_owned();
    st.pair.set(Pairing { server, on: true, devices, text: 12_000_000, media: 788_000_000, media_cap: 4_500_000_000 });
    let backup = |days: i64| {
        let at = four - days * 24 * 60 * MINUTE;
        Backup { path: format!(r"D:\BlitzBlitz\Sao lưu\{days}.db"), at, before_restore: false }
    };
    st.backups.set([0, 1, 3, 4].map(backup).into());
    app.local.update(|l| {
        l.backup_at = Some(four);
        l.backup_dir = r"D:\BlitzBlitz\Sao lưu".into();
        for w in &mut l.widgets {
            let first = matches!(w.kind, WidgetKind::Note | WidgetKind::Pomo);
            w.desk = if phone { w.kind != WidgetKind::Zet } else { first || w.kind == WidgetKind::Zet };
        }
    });
}

fn main() {
    let mut records = demo::tasks::records();
    records.push(demo::settings::ideas());
    records.extend(demo::settings::trash("y-tuong"));
    run_on(demo::stored(records), show);
}
