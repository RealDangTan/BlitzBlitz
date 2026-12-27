//! Bản mới của app: thẻ báo nằm trên mọi màn, và nhóm "Bản cập nhật" trong Cài đặt. Cả hai chỉ hiện điều phần nền đang làm, xem
//! `shell/src/update.rs`. Chỉ có trong code, chưa có trên bản vẽ.

use crate::parts::{Ctl, Line};
use crate::prelude::*;
use blitz_core::wire::{Fresh, Stage};

/// Bấm "Cập nhật". Từ đây phần nền tự lo: tải nốt, sao lưu, cài. Máy tính thì app tắt rồi tự mở lại.
fn go(app: App) {
    spawn_local(async move {
        if let Err(e) = api::update_go().await {
            app.say(e.0);
        }
    });
}

fn go_label(by_hand: bool) -> &'static str {
    if by_hand { t!("Mở trang tải") } else { t!("Cập nhật") }
}

fn megabytes(fresh: &Fresh) -> u64 {
    fresh.bytes.div_ceil(1_000_000)
}

/// Các dòng của nhóm "Bản cập nhật". Trống khi đang mở trong trình duyệt.
pub(crate) fn lines(app: App, touch: bool) -> Vec<Line> {
    let u = app.update.get();
    if u.now.is_empty() {
        return Vec::new();
    }
    let version = u.fresh.as_ref().map(|f| f.version.clone()).unwrap_or_default();
    let press = move |_: ev::MouseEvent| go(app);
    let get = Ctl::button(go_label(u.by_hand), "primary", "download", press);
    let (note, ctl) = match u.stage {
        Stage::Idle => {
            let check = move |_: ev::MouseEvent| {
                spawn_local(async move {
                    match api::update_check().await {
                        Ok(true) => {}
                        Ok(false) => app.say(t!("Bạn đang dùng bản mới nhất.")),
                        Err(e) => app.say(e.0),
                    }
                });
            };
            (String::new(), vec![Ctl::button(t!("Kiểm tra"), "soft", "refresh-cw", check)])
        }
        Stage::Asking => (String::new(), vec![Ctl::text(t!("Đang xem có bản mới không…"))]),
        Stage::Found => (t!("Đã có bản {version}", version), vec![get]),
        Stage::Getting(part) => (
            t!("Đang tải bản {version}", version),
            vec![Ctl::meter(t!("Đang tải bản mới"), f64::from(part), "sky"), Ctl::text(format!("{part}%"))],
        ),
        Stage::Ready => (t!("Bản {version} đã tải xong", version), vec![get]),
        Stage::Installing => (String::new(), vec![Ctl::text(t!("Đang cài…"))]),
    };
    let mut out = vec![Line::new(t!("Đang dùng bản {}", u.now), ctl).note(note)];
    // Bản chạy thẳng không tự cài được, nên cũng không tải sẵn.
    if !u.by_hand {
        let name = t!("Tự tải bản mới");
        let on = app.local.with(|l| l.auto_update);
        let flip = On::from(move |_| app.set_local(|l| l.auto_update = !l.auto_update));
        let note = if touch { t!("Chỉ tải khi có Wi-Fi. App chỉ cài khi bạn bấm Cập nhật") } else { t!("App chỉ cài khi bạn bấm Cập nhật") };
        out.push(Line::new(name, [Ctl::switch(name, on, flip)]).note(note));
    }
    out
}

