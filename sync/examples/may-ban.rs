//! Một máy khác để thử đồng bộ với điện thoại ảo, thay cho PC. `.tools/test-gop/dien-thoai.mjs` ra lệnh qua stdin, mỗi dòng
//! một lệnh: `add<TAB>tên<TAB>năm-tháng-ngày<TAB>phút`, `heard<TAB>tên`, `show<TAB>tên`. Dòng đầu in ra là mã ghép.

#[allow(dead_code)]
#[path = "../tests/common/mod.rs"]
mod common;

use blitz_core::ledger::Write;
use blitz_core::model::{Plan, Task};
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
        let find = |title: &str| me.data().tasks.values().find(|t| t.title == title).cloned();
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
            ["show", title] => println!("{}", serde_json::to_string(&find(title)).unwrap()),
            _ => eprintln!("lệnh lạ: {line}"),
        }
        run.nudge();
    }
    run.stop();
}
