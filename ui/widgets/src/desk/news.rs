//! Nghe phần nền và dữ liệu, rồi báo cho Zét, chuông, thanh widget và trò chơi.

use super::rows;
use super::state::{State, hosts, pops};
use crate::prelude::*;
use crate::sound;
use blitz_core::model::Did;
use blitz_core::remind;
use blitz_core::wire::{Desk as News, Drift, WidgetKind};
use blitz_core::{PomoKind, habits, jar};
use std::time::Duration;

/// Gọi một lần khi dựng cửa sổ.
pub fn listen(s: State) {
    let app = s.app;
    let stage = s.stage.get_untracked();
    let first = stage.primary && !stage.low;
    let high = !stage.low;

    Effect::new(move |_| match app.desk.get() {
        Some((_, News::Cursor { x, y })) => untrack(|| s.cursor((x, y))),
        Some((_, News::Bar)) => untrack(|| s.toggle()),
        Some((_, News::Note)) => untrack(|| {
            if !s.open.get_untracked() {
                s.show(false);
            }
            s.new_note();
        }),
        Some((_, News::Shut)) => untrack(|| {
            s.shut_card();
        }),
        Some((_, News::Add)) => untrack(|| s.open_quick()),
        None => {}
    });
    Effect::new(move |was: Option<Option<Drift>>| {
        let now = app.drift.get();
        untrack(|| s.welcome(was.flatten(), now.clone()));
        now
    });
    Effect::new(move |was: Option<bool>| {
        // Khối trượt ra từ mép cũng cần biết chuột ở đâu, để cất vào khi chuột rời nó.
        let open = s.open.get() || s.out.with(Option::is_some);
        // Lần đầu cũng báo, vì trang có thể vừa được nạp lại khi thanh đang mở.
        if was != Some(open) && bridge::is_native() {
            spawn_local(async move {
                let _ = api::bar(open).await;
            });
        }
        open
    });
    // Lần trước người dùng khóa thanh cho mở mãi.
    if first && app.local.with_untracked(|l| l.bar.on && l.bar.keep) {
        s.open.set(true);
    }

    // Câu thông báo tự tắt.
    Effect::new(move |_| {
        if app.said.with(Option::is_some) {
            s.later("said", 6000, move || app.said.set(None));
        } else {
            s.stop("said");
        }
    });

    // Người dùng bấm sang app khác: lưu chữ đang gõ, thôi chọn ghi chú, và đóng thanh vừa mở bằng phím tắt.
    let blur = window_event_listener(ev::blur, move |_| {
        if s.held.try_get_untracked() == Some(false) {
            s.unpick();
            s.left_app();
            // Bấm ra ngoài là bấm vào app bên dưới, nên lớp này chỉ biết qua việc mất bàn phím.
            s.later("pop", 150, move || {
                if !document().has_focus().unwrap_or(true) {
                    s.close_pop();
                }
            });
        }
    });
    on_cleanup(move || blur.remove());

    seconds(s);
    pomodoro(s, first);
    if high {
        cheer(s);
        jar_full(s);
        reminders(s);
    }
}

/// Đồng hồ chạy từng giây, chỉ khi có đồng hồ để xem.
fn seconds(s: State) {
    let live = Memo::new(move |_| {
        let runs = s.app.with(|d| d.pomo_now().is_some_and(|p| p.ends.is_some()));
        let others = [WidgetKind::Now, WidgetKind::Line, WidgetKind::Flow, WidgetKind::Mate];
        // Cái nào chỉ nằm trong thanh thì chỉ cần giây khi thanh mở.
        let seen = |kind: WidgetKind| {
            let w = s.widget(kind);
            w.on && (w.desk || kind.is_fixed())
        };
        runs && (s.open.get() || s.pin(WidgetKind::Pomo, 1).is_some() || others.into_iter().any(seen))
    });
    Effect::new(move |_| {
        if live.get() {
            s.second.update(|n| *n += 1);
            let tick = set_interval_with_handle(move || s.second.update(|n| *n += 1), Duration::from_secs(1));
            on_cleanup(move || tick.iter().for_each(IntervalHandle::clear));
        }
    });
}

fn pomodoro(s: State, first: bool) {
    let app = s.app;
    // Hết giờ thì phần nền đã sang lượt sau rồi mới báo. Tin này tới mọi cửa sổ, nên chỉ một cửa sổ kêu: cửa sổ trên
    // desktop của màn hình chính. Nó luôn sống, kể cả khi đồng hồ đang nép, chưa ghim, hay app đã thu xuống khay.
    Effect::new(move |_| {
        let Some((_, over)) = app.pomo.get() else { return };
        if !first {
            return;
        }
        untrack(|| {
            sound::chime(s.widget(WidgetKind::Pomo).options.bell, over);
            if !pops(app) {
                return;
            }
            let next = app.peek(|d| d.pomo_now().map(rows::rest_text));
            match next.filter(|_| over == PomoKind::Work) {
                Some(rest) => s.hop(rest),
                None => s.hop(t!("Vào lượt mới nhé?")),
            }
        });
    });
}