/// Thẻ "Có bản mới", ở góc trên bên phải của mọi màn; trên điện thoại thì hết bề ngang.
#[component]
pub fn UpdateCard(#[prop(into)] phone: Signal<bool>) -> impl IntoView {
    let app = App::here();
    let touch = Frame::here().touch;
    let on = Memo::new(move |_| app.update.with(|u| u.is_news()));
    let version = calc(move || app.update.with(|u| u.fresh.as_ref().map(|f| f.version.clone()).unwrap_or_default()));
    let notes = calc(move || app.update.with(|u| u.fresh.as_ref().map(|f| f.notes.clone()).unwrap_or_default()));
    let stage = calc(move || app.update.with(|u| u.stage));
    let by_hand = calc(move || app.update.with(|u| u.by_hand));
    // Đã bấm Cập nhật thì chỉ còn đợi, không còn gì để chọn.
    let busy = calc(move || app.update.with(|u| u.asked));
    let part = calc(move || if let Stage::Getting(p) = stage.get() { Some(f64::from(p)) } else { None });
    let under = calc(move || match (stage.get(), by_hand.get()) {
        (Stage::Getting(p), _) => t!("Đang tải, được {p}%", p),
        (Stage::Installing, _) if touch => t!("Đang cài. Android sẽ tắt app, bạn mở lại sau một lát nhé").into(),
        (Stage::Installing, _) => t!("Đang cài. App sẽ tắt rồi tự mở lại").into(),
        (_, true) => t!("Bản bạn đang dùng không tự cài được, nên cần tải tay").into(),
        (Stage::Ready, _) => t!("Đã tải xong, sẵn sàng cài").into(),
        _ => app.update.with(|u| u.fresh.as_ref().map(|f| t!("Cần tải {} MB", megabytes(f))).unwrap_or_default()),
    });
    let label = calc(move || go_label(by_hand.get()).to_owned());
    let press = On::from(move |_| go(app));
    let later = On::from(move |_| {
        app.update.update(|u| u.later = true);
        spawn_local(async move {
            let _ = api::update_later().await;
        });
    });
    let at = calc(move || if phone.get() { "left: 12px; right: 12px; top: calc(var(--safe-top, 0px) + 12px)" } else { "width: 340px; right: 20px; top: 20px" });
    view! {
        <Show when=yes!(on)>
            // Dưới thẻ nhắc giờ (56): lời nhắc luôn quan trọng hơn.
            <section role="status" aria-label=t!("Có bản mới") style=css!("position: fixed; {}; z-index: 55; box-sizing: border-box; padding: 16px; border: 2px solid var(--line); border-bottom-width: 5px; border-radius: 20px; background: var(--paper); color: var(--ink); display: flex; flex-direction: column; gap: 12px; animation: bz-drop .24s ease", at)>
                <div style="display: flex; align-items: center; gap: 12px">
                    <span data-hue="mint" aria-hidden="true" style="flex: none; width: 44px; height: 44px; box-sizing: border-box; border-radius: 14px; background: var(--face); border-bottom: 4px solid var(--edge); display: flex; align-items: center; justify-content: center">
                        <Icon icon="gift" size=23.0 fill="none" stroke="var(--hink)" w=2.6 />
                    </span>
                    <div style="min-width: 0">
                        <div style="font: 800 19px/1.2 'Baloo 2', Nunito, sans-serif">{move || t!("Có bản {}", version.get())}</div>
                        <div style="font: 700 14px/1.35 Nunito, sans-serif; color: var(--ink-2)">{txt!(under)}</div>
                    </div>
                </div>
                <ul style="margin: 0; padding: 0 0 0 20px; max-height: 30vh; overflow-y: auto; display: flex; flex-direction: column; gap: 4px; font: 600 15px/1.4 Nunito, sans-serif">
                    {move || notes.get().iter().map(|n| view! { <li>{n.text().to_owned()}</li> }).collect_view()}
                </ul>
                {move || part.get().map(|_| view! { <Meter value=calc(move || part.get().unwrap_or_default()) label=t!("Đang tải bản mới") fill=true /> })}
                <Show when=move || !busy.get()>
                    <div style="display: flex; justify-content: flex-end; gap: 8px">
                        <Button label=t!("Để sau" @ "nút") kind="plain" on_press=later />
                        <Button label=label on_press=press />
                    </div>
                </Show>
            </section>
        </Show>
    }
}
