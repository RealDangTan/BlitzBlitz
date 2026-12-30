//! Khung ngoài của app: mở dữ liệu, chọn màn, và lớp trên desktop. Từng màn nằm ở crate riêng.

use blitz_core::wire::Go;
use blitz_core::{Lang, lang};
use kit::prelude::*;

fn main() {
    // Ghi lỗi ra, rồi để `boot.js` mở lại trang.
    std::panic::set_hook(Box::new(|info| {
        console_error_panic_hook::hook(info);
        if let Ok(fell) = web_sys::Event::new("blitz-fell") {
            let _ = window().dispatch_event(&fell);
        }
    }));
    lang::load(include_str!("../../../core/src/en.tsv"));
    if document().document_element().is_some_and(|root| root.get_attribute("lang").as_deref() == Some("en")) {
        lang::set(Lang::En);
    }
    // Leptos tự làm việc này lúc dựng trang, nhưng ở đây dữ liệu được mở trước.
    let _ = any_spawner::Executor::init_wasm_bindgen();
    let label = bridge::window_name();
    let desk = label.starts_with("desk-");
    let touch = !desk && on_android();
    if let Some(root) = document().document_element() {
        for (name, on) in [("data-desk", desk), ("data-touch", touch)] {
            if on {
                let _ = root.set_attribute(name, "");
            }
        }
    }
    keep_drops_out();
    #[cfg(feature = "demo")]
    seed();
    spawn_local(async move {
        match App::open().await {
            Ok(app) => mount_to_body(move || {
                provide_context(app);
                look(app);
                calm(app);
                if desk { view! { <widgets::Desk /> }.into_any() } else { view! { <Main touch=touch /> }.into_any() }
            }),
            Err(e) => mount_to_body(move || view! { <Broken why=e.0 /> }),
        }
    });
}

/// File thả trượt ra ngoài chỗ nhận thì bỏ qua. Không chặn thì cửa sổ mở luôn file đó, đè lên cả app.
fn keep_drops_out() {
    let hush = |e: ev::DragEvent| {
        let Some(d) = e.data_transfer().filter(|d| !e.default_prevented() && d.types().includes(&"Files".into(), 0)) else { return };
        e.prevent_default();
        d.set_drop_effect("none");
    };
    std::mem::forget((window_event_listener(ev::dragover, hush), window_event_listener(ev::drop, hush)));
}

/// Đang chạy trên điện thoại hoặc tablet. Trên trình duyệt của PC thì mở bằng `?phone` hoặc `?tablet`.
fn on_android() -> bool {
    let agent = window().navigator().user_agent().unwrap_or_default();
    let asked = bridge::web::search();
    agent.contains("Android") || asked.contains("phone") || asked.contains("tablet")
}

/// Dữ liệu của bản vẽ, để xem app trong trình duyệt: `?sample`. Thêm `&zet` để Zét đứng sẵn trên desktop.
#[cfg(feature = "demo")]
fn seed() {
    if bridge::web::search().contains("sample") {
        let phone = on_android();
        let disk = demo::profile::disk(phone);
        let mut local = blitz_core::wire::Local::default();
        let zet = local.widgets.iter_mut().filter(|w| w.kind == blitz_core::wire::WidgetKind::Zet);
        zet.for_each(|w| w.on = bridge::web::search().contains("zet"));
        // `?sample&lang=en`: bản vẽ chỉ có dữ liệu tiếng Việt, nhưng chữ của app thì xem được bằng tiếng Anh.
        let mut all = demo::everything();
        if bridge::web::search().contains("lang=en") {
            all.extend(demo::stored([blitz_core::Prefs { created: Some(1), lang: Lang::En, ..Default::default() }.into()]));
        }
        all.extend(demo::stored(bridge::web::shell::more()));
        bridge::web::seed(demo::clock(), all, local, demo::profile::paths(phone));
        bridge::web::disk::put(disk.roots, disk.dirs, disk.files, disk.skipped);
        bridge::web::shell::run();
    }
    // Bài thử giả phím tắt và lời nhắc: `dispatchEvent(new CustomEvent('blitz', { detail: '{"event":"go","body":"quick_add"}' }))`.
    let said = window_event_listener_untyped("blitz", |e| {
        use wasm_bindgen::JsCast;
        let detail = e.dyn_into::<web_sys::CustomEvent>().ok().and_then(|e| e.detail().as_string());
        if let Some(event) = detail.and_then(|d| serde_json::from_str(&d).ok()) {
            bridge::web::say(event);
        }
    });
    std::mem::forget(said);
}

