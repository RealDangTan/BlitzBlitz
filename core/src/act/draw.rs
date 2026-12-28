//! Vẽ một sơ đồ lên Board, và viết lại chữ của những món đang có. Cách xếp sơ đồ nằm ở `flow.rs`, ở đây chỉ chọn chỗ rồi
//! ghi lại.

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

    pub(super) fn rewrite(&mut self, board: &str, texts: Vec<(Id, String)>) -> Result<(), Refused> {
        let now = self.now();
        let home = self.data().boards.get(board).filter(|b| b.trashed.is_none()).cloned().ok_or(Refused::Missing)?;
        let new = texts.into_iter().filter_map(|(id, text)| {
            let old = self.data().board_items.get(&id).filter(|i| i.board == board && i.has_words() && i.text != text)?;
            Some(retold(old.clone(), text))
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

/// Món mang chữ mới. Ô và chữ rời cao thêm cho vừa chữ; ghi chú thì màn Board tự kéo dài theo chữ. Cỡ ở đây là ước lượng,
/// chạm vào món là màn Board đo lại.
fn retold(i: BoardItem, text: String) -> BoardItem {
    let size = if i.size > 0.0 { i.size } else { 17.0 };
    let letter = size * if i.hand { 0.46 } else { 0.58 };
    let high = |room: f64| text.split('\n').map(|l| (l.chars().count() as f64 * letter / room).ceil().max(1.0)).sum::<f64>() * size * 1.2;
    let (w, h) = match i.kind {
        ItemKind::Shape => {
            // Hình thoi và ô tròn hẹp dần về hai đầu, nên chữ còn ít chỗ hơn.
            let (side, edge) = match i.look.as_str() {
                "diamond" => (100.0, 54.0),
                "oval" => (54.0, 34.0),
                _ => (30.0, 28.0),
            };
            let (w, h) = (if i.w > 0.0 { i.w } else { 150.0 }, if i.h > 0.0 { i.h } else { 64.0 });
            let need = (high((w - side).max(letter)) + edge).ceil();
            if need > h { (w, need) } else { (i.w, i.h) }
        }
        ItemKind::Text => {
            let long = text.lines().map(|l| l.chars().count()).max().unwrap_or(0) as f64 * letter;
            let w = if i.fixed && i.w > 0.0 { i.w } else { long.min(size * 22.0).ceil() + 6.0 };
            (w, high(w.max(letter)).ceil())
        }
        _ => (i.w, i.h),
    };
    BoardItem { w, h, text, ..i }
}
