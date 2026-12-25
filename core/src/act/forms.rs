//! Đổi dáng của một Task, và đưa ghi chú kiểu cũ thành Task.

use super::*;
use crate::ledger::Stored;
use serde_json::Value;

impl Run<'_> {
    pub(super) fn set_form(&mut self, id: &str, form: Form) -> Result<(), Refused> {
        let t = self.task(id)?;
        // Sub-task của ghi chú vẫn tick được, nên Sub-task luôn là việc.
        if t.form == form || t.is_sub() {
            return Ok(());
        }
        if t.done_at.is_some() {
            self.undone(id)?;
        }
        let t = self.task(id)?;
        let count = match form {
            Form::Count => t.count.or_else(|| Some(Count::on(t.plan.map_or(self.today(), |p| p.start)))),
            _ => t.count,
        };
        // Giờ nhắc của đếm ngày mà đứng một mình, không có ngày, thì với một việc không có nghĩa gì.
        let (time, until) = if t.form == Form::Count && t.plan.is_none() { (None, None) } else { (t.time, t.until) };
        self.touch(Task { form, count, time, until, status: Status::Open, ..t });
        Ok(())
    }

    pub(super) fn set_count(&mut self, id: &str, count: Count) -> Result<(), Refused> {
        let t = self.task(id)?;
        if t.is_sub() {
            return Ok(());
        }
        // Đổi ngày hay đổi lời nhắc thì lần Dời trước đó không còn nghĩa.
        let snoozed = t.snoozed.filter(|_| t.count.as_ref().is_some_and(|old| (old.day, old.ahead) == (count.day, count.ahead)));
        self.touch(Task { count: Some(count), snoozed, ..t });
        self.set_form(id, Form::Count)
    }

    /// Ghi chú trên bảng từng là một [`Memo`] không có ảnh. Đổi chúng thành Task cùng id, dòng đầu là tên.
    pub(super) fn adopt_memos(&mut self) {
        let old: Vec<Memo> = self.data().memos.values().filter(|m| m.src.is_empty()).cloned().collect();
        for m in old {
            let Draft { title, note, .. } = draft_from_text(&m.text);
            let title = if title.trim().is_empty() { Form::Note.label() } else { title.trim() }.to_owned();
            let task = Task {
                id: m.id.clone(),
                created: m.created,
                title,
                note,
                folder: m.folder,
                section: m.section,
                order: m.order,
                form: Form::Note,
                hue: Some(m.hue),
                ..Task::default()
            };
            // Ghi chú trở lại từ một bản sao lưu cũ, còn Task cùng id thì đã bị gỡ: ghi như một bản ghi mới, vì dấu
            // của lần gỡ đó mới hơn mọi dấu của ghi chú.
            let removed = |s: Stored| s.fields.get("created") == Some(&Value::Null);
            if self.ledger.stored(Kind::Task, &m.id).is_some_and(removed) {
                self.put(task);
            } else {
                let more = self.ledger.derive(self.batch.clone(), task.into(), (Kind::Memo, &m.id), |field| {
                    if matches!(field, "title" | "note") { "text" } else { field }
                });
                self.took(more);
            }
            self.gone(Kind::Memo, m.id);
        }
    }
}