/// Giao diện sáng hay tối, và ngôn ngữ. `look.js` đọc lại hai thứ này ở lần mở sau, trước khi dữ liệu kịp mở.
/// Đổi ngôn ngữ thì tải lại trang, nên không câu nào còn sót ở ngôn ngữ cũ.
fn look(app: App) {
    let look = app.memo(move |d, _| (d.prefs().theme, d.lang(app.local.with(|l| l.first_lang))));
    lang::set(look.get_untracked().1);
    Effect::new(move |was: Option<Lang>| {
        let (theme, lang) = look.get();
        if let Ok(Some(store)) = window().local_storage() {
            let _ = store.set_item("blitz-look", &serde_json::json!({ "theme": theme, "lang": lang }).to_string());
        }
        if let Some(root) = document().document_element() {
            let _ = root.set_attribute("data-theme", theme.as_str());
            let _ = root.set_attribute("lang", if lang == Lang::En { "en" } else { "vi" });
        }
        if was.is_some_and(|was| was != lang) {
            let _ = window().location().reload();
        }
        lang
    });
}

/// "Giảm chuyển động" trong Cài đặt.
fn calm(app: App) {
    let calm = app.memo(|d, _| d.prefs().calm);
    Effect::new(move |_| {
        if let Some(root) = document().document_element() {
            let _ = if calm.get() { root.set_attribute("data-calm", "") } else { root.remove_attribute("data-calm") };
        }
    });
}

