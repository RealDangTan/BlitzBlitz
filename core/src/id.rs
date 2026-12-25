//! Id của bản ghi. `core` không tự lấy số ngẫu nhiên: bên gọi đưa vào một hạt giống cho mỗi thao tác.

use crate::model::Id;
use crate::time::{Clock, Day};

/// Thời điểm và nguồn id của một thao tác.
#[derive(Clone, Copy, Debug)]
pub struct Ctx {
    pub clock: Clock,
    seed: u64,
}

impl Ctx {
    /// `seed` phải là số ngẫu nhiên mới cho mỗi thao tác, nếu không hai máy có thể sinh trùng id.
    pub fn new(clock: Clock, seed: u64) -> Self {
        Self { clock, seed }
    }

    pub fn id(&mut self) -> Id {
        self.seed = self.seed.wrapping_add(0x9e37_79b9_7f4a_7c15);
        short(mix(self.seed))
    }
}

/// Id tính ra từ những thứ đã biết, để hai máy cùng tạo một thứ thì ra cùng một bản ghi.
pub fn derived(parts: &[&str]) -> Id {
    short(hash(parts))
}

/// Một lần bốc thăm từ 0 tới `sides - 1`. Tính ra từ những thứ đã biết, nên máy nào bốc cũng ra như nhau.
pub(crate) fn roll(parts: &[&str], sides: usize) -> usize {
    (hash(parts) % sides as u64) as usize
}

fn hash(parts: &[&str]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for p in parts {
        for b in p.bytes().chain([0]) {
            h = (h ^ b as u64).wrapping_mul(0x0000_0100_0000_01b3);
        }
    }
    mix(h)
}

/// Lượt kế tiếp của một Repeating task.
pub fn turn(task: &str, day: Day) -> Id {
    derived(&["turn", task, &day.to_string()])
}

fn mix(mut z: u64) -> u64 {
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

/// Mười hai chữ, chừng 60 bit.
fn short(mut n: u64) -> Id {
    const LETTERS: &[u8; 32] = b"abcdefghijkmnpqrstuvwxyz23456789";
    (0..12)
        .map(|_| {
            let c = LETTERS[(n & 31) as usize] as char;
            n >>= 5;
            c
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn ids_do_not_repeat() {
        let clock = Clock::new(0, 420);
        let mut seen = HashSet::new();
        for seed in 0..500 {
            let mut ctx = Ctx::new(clock, mix(seed));
            for _ in 0..20 {
                assert!(seen.insert(ctx.id()));
            }
        }
    }

    #[test]
    fn derived_ids_are_the_same_everywhere() {
        assert_eq!(derived(&["a", "bc"]), derived(&["a", "bc"]));
        assert_ne!(derived(&["a", "bc"]), derived(&["ab", "c"]));
    }
}
