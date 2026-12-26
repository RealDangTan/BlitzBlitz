//! Linked folder nằm trên PC, nên máy khác không có gì để mở.

use crate::error::{Error, Result};
use std::path::Path;

pub fn open(_: &Path) -> Result<()> {
    Err(Error::PcOnly)
}

pub fn open_web(_: &str) -> Result<()> {
    Err(Error::PcOnly)
}

pub fn reveal(_: &Path) -> Result<()> {
    Err(Error::PcOnly)
}