#[component]
fn Main(touch: bool) -> impl IntoView {
    let app = App::here();
    // Mở app là vào thẳng Tasks, ở Inbox.
    let tab = RwSignal::new("tasks");
    // Tablet cầm dọc thì theo điện thoại, nằm ngang thì theo máy tính. `?phone` thì luôn là điện thoại.
    let layout = kit::screen::watch_layout(touch, bridge::web::search().contains("phone"));
    let frame = Frame { go: On::from(move |to| tab.set(to)), phone: layout.get_untracked(), touch, fake_keys: 0.0 };
    provide_context(frame);
    // Trạng thái của từng màn sống ở đây, nên rời màn rồi quay lại, hay xoay máy, vẫn thấy đúng chỗ cũ.
    let (tasks, habit, profile) = (tasks::State::new(), habit::State::new(), profile::State::new());
    provide_context(board::State::new());
    provide_context(settings::State::new());
    provide_context(tasks);
    tasks::listen_due(app);
    if !touch {
        kit::keys::watch_alt();
    }

    // Phần nền hoặc màn khác nhờ mở một chỗ. Màn nhận được thì tự xử lý phần còn lại rồi xóa lời nhờ.
    Effect::new(move |_| {
        let to = app.go.with(|go| match go {
            Some(Go::Task(_) | Go::QuickAdd | Go::Voice) => Some("tasks"),
            Some(Go::Habit(_)) => Some("habit"),
            Some(Go::Settings(_)) => Some("settings"),
            Some(Go::Board { .. }) => Some("board"),
            Some(Go::Shop(_)) => Some("profile"),
            Some(Go::Isle) | None => None,
        });
        if let Some(to) = to {
            tab.set(to);
        }
    });

    let known = app.memo(|d, _| d.me().onboarded.is_some());
    // Điện thoại và tablet không có lớp trên desktop, nên Đảo nhỏ trượt lên trên màn đang mở.
    let isle = RwSignal::new(false);
    Effect::new(move |_| {
        if known.get() && app.go.with(|go| *go == Some(Go::Isle)) {
            app.go.set(None);
            isle.set(touch);
        }
    });
    // Màn cần có lúc này, và màn đang hiện: giữa hai cái là một cảnh chuyển. Chuỗi trống là màn chào.
    // Bấm lại đúng tab đang mở thì không dựng lại màn, kẻo chữ đang gõ mất con trỏ.
    let want = Memo::new(move |_| if known.get() { tab.get() } else { "" });
    let shown = RwSignal::new(want.get_untracked());
    Effect::new(move |_| {
        let (from, to) = (shown.get_untracked(), want.get());
        if from == to {
            return;
        }
        scene(way(from, to, layout.get_untracked()), move || {
            // Bấm hai tab liền nhau thì cảnh nào chạy cũng lấy màn mới nhất.
            let to = want.get_untracked();
            if shown.get_untracked() != to {
                shown.set(to);
            }
        });
    });
    let screens = move || {
        let now = shown.get();
        if now.is_empty() {
            // Màn chào tự đổi bố cục, kẻo xoay máy là mất cái tên đang gõ.
            return view! { <settings::OnboardScreen layout=layout /> }.into_any();
        }
        let phone = layout.get();
        provide_context(Frame { phone, ..frame });
        provide_context(tasks.turned(phone));
        provide_context(habit.turned(phone));
        provide_context(profile.turned(phone));
        let screen = match now {
            "profile" => view! { <profile::ProfileScreen /> }.into_any(),
            "board" => view! { <board::BoardScreen corner=zet_corner /> }.into_any(),
            "habit" => view! { <habit::HabitScreen /> }.into_any(),
            "settings" => view! { <settings::SettingsScreen /> }.into_any(),
            _ => view! { <tasks::TasksScreen /> }.into_any(),
        };
        // Màn Tasks tự hiện thẻ nhắc cạnh Zét của nó, trừ lúc vừa quay lại app trên điện thoại mà có tấm đang che. Lời nhắc
        // Habit trên điện thoại thì ở `DueFull` bên dưới.
        let over = now == "tasks";
        let screen = if over && !touch { screen } else { (screen, view! { <tasks::DueCorner over=over /> }).into_any() };
        // Hai kiểu khác nhau, để xoay máy là dựng màn mới hẳn chứ không vá bố cục này thành bố cục kia.
        if phone { screen } else { (screen, ()).into_any() }
    };
    view! {
        {screens}
        <Show when=move || isle.get()>
            <widgets::IsleSheet on_close=On::from(move |_| isle.set(false)) />
        </Show>
        <Show when=move || known.get()>
            <settings::UpdateCard phone=layout />
            <tasks::DueFull />
        </Show>
    }
}

/// Màn mới tới từ phía nào, theo thứ tự trong Rail (trên xuống) và TabBar (trái sang phải).
fn way(from: &str, to: &str, phone: bool) -> Way {
    let at = |tab: &str| ["tasks", "habit", "board", "profile", "settings"].iter().position(|t| *t == tab);
    let (Some(a), Some(b)) = (at(from), at(to)) else { return Way::Swap };
    match (phone, a < b) {
        (true, true) => Way::In,
        (true, false) => Way::Out,
        (false, true) => Way::Below,
        (false, false) => Way::Above,
    }
}

/// Zét ở góc màn Board. Khung chat thuộc crate `tasks`, còn Board không biết tới crate đó.
fn zet_corner(lift: Signal<f64>) -> AnyView {
    view! { <tasks::BoardZet lift=lift /> }.into_any()
}

/// Không đọc được dữ liệu thì nói thẳng, thay vì hiện app trống như thể mọi việc đã mất.
#[component]
fn Broken(why: String) -> impl IntoView {
    view! {
        <div style="height: 100vh; box-sizing: border-box; padding: 40px; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 16px; text-align: center; color: var(--ink); font: 700 16px/1.45 Nunito, 'Segoe UI', sans-serif">
            <Zet size=96.0 />
            <h1 style="margin: 0; font: 800 26px/1.2 'Baloo 2', Nunito, sans-serif">{t!("Chưa mở được dữ liệu")}</h1>
            <p style="margin: 0; max-width: 460px">{why}</p>
            <Button label=t!("Thử lại") icon="rotate-cw" on_press=On::from(|_| { let _ = window().location().reload(); }) />
        </div>
    }
}
