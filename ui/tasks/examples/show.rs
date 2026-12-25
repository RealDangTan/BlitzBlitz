//! Trang trưng bày của màn Tasks: `bash .tools/show.sh tasks`, rồi `node .tools/pw/same.mjs tasks HabitRow Inbox M-Inbox`.
use kit::demo::{Props, run_on};
use tasks::prelude::*;

#[path = "small/parts.rs"]
mod small;
#[path = "whole/screen.rs"]
mod whole;

fn show(name: &str, p: &Props) -> Option<AnyView> {
    if name == "TasksScreen" { Some(whole::show(p)) } else { small::show(name, p) }
}

fn main() {
    run_on(demo::stored(demo::tasks::records()), show);
}
