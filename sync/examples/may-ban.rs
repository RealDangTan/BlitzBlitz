//! Một máy khác để thử đồng bộ với điện thoại ảo, thay cho PC. `.tools/test-gop/dien-thoai.mjs` ra lệnh qua stdin, mỗi dòng
//! một lệnh: `add<TAB>tên<TAB>năm-tháng-ngày<TAB>phút`, `heard<TAB>tên` (Đóng), `done<TAB>tên`,
//! `later<TAB>tên` (báo lại sau 30 phút), `show<TAB>tên`, `habit<TAB>tên<TAB>phút`, `nudge<TAB>tên<TAB>lúc` (đã hiện thẻ habit),
//! `hheard<TAB>tên` (đóng thẻ habit). Dòng đầu in ra là mã ghép.

#[allow(dead_code)]
#[path = "../tests/common/mod.rs"]
mod common;

use blitz_core::ledger::Write;
use blitz_core::model::{Cue, Habit, Nudge, Plan, Task};
use blitz_sync::{Client, Config};
use common::{Machine, now};
use std::io::BufRead;

fn main() {
    let server = std::env::args().nth(1).expect("may-ban <địa chỉ server>");
    let config = Config::first(&server, "PC giả", "monitor").unwrap();
    let me = Machine::new("pc-gia");
    let run = Client::start(config.clone(), me.clone());
    println!("{}", config.pair_text());
    for line in std::io::stdin().lock().lines() {
        let line = line.unwrap();
        let words: Vec<&str> = line.split('\t').collect();
        // Phần chạy lại có việc cũ trùng tên, điện thoại mang sang: lấy việc mới nhất.
        let find = |title: &str| me.data().tasks.values().filter(|t| t.title == title).max_by_key(|t| t.created).cloned();
        match words[..] {
            ["add", title, day, minute] => me.write(vec![Write::put(Task {
                id: format!("pc-{}", now()),
                created: Some(now()),
                title: title.into(),
                plan: Some(Plan::on(day.parse().unwrap())),
                time: Some(minute.parse().unwrap()),
                ..Task::default()
            })]),
            ["heard", title] => {
                if let Some(t) = find(title) {
                    me.edit(&t.id, |t| t.heard = Some(now()));
                }
            }
            ["done", title] => {
                if let Some(t) = find(title) {
                    me.edit(&t.id, |t| t.done_at = Some(now()));
                }
            }
            ["later", title] => {
                if let Some(t) = find(title) {
                    me.edit(&t.id, |t| t.snoozed = Some(now() + 30 * 60_000));
                }
            }
            ["habit", name, minute] => me.write(vec![Write::put(Habit {
                id: format!("pc-habit-{}", now()),
                created: Some(now()),
                name: name.into(),
                cue: Cue::times([minute.parse().unwrap()]),
                ..Habit::default()
            })]),
            ["hheard", name] => {
                let habit = me.data().habits.values().filter(|h| h.name == name).max_by_key(|h| h.created).cloned();
                if let Some(h) = habit {
                    me.write(vec![Write::put(Habit { heard: Some(now()), ..h })]);
                }
            }
            ["nudge", name, at] => {
                let at = at.parse().unwrap();
                let data = me.data();
                if let Some(h) = data.habits.values().filter(|h| h.name == name).max_by_key(|h| h.created) {
                    // Giờ của máy chạy thử là giờ Việt Nam, ngày mới bắt đầu lúc 4 giờ.
                    let day = blitz_core::Clock { now: at, ..blitz_core::Clock::new(at, 420) }.today();
                    me.write(vec![Write::put(Nudge { id: blitz_core::nudge::id(&h.id, day), created: Some(at), habit: h.id.clone(), day, at })]);
                }
            }
            ["show", title] => println!("{}", serde_json::to_string(&find(title)).unwrap()),
            _ => eprintln!("lệnh lạ: {line}"),
        }
        run.nudge();
    }
    run.stop();
}
