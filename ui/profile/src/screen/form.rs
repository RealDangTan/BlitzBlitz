//! Ô sửa một khối trên Main và phần đầu trang.
use crate::prelude::*;
use blitz_core::act::{MainEdit, Tile};
use blitz_core::{Block, BlockKind, Front, Me, Pair, blocks};

impl State {
    fn open_form(self, d: BlockDraft) {
        self.cover_open.set(false);
        self.draft_was.set_value(Some(d.clone()));
        self.draft.set(Some(d));
    }

    pub(super) fn add_block(self) {
        self.open_form(BlockDraft { picking: true, ..BlockDraft::default() });
    }

    pub(super) fn start_block(self, title: &str, kind: BlockKind) {
        self.open_form(BlockDraft::new(title, kind));
    }

    pub(super) fn edit_block(self, id: &str) {
        let found = self.app.peek(|d| {
            let block = blocks::find(d, id)?;
            let tiles = blocks::hobbies_in(d, id).into_iter().map(|h| Tile { hobby: Some(h.id.clone()), name: h.name.clone(), habit: h.habit.clone() });
            Some(BlockDraft { tiles: tiles.collect(), block: Block { title: blocks::title(&block), ..block }, ..BlockDraft::default() })
        });
        if let Some(d) = found {
            self.open_form(d);
        }
    }

    pub(super) fn edit_hero(self) {
        let (me, front) = self.app.peek(|d| (d.me(), d.front()));
        let pairs = if front.links.is_empty() { vec![Pair::default()] } else { front.links };
        self.open_form(BlockDraft { block: Block { title: me.name, text: me.intro, pairs, ..Block::default() }, hero: true, ..BlockDraft::default() });
    }

    fn write_form(self, d: BlockDraft) {
        // Vừa chọn kiểu xong thì chưa tính là đã viết gì.
        if self.draft.with_untracked(|old| old.as_ref().is_some_and(|old| old.picking)) {
            self.draft_was.set_value(Some(d.clone()));
        }
        self.draft.set(Some(d));
    }

    /// Lỡ đóng lúc đang viết dở thì vẫn mở lại được.
    pub(super) fn close_form(self) {
        let Some(d) = self.draft.get_untracked() else { return };
        self.draft.set(None);
        if self.draft_was.with_value(|was| was.as_ref() != Some(&d)) {
            self.app.say_button(t!("Chưa lưu những gì vừa viết"), t!("Viết tiếp"), move |()| {
                self.app.said.set(None);
                self.draft.set(Some(d.clone()));
            });
        }
    }

    fn save_form(self) {
        let Some(d) = self.draft.get_untracked() else { return };
        // Bấm Lưu hai lần liền thì vẫn chỉ có một khối.
        if self.saving.get_value() {
            return;
        }
        self.saving.set_value(true);
        let (action, text) = if d.hero {
            (self.hero_action(&d), t!("Đã sửa phần đầu trang").to_owned())
        } else {
            let title = d.block.title.trim();
            let text = if d.block.id.is_empty() { t!("Đã thêm khối {title}", title) } else { t!("Đã lưu {title}", title) };
            (Action::Main(MainEdit::Write { block: d.block.clone(), tiles: d.tiles.clone() }), text)
        };
        spawn_local(async move {
            let done = self.app.act(action).await;
            self.saving.set_value(false);
            match done {
                Ok(r) => {
                    self.draft.set(None);
                    self.app.say_undo(text, r.batch);
                }
                // Còn thiếu gì đó thì ô sửa vẫn mở, chữ vẫn còn.
                Err(e) => self.app.say(e.0),
            }
        });
    }

    /// Bỏ trống tên thì giữ tên cũ.
    fn hero_action(self, d: &BlockDraft) -> Action {
        let (me, front) = self.app.peek(|x| (x.me(), x.front()));
        let name = Some(d.block.title.trim()).filter(|n| !n.is_empty()).unwrap_or(&me.name).to_owned();
        let intro = d.block.text.split_whitespace().collect::<Vec<_>>().join(" ");
        let links = d.block.pairs.iter().map(|p| Pair { name: p.name.trim().into(), text: p.text.trim().into() });
        let links = links.filter(|p| *p != Pair::default()).collect();
        Action::Save(vec![Me { name, intro, ..me }.into(), Front { links, ..front }.into()])
    }

    fn drop_block(self) {
        let Some(d) = self.draft.get_untracked() else { return };
        self.draft.set(None);
        let text = t!("Đã xóa khối {}", d.block.title);
        self.app.send_undoable(Action::Trash { kind: Kind::Block, id: d.block.id }, move |_| text);
    }
}

/// Hộp nổi trên máy tính, trang riêng trên điện thoại.
#[component]
pub(super) fn FormBox() -> impl IntoView {
    let s = State::here();
    let on = Memo::new(move |_| s.draft.with(Option::is_some));
    let draft = calc(move || s.draft.get().unwrap_or_default());
    // Tên khối lúc mới mở, để tiêu đề không chạy theo chữ đang gõ.
    let title = Memo::new(move |_| {
        let (hero, new) = draft.with(|d| (d.hero, d.block.id.is_empty()));
        match on.get().then(|| s.draft_was.get_value()).flatten() {
            _ if hero => t!("Sửa phần đầu trang").to_owned(),
            Some(was) if !new => t!("Sửa {}", was.block.title),
            _ => t!("Thêm khối").to_owned(),
        }
    });
    let habits = s.app.memo(|d, _| d.live_habits().into_iter().map(|h| (h.id.clone(), h.name.clone())).collect::<Vec<_>>());
    let form = move || {
        view! {
            <div style="flex: 1; min-height: 0; display: grid; grid-template: minmax(0, 1fr) / minmax(0, 1fr)">
                <BlockForm phone=s.phone draft=draft habits=habits on_draft=move |d| s.write_form(d) on_save=move |_| s.save_form() on_cancel=move |_| s.close_form() on_drop=move |_| s.drop_block() {..} style="min-height: 0" />
            </div>
        }
    };
    view! {
        <Show when=yes!(on)>
            {if s.phone {
                view! { <Page title=title on_back=move |_| s.close_form()>{form()}</Page> }.into_any()
            } else {
                view! { <Dialog title=title w=680 on_close=move |_| s.close_form()>{form()}</Dialog> }.into_any()
            }}
        </Show>
    }
}
