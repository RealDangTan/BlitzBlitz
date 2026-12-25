//! Dữ liệu của từng dòng trong cột, danh sách và Archive. Chỉ có thứ để vẽ, không có hàm, nên `Memo` so được và
//! dòng nào không đổi thì không vẽ lại. Bấm hay kéo thì component báo ra kèm id của dòng.
use crate::prelude::*;
use blitz_core::note::Peek;

/// Một việc, một ảnh hay file, hoặc chỗ hở nơi món đang kéo sẽ rơi vào (`slot`).
#[derive(Clone, Debug, Default, PartialEq, serde::Deserialize)]
#[serde(default)]
pub struct TaskLine {
    pub id: Id,
    pub slot: bool,
    pub title: String,
    #[serde(deserialize_with = "kit::view::word")]
    pub pr: Word,
    pub date: String,
    #[serde(deserialize_with = "kit::view::word")]
    pub effort: Word,
    /// Nơi để, chỉ hiện khi danh sách gồm nhiều thư mục.
    #[serde(rename = "where")]
    pub where_: String,
    pub art: String,
    pub note: bool,
    pub done: bool,
    pub selected: bool,
    pub lifted: bool,
    #[serde(skip)]
    pub tags: Vec<Tag>,
    /// Dáng của dòng: "todo", "note", "count", hoặc "media" là ảnh hay file. Trống cũng là việc thường.
    #[serde(deserialize_with = "kit::view::word")]
    pub form: Word,
    /// Màu của giấy ghi chú hoặc của đếm ngày.
    #[serde(deserialize_with = "kit::view::word")]
    pub hue: Word,
    /// Chính việc này có đặt giờ nhắc.
    pub alarm: bool,
    /// Số Sub-task có đặt giờ nhắc.
    pub alarms: usize,
    /// Vài dòng đầu của mô tả, chỉ ghi chú cần.
    pub body: Vec<Peek>,
    /// Con số, chỉ đếm ngày có.
    pub count: Option<CountFace>,
    /// Loại file, như "JPG". Chỉ ảnh và file có; tên của nó nằm ở `title`, hình ở `art`.
    pub kind: String,
}

impl TaskLine {
    /// Là ghi chú hoặc đếm ngày, nên không có ô tick.
    pub fn paper(&self) -> bool {
        matches!(self.form, "note" | "count")
    }

    /// Là ảnh hoặc file, không phải Task.
    pub fn media(&self) -> bool {
        self.form == "media"
    }

    pub fn icon(&self) -> &str {
        self.count.as_ref().map_or("sticky-note", |c| count_icon(&c.icon))
    }
}

#[derive(Clone, Debug, Default, PartialEq, serde::Deserialize)]
#[serde(default)]
pub struct HabitLine {
    pub id: Id,
    pub title: String,
    pub icon: String,
    #[serde(deserialize_with = "kit::view::word")]
    pub hue: Word,
    pub done: bool,
    /// "2/5" khi habit cần làm nhiều lần một ngày.
    pub count: String,
}

/// Báo ra ngoài kèm id của dòng. Nơi dùng không nghe thì dòng cũng không nghe, nên nút của nó có thể tự ẩn.
pub fn row_on<T: Send + Sync + 'static, E: 'static>(on: On<Id>, row: Signal<T>, id: fn(&T) -> &Id) -> On<E> {
    if on.is_set() { On::from(move |_| on.call(row.with_untracked(|r| id(r).clone()))) } else { On::default() }
}

/// Như [`row_on`], gửi kèm cả điều vừa xảy ra: con trỏ đang cầm, chữ vừa gõ.
pub fn row_with<T: Send + Sync + 'static, E: 'static>(on: On<(Id, E)>, row: Signal<T>, id: fn(&T) -> &Id) -> On<E> {
    if on.is_set() { On::from(move |e| on.call((row.with_untracked(|r| id(r).clone()), e))) } else { On::default() }
}

/// Chữ cho `data-task`: chỉ Task mới có, vì menu chuột phải và phím tắt dựa vào nó.
pub fn task_id(t: Signal<TaskLine>) -> Option<Id> {
    t.with(|t| (!t.media()).then(|| t.id.clone()))
}

/// Chữ cho `data-note`: ảnh hoặc file.
pub fn media_id(t: Signal<TaskLine>) -> Option<Id> {
    t.with(|t| t.media().then(|| t.id.clone()))
}
