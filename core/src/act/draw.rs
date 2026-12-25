//! Vẽ một sơ đồ lên Board. Cách xếp nằm ở `flow.rs`, ở đây chỉ chọn chỗ rồi ghi lại.

use super::*;
use crate::flow::{self, Flow};

impl Run<'_> {
    pub(super) fn draw(&mut self, flow: &Flow, board: Option<&str>) -> Result<(), Refused> {
        if flow.is_empty() {
            return Err(Refused::NothingToDraw);
        }
        let now = self.now();
        let board = match board {
            Some(id) => self.data().boards.get(id).filter(|b| b.trashed.is_none()).cloned().ok_or(Refused::Missing)?,
            None => self.blank_board(&flow.name),
        };
        let (at, z) = flow::room(self.data(), &board.id);
        let items = flow.items(&board.id, now, at, z, || self.made());
        self.reply.drawn.extend(items.first().map(|frame| (board.id.clone(), frame.id.clone())));
        self.write(items.into_iter().map(Write::put).collect());
        self.put(Board { touched_at: Some(now), ..board });
        Ok(())
    }

    /// Board mới ở cuối thư mục board đầu tiên. Chưa có thư mục nào thì tạo luôn.
    fn blank_board(&mut self, name: &str) -> Board {
        let created = Some(self.now());
        let first = self.data().live_board_folders().first().copied().cloned();
        let folder = match first {
            Some(f) => f,
            None => {
                let new = BoardFolder { id: self.made(), created, name: t!("Board của tôi").into(), order: 1.0, ..BoardFolder::default() };
                self.put(new.clone());
                new
            }
        };
        let order = self.data().boards_in(&folder.id).last().map_or(1.0, |b| b.order + 1.0);
        let name = name.trim().chars().take(80).collect();
        Board { id: self.made(), created, name, folder: folder.id, order, cloud: folder.cloud, ..Board::default() }
    }
}
