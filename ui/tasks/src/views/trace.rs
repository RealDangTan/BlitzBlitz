//! Số liệu gọi AI viết thành chữ cho bảng Tracing.
use crate::parts::TraceLine;
use crate::prelude::*;
use blitz_core::Clock;
use blitz_core::fmt::{dollars, stamp};
use blitz_core::wire::{AiKind, Trace};

/// AI đang chọn trong Cài đặt.
pub(super) fn trace_now(s: State) -> String {
    s.app.local.with(|l| match l.ai {
        AiKind::Codex => t!("Đang dùng Codex, gói ChatGPT").into(),
        AiKind::Claude => t!("Đang dùng Claude Code, gói Claude").into(),
        AiKind::Api => t!("Đang dùng API {}, model {}", l.api.name(), l.api.model.id),
    })
}

pub(super) fn trace_spent(s: State) -> String {
    let money = s.chat_trace.with(|t| dollars(t.spent.dollars));
    t!("Tiền API tháng này: {money}", money)
}

/// Lần mới nhất đứng trước, đúng thứ tự phần nền gửi.
pub(super) fn trace_lines(s: State) -> Vec<TraceLine> {
    let clock = s.app.clock.get();
    s.chat_trace.with(|t| t.calls.iter().map(|c| line(&clock, c)).collect())
}

fn line(clock: &Clock, c: &Trace) -> TraceLine {
    let job = match c.job.as_str() {
        "draft" => t!("Tách việc"),
        "hear" => t!("Nghe giọng nói"),
        "myself" => t!("Xếp MYSELF.md"),
        _ => t!("Trò chuyện"),
    };
    let model = if c.model.is_empty() { t!("model mặc định") } else { c.model.as_str() };
    let mut numbers = vec![t!("mất {} giây", format!("{:.1}", c.ms as f64 / 1000.0))];
    if let Some(n) = c.tokens_in {
        numbers.push(t!("vào {n} token", n));
    }
    if let Some(n) = c.cached.filter(|n| *n > 0) {
        numbers.push(t!("{n} token vào lấy từ đệm", n));
    }
    if let Some(n) = c.tokens_out {
        numbers.push(t!("ra {n} token", n));
    }
    if let Some(n) = c.seconds {
        numbers.push(t!("{} giây tiếng", format!("{n:.0}")));
    }
    if let Some(paid) = c.dollars {
        let money = dollars(paid);
        numbers.push(if c.estimate { t!("giá quy đổi {money}, gói tháng không bị trừ", money) } else { money });
    }
    TraceLine {
        head: format!("{job} · {} · {model}", c.tool),
        when: stamp(clock, c.at),
        numbers: numbers.join(" · "),
        error: c.error.clone(),
        prompt: c.prompt.clone(),
        reply: c.reply.clone(),
    }
}
