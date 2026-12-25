//! Tên, lời giới thiệu, Avatar, Result và Sở thích: những thứ sửa ngay trên Main.
use super::menus::Anchor;
use crate::prelude::*;
use blitz_core::wire::Oops;
use blitz_core::{Hobby, Me, Outcome};
use web_sys::{Blob, BlobPropertyBag};

impl State {
    /// Tên đang gõ dở cũng hiện ngay ở dock.
    pub fn my_name(self) -> String {
        let name = self.me.with(|m| m.as_ref().map(|m| m.0.clone())).unwrap_or_else(|| self.app.with(|d| d.me().name));
        if name.trim().is_empty() && self.me.with(Option::is_none) { t!("Tên của bạn").into() } else { name }
    }

    pub fn edit_me(self) {
        let me = self.app.peek(|d| d.me());
        self.me.set(Some((me.name, me.intro)));
    }

    /// Bỏ trống tên thì giữ tên cũ.
    pub fn save_me(self) {
        let Some(Some((name, intro))) = self.me.try_update(Option::take) else { return };
        let me = self.app.peek(|d| d.me());
        let (name, intro) = (name.trim().to_owned(), intro.trim().to_owned());
        let name = if name.is_empty() { me.name.clone() } else { name };
        if (&name, &intro) != (&me.name, &me.intro) {
            self.app.send(Action::Save(vec![Me { name, intro, ..me }.into()]));
        }
    }

    pub fn pick_face(self, face: Face) {
        spawn_local(async move {
            let saved = async {
                let photo = if face.photo.is_empty() { None } else { Some(keep_photo(self, &face.photo).await?) };
                let me = self.app.peek(|d| d.me());
                let me = Me { face: face.who, hue: Hue::parse(face.hue).unwrap_or(me.hue), photo, ..me };
                self.app.act(Action::Save(vec![me.into()])).await
            };
            if let Err(e) = saved.await {
                self.app.say(e.0);
            }
        });
    }

    pub fn edit_result(self, o: &Outcome) {
        self.save_result();
        self.result.set(Some((o.id.clone(), o.text.clone())));
    }

    /// Xóa hết chữ thì giữ câu cũ; muốn bỏ hẳn thì có nút riêng.
    pub fn save_result(self) {
        let Some(Some((id, text))) = self.result.try_update(Option::take) else { return };
        let Some(old) = self.app.peek(|d| d.outcomes.get(&id).cloned()) else { return };
        let text = text.trim().to_owned();
        if !text.is_empty() && text != old.text {
            self.app.send(Action::Save(vec![Outcome { text, ..old }.into()]));
        }
    }

    /// "Đưa vào CV", bấm lần nữa thì bỏ ra.
    pub fn toggle_cv(self, id: &str) {
        let Some(o) = self.app.peek(|d| d.outcomes.get(id).cloned()) else { return };
        if !o.cv {
            self.react("jump");
        }
        self.app.send(Action::Save(vec![Outcome { cv: !o.cv, ..o }.into()]));
    }

    pub fn add_hobby(self) {
        let Some(name) = self.hobby.get_untracked().map(|t| t.trim().to_owned()) else { return };
        self.hobby.set(None);
        if name.is_empty() {
            return;
        }
        let (count, last) = self.app.peek(|d| (d.hobbies.len(), d.hobbies.values().map(|h| h.order).fold(0.0, f64::max)));
        let hue = [Hue::Yellow, Hue::Mint, Hue::Coral][count % 3];
        self.app.send(Action::Save(vec![Hobby { name, icon: "star".into(), hue, order: last + 1.0, ..Hobby::default() }.into()]));
    }

    pub fn hobby_menu(self, id: Id, name: String, from: Anchor) {
        let text = t!("Đã bỏ {name}", name);
        let drop = MenuItem::new(t!("Bỏ sở thích này"), "x", move |_| {
            let text = text.clone();
            self.app.send_undoable(Action::Remove { items: vec![(Kind::Hobby, id.clone())] }, move |_| text);
        });
        self.menu_at(from, name, vec![drop]);
    }
}

/// Cất ảnh người dùng vừa chọn. Ảnh đang ở dạng `data:`, mà chính sách bảo mật của app chặn `fetch` trên loại đó, nên
/// tự giải mã. Không có gì mới thì trả lại ảnh đang dùng.
async fn keep_photo(s: State, url: &str) -> Result<Id, Oops> {
    let broken = || Oops(t!("Không đọc được ảnh này. Bạn chọn ảnh khác nhé.").into());
    let Some(data) = url.strip_prefix("data:") else { return s.app.peek(|d| d.me().photo).ok_or_else(broken) };
    let (head, body) = data.split_once(',').ok_or_else(broken)?;
    let bytes: Vec<u8> = window().atob(body).map_err(|_| broken())?.chars().map(|c| c as u8).collect();
    let how = BlobPropertyBag::new();
    how.set_type(head.split(';').next().unwrap_or_default());
    let parts = js_sys::Array::of1(&js_sys::Uint8Array::from(bytes.as_slice()));
    let photo = Blob::new_with_u8_array_sequence_and_options(&parts, &how).map_err(|_| broken())?;
    api::media_add(&photo, t!("Ảnh đại diện")).await
}

/// Bảng chọn Avatar trên máy tính, mọc ra cạnh ảnh ở dock.
#[component]
pub fn FaceBox() -> impl IntoView {
    let s = State::here();
    let on = calc(move || s.face.get() && !s.phone);
    let me = my_face(s.app);
    let close = move |_: ev::MouseEvent| s.face.set(false);
    view! {
        <Show when=yes!(on)>
            <button type="button" data-cover tabindex="-1" aria-label=t!("Đóng bảng avatar") on:click=close style="position: absolute; inset: 0; z-index: 40; width: 100%; padding: 0; border: 0; background: transparent; cursor: default" />
            <div role="dialog" aria-label=t!("Avatar của bạn") style="position: absolute; left: 92px; top: 86px; z-index: 41; box-sizing: border-box; padding: 14px 18px 18px; background: var(--paper); border: 2px solid var(--line-2); border-bottom-width: 6px; border-radius: 22px; animation: bz-drop .16s ease">
                <div style="margin-bottom: 8px; display: flex; align-items: center; justify-content: space-between">
                    <h2 style="margin: 0; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; font-size: 20px; line-height: 1.15">
                        {t!("Avatar của bạn")}
                    </h2>
                    <IconButton icon="x" label=t!("Đóng") kind="plain" size=36.0 glyph=17.0 w=3.0 on_press=close />
                </div>
                <AvatarPick who=sig!(me.who) hue=sig!(me.hue) photo=sig!(me.photo) tile=84.0 on_pick=move |f| s.pick_face(f) />
            </div>
        </Show>
    }
}

/// Cũng bảng đó, là một tấm trượt lên trên điện thoại.
#[component]
pub fn FaceSheet() -> impl IntoView {
    let s = State::here();
    let on = calc(move || s.face.get() && s.phone);
    let me = my_face(s.app);
    let tile = calc(move || ((s.w.get() - 62.0) / 4.0).floor().min(84.0));
    view! {
        <Show when=yes!(on)>
            <Sheet title=t!("Avatar của bạn") pad="8px 16px 34px" on_close=move |_| s.face.set(false)>
                <div style="display: flex; justify-content: center">
                    <AvatarPick phone=true who=sig!(me.who) hue=sig!(me.hue) photo=sig!(me.photo) tile=tile on_pick=move |f| s.pick_face(f) />
                </div>
            </Sheet>
        </Show>
    }
}
