//! Tên, Avatar và Sở thích trên Main.
use super::menus::Anchor;
use crate::prelude::*;
use blitz_core::Me;
use blitz_core::act::MainEdit;
use blitz_core::wire::{Go, Oops};
use web_sys::{Blob, BlobPropertyBag};

impl State {
    pub fn my_name(self) -> String {
        let name = self.app.with(|d| d.me().name);
        if name.trim().is_empty() { t!("Tên của bạn").into() } else { name }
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

    /// Sở thích đã nối thì mở Habit của nó. Chưa nối thì hỏi nên nối với cái nào.
    pub(super) fn press_hobby(self, h: HobbyLook, e: &ev::MouseEvent) {
        if let Some((habit, ..)) = h.habit {
            self.app.go.set(Some(Go::Habit(habit)));
            return self.to_tab.call("habit");
        }
        let from = Anchor::button(e);
        let habits = self.app.peek(|d| d.live_habits().into_iter().map(|h| (h.id.clone(), h.name.clone())).collect::<Vec<_>>());
        let (new, name) = (h.clone(), h.name.clone());
        let mut items = vec![MenuItem::new(t!("Tạo habit {name}", name), "plus", move |_| self.tie_hobby(&new, None))];
        if !habits.is_empty() {
            let from = from.clone();
            items.push(MenuItem::new(t!("Nối với habit có sẵn"), "link", move |_| {
                let pick = |habit: &(Id, String)| {
                    let (h, habit) = (h.clone(), habit.clone());
                    MenuItem::new(habit.1.clone(), "flame", move |_| self.tie_hobby(&h, Some(habit.clone())))
                };
                self.menu_at(from.clone(), t!("Chọn habit"), habits.iter().map(pick).collect());
            }));
        }
        self.menu_at(from, name, items);
    }

    fn tie_hobby(self, h: &HobbyLook, habit: Option<(Id, String)>) {
        let name = h.name.clone();
        let text = match &habit {
            Some((_, habit)) => t!("Đã nối {name} với habit {habit}", name, habit),
            None => t!("Đã tạo habit {name}", name),
        };
        let tie = MainEdit::Tie { hobby: h.id.clone(), habit: habit.map(|h| h.0) };
        self.app.send_undoable(Action::Main(tie), move |_| text);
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
