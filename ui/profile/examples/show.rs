//! Trang trưng bày của màn Profile: `bash .tools/show.sh profile`, rồi `node .tools/pw/same.mjs profile FileCard`.
#![recursion_limit = "512"]
use kit::demo::{Props, run_on};
use profile::prelude::*;

#[path = "small/parts.rs"]
mod small;
#[path = "whole/screen.rs"]
mod whole;

fn show(name: &str, p: &Props) -> Option<AnyView> {
    if name == "ProfileScreen" { Some(whole::show(p)) } else { small::show(name, p) }
}

fn main() {
    run_on(demo::stored(demo::profile::records()), show);
}