/// Zét nhảy mừng khi có việc vừa xong, dù xong ở cửa sổ nào hay trên điện thoại.
fn cheer(s: State) {
    let app = s.app;
    let last = app.memo(|d, _| {
        let c = d.completions.values().filter(|c| c.created.is_some()).max_by_key(|c| (c.created, c.id.clone()))?;
        let part = |h: &blitz_core::Habit| Some((habits::times_on(d, &h.id, c.day), h.per_day())).filter(|(n, goal)| n < goal);
        let text = match (c.what, d.habits.get(&c.of).and_then(part)) {
            (Did::Habit, Some((n, goal))) => t!("{}, {n}/{goal} rồi!", c.title, n, goal),
            (Did::Habit, None) => t!("{}, xong!", c.title),
            _ => t!("Xong rồi, giỏi ghê!").into(),
        };
        Some((c.created.unwrap_or_default(), c.id.clone(), text))
    });
    Effect::new(move |was: Option<(Millis, Id)>| {
        let Some((at, id, text)) = last.get() else { return was.unwrap_or_default() };
        let fresh = was.is_some_and(|(seen, of)| at >= seen && id != of) && app.now().now - at < 10_000;
        if fresh && untrack(|| s.has_zet()) {
            s.hop(text);
        }
        (at, id)
    });
}

/// Hũ quà vừa đầy thì Zét báo một lần. Mở app ra mà hũ đã đầy sẵn thì thôi: từ hôm sau màn Tasks sẽ hỏi.
fn jar_full(s: State) {
    let open = s.app.memo(|d, _| jar::open(d).map(|j| (j.is_full(), j.jar)));
    Effect::new(move |was: Option<Option<(Id, bool)>>| {
        let now = open.get();
        if let Some((true, j)) = &now
            && was.flatten() == Some((j.id.clone(), false))
            && untrack(|| pops(s.app) && hosts(s.app, s.stage))
        {
            let text = t!("Hũ “{}” đầy rồi, nhận quà thôi!", j.name);
            // Nhường câu mừng việc vừa xong nói trước.
            s.later("jar", 3400, move || s.tell_for(text, 6000));
        }
        now.map(|(full, j)| (j.id, full))
    });
}

fn reminders(s: State) {
    let app = s.app;
    app.watch_due();
    app.fetch_due();
    // Mọi màn hình cùng nghe, nhưng chỉ nơi Zét đứng mới rung chuông. Thẻ hiện trong app thì chuông vẫn rung ở đây, vì cửa
    // sổ chính có thể đang đóng.
    Effect::new(move |_| {
        let Some(r) = app.reminder.get() else { return };
        app.reminder.set(None);
        if untrack(|| hosts(app, s.stage)) {
            let clock = app.now();
            if let Some(bell) = app.peek(|d| (!remind::is_silent(d, &clock, &r)).then(|| d.prefs().bell)) {
                sound::bell(bell);
            }
        }
    });
    // Lời nhắc của thẻ đã kéo đi mà xong rồi, trả lời ở đâu cũng vậy, thì quên chỗ đó, để phần nền không giữ mãi một cửa
    // sổ ở màn hình kia.
    if s.stage.get_untracked().primary {
        Effect::new(move |_| {
            let Some((id, at, _)) = app.local.with(|l| l.card_at.clone()) else { return };
            if !app.due.with(|l| l.iter().any(|r| r.id == id && r.at == at)) {
                app.set_local(|l| l.card_at = None);
            }
        });
    }
    let showing = Memo::new(move |_| s.loud.get().or_else(|| s.card.get()).map(|c| (c.id, c.at)));
    // Thẻ nào hiện ra cũng báo, vì bấm phím ` là phần nền trả phím ngay, thẻ kế tiếp phải xin lại. Lần đầu cũng báo, vì
    // trang có thể vừa được nạp lại khi phần nền còn giữ phím cho thẻ cũ.
    Effect::new(move |_| {
        let on = showing.with(Option::is_some);
        spawn_local(async move {
            let _ = api::card(on).await;
        });
    });
    // Zét đang bật thì nhún lên mỗi khi có thẻ mới, và nhún thêm một cái khi đã trả lời xong.
    Effect::new(move |was: Option<bool>| {
        let on = showing.with(Option::is_some);
        if (on || was == Some(true)) && untrack(|| s.has_zet()) {
            s.leap();
        }
        on
    });
}
