//! Từ AvatarPick.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn AvatarPick(
    #[prop(into, default = "meo".into())] who: Signal<String>, // ["meo","cun","gau-truc","ech","tho","canh-cut","nguoi-may","ma"]
    #[prop(into, default = "sky".into())] hue: Signal<&'static str>, // ["yellow","sky","coral","grape","mint","pink"]
    #[prop(into, optional)] photo: Signal<String>,
    #[prop(into, default = 112.0.into())] tile: Signal<f64>,
    #[prop(into, optional)] on_pick: On<Face>,
    #[prop(into, optional)] phone: Signal<bool>,
) -> impl IntoView {
    let has = calc(move || !photo.with(String::is_empty));
    let gap = calc(move || if tile.get() > 90.0 { 22 } else { 14 });
    let near = calc(move || if tile.get() > 90.0 { 14 } else { 10 });
    let round = calc(move || (tile.get() * 0.27).round());
    let inner = calc(move || round.get() - 3.0);
    let art = calc(move || (tile.get() * 0.86).round());
    let wide = calc(move || if phone.get() { "100%" } else { "max-content" });
    let wrap = calc(move || if phone.get() { "flex-wrap: wrap; gap: 12px 10px" } else { "gap: 14px" });
    let inset = calc(move || if phone.get() { "0 9px 0 8px" } else { "0 16px 0 13px" });
    let items = calc(move || {
        FACES
            .map(|(id, title)| {
                let on = !has.get() && who.with(|w| w == id);
                let (bg, edge) = if on { ("var(--face)", "var(--edge)") } else { ("var(--tint)", "var(--line)") };
                Item { id, title: t!(title), on, bg, edge }
            })
            .to_vec()
    });
    let now = move || Face { who: who.get_untracked(), hue: hue.get_untracked(), photo: photo.get_untracked() };
    let on_hue = move |hue| on_pick.call(Face { hue, ..now() });
    let photo_text = calc(move || if has.get() { t!("Đổi ảnh") } else { t!("Ảnh của bạn") });
    let photo_edge = calc(move || if has.get() { "var(--blue)" } else { "var(--line)" });
    let app = use_context::<App>();
    let pick = move |e: ev::Event| {
        let input: web_sys::HtmlInputElement = event_target(&e);
        let file = input.files().and_then(|f| f.get(0));
        // Xóa để chọn lại đúng ảnh đó vẫn được.
        input.set_value("");
        let Some(file) = file else { return };
        spawn_local(async move {
            let photo = bridge::photo::portrait(&file, &file.name()).await;
            // Màn có thể đã đóng trong lúc đọc file.
            if who.try_get_untracked().is_none() {
                return;
            }
            match (photo, app) {
                (Ok(photo), _) => on_pick.call(Face { photo, ..now() }),
                (Err(e), Some(app)) => app.say(e.0),
                _ => {}
            }
        });
    };
    view! {
        <div>
            <div style=css!("width: {}; display: flex; flex-direction: column; gap: {}px", wide, gap)>
                <div role="radiogroup" aria-label=t!("Nhân vật") style=css!("display: grid; grid-template-columns: repeat(4, {}px); gap: {}px", tile, near)>
                    <Each list=items key=|i, _| i let:a>
                        <button type="button" role="radio" aria-checked=at!(a.on) aria-label=at!(a.title) title=at!(a.title) data-hue=at!(hue) on:click=move |_| on_pick.call(Face { who: a.with_untracked(|a| a.id.to_owned()), photo: String::new(), ..now() }) style=css!("position: relative; width: {}px; height: {}px; box-sizing: border-box; padding: 0; border: 2px solid {}; border-bottom-width: 6px; border-radius: {}px; background: {}; cursor: pointer", tile, tile, a.edge, round, a.bg)>
                            <span style=css!("position: absolute; inset: 0; overflow: hidden; border-radius: {}px; display: flex; align-items: flex-end; justify-content: center", inner)>
                                <Avatar who=sig!(a.id) size=art bare=true />
                            </span>
                            <Show when=yes!(a.on)>
                                <span aria-hidden="true" style="position: absolute; right: -8px; top: -8px; width: 28px; height: 28px; box-sizing: border-box; border: 3px solid var(--paper); border-radius: 50%; background: #2560f0; display: flex; align-items: center; justify-content: center">
                                    <Icon icon="check" size=15.0 fill="none" stroke="#ffffff" w=4.0 />
                                </span>
                            </Show>
                        </button>
                    </Each>
                </div>
                <div style=css!("display: flex; align-items: center; justify-content: space-between; {}", wrap)>
                    <ColorPick phone=phone hue=hue on_pick=on_hue />
                    <label style=css!("position: relative; height: 44px; box-sizing: border-box; padding: {}; background: var(--paper); border: 2px solid {}; border-bottom: 5px solid {}; border-radius: 14px; display: flex; align-items: center; gap: 8px; color: var(--ink-2); font: 800 15px/1 Nunito, sans-serif; white-space: nowrap; cursor: pointer", inset, photo_edge, photo_edge)>
                        <Icon icon="image" size=19.0 fill="none" stroke="var(--ink-2)" w=2.6 />
                        <span>{txt!(photo_text)}</span>
                        <input type="file" accept="image/*" aria-label=t!("Chọn ảnh từ máy") on:input=pick style="position: absolute; inset: 0; width: 100%; height: 100%; opacity: 0; cursor: pointer" />
                    </label>
                </div>
            </div>
        </div>
    }
}

/// Nhân vật có sẵn và tên đọc lên.
pub const FACES: [(&str, &str); 8] = [
    ("meo", vi!("Mèo")),
    ("cun", vi!("Cún")),
    ("gau-truc", vi!("Gấu trúc")),
    ("ech", vi!("Ếch")),
    ("tho", vi!("Thỏ")),
    ("canh-cut", vi!("Cánh cụt")),
    ("nguoi-may", vi!("Người máy")),
    ("ma", vi!("Ma nhỏ")),
];

#[derive(Clone)]
struct Item {
    id: &'static str,
    title: &'static str,
    on: bool,
    bg: &'static str,
    edge: &'static str,
}
