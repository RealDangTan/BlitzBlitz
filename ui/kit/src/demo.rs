//! Trang trưng bày: vẽ một component với các prop cho sẵn, để so với bản vẽ. Không có trong bản phát hành.

use blitz_core::t;
use crate::app::App;
use crate::on::On;
use crate::screen::Frame;
use blitz_core::ledger::Stored;
use blitz_core::wire::{Local, Snapshot};
use blitz_core::Clock;
use leptos::prelude::*;
use serde_json::Value;

/// Prop của bản vẽ, tên viết kiểu JavaScript.
#[derive(Clone)]
pub struct Props(pub Value);

impl Props {
    pub fn has(&self, key: &str) -> bool {
        !self.0[key].is_null()
    }

    pub fn text(&self, key: &str) -> String {
        match &self.0[key] {
            Value::String(s) => s.clone(),
            Value::Null => String::new(),
            v => v.to_string(),
        }
    }

    /// Một trong các chữ cố định, như `kind` hay `hue`.
    pub fn word(&self, key: &str) -> &'static str {
        self.text(key).leak()
    }

    pub fn num(&self, key: &str) -> f64 {
        self.0[key].as_f64().or_else(|| self.0[key].as_str()?.parse().ok()).unwrap_or_default()
    }

    pub fn flag(&self, key: &str) -> bool {
        matches!(&self.0[key], Value::Bool(true)) || self.0[key] == "true"
    }

    /// Danh sách hay object, đọc vào kiểu của component.
    pub fn json<T: serde::de::DeserializeOwned>(&self, key: &str) -> Option<T> {
        self.has(key).then(|| serde_json::from_value(self.0[key].clone()).unwrap_or_else(|e| panic!("{key}: {e}")))
    }

    /// `"fn"` trên bản vẽ: có gắn hàm, chỉ ghi ra console.
    pub fn on<E: std::fmt::Debug + 'static>(&self, key: &'static str) -> On<E> {
        if self.has(key) { On::from(move |e: E| leptos::logging::log!("{key} {e:?}")) } else { On::default() }
    }
}

fn query(key: &str) -> Option<String> {
    let search = window().location().search().ok()?;
    let at = search.trim_start_matches('?').split('&').find_map(|p| p.strip_prefix(key)?.strip_prefix('='))?.to_owned();
    js_sys::decode_uri_component(&at).ok().map(String::from)
}

/// Mở `?show=<Tên>&props=<JSON>`.
pub fn run(show: fn(&str, &Props) -> Option<AnyView>) {
    run_on(Vec::new(), show);
}

/// Như [`run`], trên một bộ dữ liệu có sẵn: `run_on(demo::stored(demo::tasks::records()), show)`. Mọi `App::act` chạy
/// thật trên bộ đó. Prop `phone` bật khung điện thoại.
pub fn run_on(stored: Vec<Stored>, show: fn(&str, &Props) -> Option<AnyView>) {
    std::panic::set_hook(Box::new(|e| leptos::logging::error!("{e}")));
    let name = query("show").unwrap_or_default();
    let props = Props(query("props").and_then(|p| serde_json::from_str(&p).ok()).unwrap_or_default());
    // Thứ Năm 24/12/2026, 9:41, giờ Việt Nam.
    let clock = Clock::new(1_798_080_060_000, 420);
    let open = Snapshot { device: "web".into(), stored: stored.clone(), ..Snapshot::default() };
    crate::bridge::web::seed(clock, stored, Local::default(), Default::default());
    mount_to_body(move || {
        provide_context(App::new(open, clock, true));
        provide_context(Frame { go: On::default(), phone: props.flag("phone"), touch: props.flag("phone"), fake_keys: 248.0 });
        let page = show(&name, &props).unwrap_or_else(|| t!("chưa có {name} trong trang trưng bày", name).into_any());
        view! { <div id="dc-root">{page}</div> }
    });
}
