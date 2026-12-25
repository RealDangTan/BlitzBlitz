//! Khoảng chờ giữa hai lần nối lại.

use std::time::Duration;

/// Chờ gấp đôi sau mỗi lần hỏng. Phần ngẫu nhiên để các máy cùng rớt mạng không cùng dồn vào một lúc.
#[derive(Debug)]
pub struct Backoff {
    first: Duration,
    longest: Duration,
    tries: u32,
}

impl Backoff {
    pub fn new(first: Duration, longest: Duration) -> Self {
        Self { first, longest, tries: 0 }
    }

    /// `chance` là số ngẫu nhiên trải đều trên cả khoảng của `u32`.
    pub fn next(&mut self, chance: u32) -> Duration {
        let full = self.first.saturating_mul(2u32.saturating_pow(self.tries)).min(self.longest);
        self.tries = self.tries.saturating_add(1);
        full / 2 + (full / 2).mul_f64(f64::from(chance) / f64::from(u32::MAX))
    }

    pub fn reset(&mut self) {
        self.tries = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn waits_double_up_to_a_limit_and_start_small_again_after_a_reset() {
        let mut b = Backoff::new(Duration::from_secs(1), Duration::from_secs(300));
        let waits: Vec<_> = (0..12).map(|_| b.next(u32::MAX).as_secs_f64().round()).collect();
        assert_eq!(waits, [1., 2., 4., 8., 16., 32., 64., 128., 256., 300., 300., 300.]);
        for _ in 0..100 {
            assert!(b.next(0) == Duration::from_secs(150));
        }
        b.reset();
        assert_eq!(b.next(0), Duration::from_millis(500));
    }
}
