//! Vẽ một sơ đồ hay cả một hình lên Board, và viết lại chữ của những món đang có. Cách xếp nằm ở `flow.rs` và `scene.rs`, ở
//! đây chỉ chọn chỗ rồi ghi lại.

use super::*;
use crate::flow::{self, Flow};
use crate::scene::fit;

impl Run<'_> {
    pub(super) fn draw(&mut self, flow: &Flow, board: Option<&str>) -> Result<(), Refused> {
        if flow.is_empty() {
            return Err(Refused::NothingToDraw);
        }
        self.fill(&flow.name, board, |run, board, at, z| flow.items(board, run.now(), at, z, || run.made()))
    }

    pub(super) fn stage(&mut self, scene: &Scene, board: Option<&str>) -> Result<(), Refused> {
        if scene.items.is_empty() {
            return Err(Refused::NothingToDraw);
        }
        self.fill(&scene.name, board, |run, board, at, z| scene.items(board, run.now(), at, z, || run.made()))
    }

    /// Ghi các món mới vào chỗ trống của `board`, hoặc lên một board mới tên là `name`.
    fn fill(&mut self, name: &str, board: Option<&str>, items: impl FnOnce(&mut Self, &str, Spot, f64) -> Vec<BoardItem>) -> Result<(), Refused> {
        let now = self.now();
        let board = match board {
            Some(id) => self.data().boards.get(id).filter(|b| b.trashed.is_none()).cloned().ok_or(Refused::Missing)?,
            None => self.blank_board(name),
        };
        let (at, z) = flow::room(self.data(), &board.id);
        let items = items(self, &board.id, at, z);
        self.reply.drawn.extend(items.first().map(|first| (board.id.clone(), first.id.clone())));
        self.write(items.into_iter().map(Write::put).collect());
        self.put(Board { touched_at: Some(now), ..board });
        Ok(())
    }

    pub(super) fn rewrite(&mut self, board: &str, texts: Vec<(Id, String)>) -> Result<(), Refused> {
        let now = self.now();
        let home = self.data().boards.get(board).filter(|b| b.trashed.is_none()).cloned().ok_or(Refused::Missing)?;
        let new = texts.into_iter().filter_map(|(id, text)| {
            let old = self.data().board_items.get(&id).filter(|i| i.board == board && i.has_words() && i.text != text)?;
            Some(fit(BoardItem { text, ..old.clone() }))
        });
        let new: Vec<BoardItem> = new.collect();
        let Some(first) = new.first() else { return Ok(()) };
        self.reply.drawn.push((home.id.clone(), first.id.clone()));
        self.write(new.into_iter().map(Write::put).collect());
        self.put(Board { touched_at: Some(now), ..home });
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
