//! Ghi chú là Task đủ thuộc tính, chỉ không có ô tick. Ở đây là tạo mới và đổi qua lại với việc.
use super::dropped::Drop;
use crate::prelude::*;
use blitz_core::Form;
use blitz_core::list::Group;

impl State {
    /// Thêm một ghi chú rồi mở nó ra để gõ tên. Màu giấy lấy lần lượt, nên vài tờ cạnh nhau không trùng màu.
    pub fn new_note(self, to: Drop) {
        let seat = self.bit_seat(to);
        let count = self.app.peek(|d| d.live_tasks().filter(|t| t.form == Form::Note).count());
        let hue = Some(Hue::PICK[count % Hue::PICK.len()]);
        self.show_all();
        let group = self.group.get_untracked();
        if group == Group::Day || group.only_todo() {
            self.group.set(Group::Section);
        }
        let draft = Draft { title: t!("Ghi chú mới").into(), form: Form::Note, hue, folder: seat.folder, section: seat.section, ..Draft::default() };
        self.add(draft, move |id| {
            self.fresh.set(Some(id.clone()));
            self.show_panel(id);
        });
    }

    /// Đổi việc thành ghi chú, hoặc đổi ghi chú và đếm ngày thành việc. Mọi thứ đã ghi trong đó còn nguyên.
    pub fn turn(self, id: &str, form: Form) {
        if let Some(t) = self.task(id) {
            self.edit_said(id, vec![Edit::Form(form)], turned_text(&t.title, form));
        }
    }
}
