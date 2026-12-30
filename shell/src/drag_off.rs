//! Kéo file từ app ra ngoài mới có trên Windows.

use blitz_core::t;
use std::path::Path;

pub fn out(_: &Path) -> Result<(), String> {
    Err(t!("Kéo file ra ngoài mới có trên Windows").into())
}
