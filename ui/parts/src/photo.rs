use crate::prelude::*;

/// Ảnh trong app: `media:<id>`, `file:<id project>/<đường dẫn>` hoặc một địa chỉ. Tên khác thì là ảnh vẽ sẵn của [`Pic`].
///
/// Ảnh từ máy khác có khi chưa về tới đây. Lúc đó hiện một ô chờ, và thử lại mỗi khi dữ liệu đổi.
#[component]
pub fn Photo(
    #[prop(into)] src: Signal<String>,
    #[prop(into, optional)] label: Signal<String>,
    #[prop(into, default = "auto".into())] height: Signal<String>,
    #[prop(into, optional)] radius: Signal<f64>,
    /// `src` là một đoạn phim: hiện khung hình đầu của nó.
    #[prop(into, optional)]
    video: Signal<bool>,
    /// Hiện trọn ảnh trong khung thay vì cắt cho đầy.
    #[prop(into, optional)]
    contain: Signal<bool>,
    /// Bề ngang chia bề cao, báo khi ảnh đã tải xong.
    #[prop(into, optional)]
    on_ratio: On<f64>,
) -> impl IntoView {
    let url = Memo::new(move |_| src.with(|s| photo_url(s)));
    let drawn = calc(move || url.with(Option::is_none));
    let still = calc(move || url.with(Option::is_some) && !video.get());
    let film = calc(move || url.with(Option::is_some) && video.get());
    // Hai số lẻ là đủ để xếp chỗ, và giống nhau dù ảnh thật hay ảnh vẽ.
    let tell = move |w: f64, h: f64| {
        if h > 0.0 {
            on_ratio.call((w / h * 100.0).round() / 100.0);
        }
    };
    let frame = NodeRef::<html::Div>::new();
    Effect::new(move |_| {
        src.track();
        let Some(view) = frame.get().and_then(|f| f.first_element_child()?.get_attribute("viewBox")) else { return };
        let mut size = view.split(' ').skip(2).filter_map(|n| n.parse().ok());
        if let (Some(w), Some(h)) = (size.next(), size.next()) {
            tell(w, h);
        }
    });

    let lost = RwSignal::new(false);
    let turn = RwSignal::new(0_u32);
    let app = use_context::<App>();
    Effect::new(move |_| {
        url.track();
        lost.set(false);
    });
    Effect::new(move |was: Option<bool>| {
        let now = lost.get();
        if let Some(app) = app.filter(|_| now) {
            app.with(|_| ());
            if was == Some(true) {
                turn.update(|n| *n += 1);
            }
        }
        now
    });
    let loaded = move |e: ev::Event| {
        lost.set(false);
        let img = event_target::<web_sys::HtmlImageElement>(&e);
        tell(img.natural_width() as f64, img.natural_height() as f64);
    };
    let failed = move |_: ev::ErrorEvent| lost.set(true);
    // Đổi phần sau dấu # thì trình duyệt tải lại, mà địa chỉ vẫn là một.
    let address = calc(move || {
        let url = url.get().unwrap_or_default();
        match (video.get(), turn.get()) {
            (true, n) => format!("{url}#t=0.1&n={n}"),
            (_, 0) => url,
            (_, n) => format!("{url}#{n}"),
        }
    });
    let full = calc(move || (height.get() == "100%").then_some("height: 100%"));
    let show = calc(move || if lost.get() { "none" } else { "block" });
    let fit = calc(move || if contain.get() { "contain" } else { "cover" });
    let tall = calc(move || height.get() == "auto");
    let room = calc(move || if tall.get() { "min-height: 140px".to_owned() } else { format!("height: {}", height.get()) });
    view! {
        <Show when=yes!(drawn)>
            <Pic art=src height=height radius={radius} {..} node_ref=frame />
        </Show>
        <Show when=move || !drawn.get()>
            <div style=at!(full)>
                <Show when=yes!(still)>
                    <img src=at!(address) alt=at!(label) draggable="false" on:load=loaded on:error=failed style=css!("display: {}; width: 100%; height: {}; object-fit: {}; border-radius: {}px", show, height, fit, radius) />
                </Show>
                <Show when=yes!(film)>
                    <video src=at!(address) aria-label=at!(label) preload="metadata" prop:muted=true playsinline on:loadeddata=move |_| lost.set(false) on:error=failed style=css!("display: {}; width: 100%; height: {}; object-fit: cover; border-radius: {}px; background: #23284a", show, height, radius) />
                </Show>
                <Show when=yes!(lost)>
                    <div role="img" aria-label=t!("Ảnh chưa có trên máy này") title=t!("Ảnh chưa có trên máy này") style=css!("{}; box-sizing: border-box; border-radius: {}px; background: #f1f4fd; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 6px; color: #666c8f; font-size: 14px; font-weight: 700", room, radius)>
                        <Icon icon="image" size=24.0 fill="#ffffff" stroke="#a3abc9" w=2.0 />
                        <Show when=yes!(tall)>
                            <span>{t!("Ảnh chưa có trên máy này")}</span>
                        </Show>
                    </div>
                </Show>
            </div>
        </Show>
    }
}

/// Địa chỉ của ảnh trong app. `None` là ảnh vẽ sẵn.
pub fn photo_url(src: &str) -> Option<String> {
    if let Some(id) = src.strip_prefix("media:") {
        Some(bridge::url(&format!("media/{id}")))
    } else if let Some(path) = src.strip_prefix("file:") {
        Some(bridge::url(&format!("file/{path}")))
    } else {
        ["https://", "http://", "data:", "blob:"].iter().any(|p| src.starts_with(p)).then(|| src.to_owned())
    }
}

/// Bề ngang và bề cao thật của một ảnh, đã tính cả dấu xoay trong file. `None` khi không mở được ảnh.
pub async fn real_size(url: &str) -> Option<(f64, f64)> {
    let img = web_sys::HtmlImageElement::new().ok()?;
    let ready = js_sys::Promise::new(&mut |ok, no| {
        img.set_onload(Some(&ok));
        img.set_onerror(Some(&no));
    });
    img.set_src(url);
    wasm_bindgen_futures::JsFuture::from(ready).await.ok()?;
    let (w, h) = (f64::from(img.natural_width()), f64::from(img.natural_height()));
    (w > 0.0 && h > 0.0).then_some((w, h))
}
