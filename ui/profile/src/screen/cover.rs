//! Ảnh bìa của Main: chọn mẫu có sẵn, đưa ảnh của mình lên, và kéo để chọn phần muốn thấy.
use crate::prelude::*;
use blitz_core::rewards::Gift;
use blitz_core::shop::{self, Lock};
use blitz_core::wire::Go;
use blitz_core::{Cover, Front};

impl State {
    /// Ảnh bìa đang hiện, tính cả lúc đang kéo dở.
    pub(super) fn cover(self) -> Signal<Cover> {
        let saved = self.app.memo(|d, _| d.front().cover);
        calc(move || {
            let cover = saved.get();
            Cover { y: self.cover_y.get().unwrap_or(cover.y), ..cover }
        })
    }

    fn keep_cover(self, cover: Cover) {
        let front = self.app.peek(|d| d.front());
        if front.cover != cover {
            self.cover_changed();
            self.app.send(Action::Save(vec![Front { cover, ..front }.into()]));
        }
    }

    fn upload_cover(self, file: web_sys::File) {
        spawn_local(async move {
            match api::media_add(&file, &file.name()).await {
                Ok(id) => {
                    let photo = format!("media:{id}");
                    self.cover_new.set(photo.clone());
                    self.keep_cover(Cover { photo, y: 50.0, ..self.app.peek(|d| d.front().cover) });
                }
                Err(e) => self.app.say(e.0),
            }
        });
    }

    /// Kéo ảnh lên xuống trong khung. Thả tay mới ghi lại.
    pub(super) fn slide_cover(self, e: ev::PointerEvent) {
        if e.button() != 0 {
            return;
        }
        let top = e.client_y() as f64;
        let from = self.cover_y.get_untracked().unwrap_or_else(|| self.app.peek(|d| d.front().cover.y));
        let go = move |e: ev::PointerEvent| self.cover_y.set(Some((from - (e.client_y() as f64 - top) * 0.4).clamp(0.0, 100.0)));
        let end = move |e: ev::PointerEvent| {
            let Some(y) = self.cover_y.get_untracked() else { return };
            if e.type_() == "pointercancel" {
                return self.cover_y.set(None);
            }
            let front = self.app.peek(|d| d.front());
            spawn_local(async move {
                let cover = Cover { y, ..front.cover };
                let done = self.app.act(Action::Save(vec![Front { cover, ..front }.into()])).await;
                if self.cover_y.get_untracked() == Some(y) {
                    self.cover_y.set(None);
                }
                if let Err(e) = done {
                    self.app.say(e.0);
                }
            });
        };
        Drag::start(go, end);
    }
}

#[component]
fn Pick() -> impl IntoView {
    let s = State::here();
    let look = s.cover();
    let locks = s.app.memo(|d, _| {
        let lock = shop::locks(d);
        BANNERS.iter().filter_map(|a| Some((a.id, lock(Gift::Cover { code: a.id, name: a.name })?))).collect::<Vec<_>>()
    });
    let shut = move |(name, lock): (&'static str, Lock)| match lock {
        Lock::Shop(good) => s.app.go.set(Some(Go::Shop(good.code.into()))),
        Lock::Level(_) => s.app.say(lock.tell(name)),
    };
    let most = if s.phone { 5 } else { 3 };
    let pics = Memo::new(move |_| {
        let mut all = s.pictures(most);
        // Ảnh vừa đưa lên, và ảnh đang dùng, luôn có mặt để chọn lại được.
        for src in [look.with(|k| k.photo.clone()), s.cover_new.get()] {
            if !src.is_empty() && !all.iter().any(|p| p.src == src) {
                all.insert(0, OwnPic { look: look_at(&src), title: t!("Ảnh của bạn").into(), src });
            }
        }
        all.truncate(most);
        all
    });
    view! {
        <BannerPick look=look pics=pics phone=s.phone locks=locks on_pick=move |k| s.keep_cover(k) on_file=move |f| s.upload_cover(f)
            on_shut=shut />
    }
}

/// Bảng chọn ảnh bìa trên máy tính. Không che trang, vì ảnh bìa phía sau còn phải kéo được.
#[component]
pub(super) fn CoverBox() -> impl IntoView {
    let s = State::here();
    let on = calc(move || s.cover_open.get() && !s.phone);
    view! {
        <Show when=yes!(on)>
            <div role="dialog" aria-label=t!("Ảnh bìa") style="position: absolute; right: 22px; top: 190px; z-index: 5; width: 560px; max-width: calc(100% - 44px); box-sizing: border-box; padding: 12px 20px 14px; background: var(--paper); border: 2px solid var(--line-2); border-bottom-width: 6px; border-radius: 22px; animation: bz-drop .16s ease">
                <div style="margin-bottom: 6px; display: flex; align-items: center; justify-content: space-between">
                    <h2 style="margin: 0; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; font-size: 22px; line-height: 1.2">
                        {t!("Ảnh bìa")}
                    </h2>
                    <IconButton icon="x" label=t!("Đóng") kind="plain" size=44.0 glyph=19.0 w=3.0 on_press=move |_| s.cover_open.set(false) />
                </div>
                <Pick />
            </div>
        </Show>
    }
}

/// Cũng bảng đó trên điện thoại. Tấm trượt che mất ảnh bìa thật, nên có một khung nhỏ để kéo ảnh ngay tại đây.
#[component]
pub(super) fn CoverSheet() -> impl IntoView {
    let s = State::here();
    let on = calc(move || s.cover_open.get() && s.phone && s.view.get() == Area::Main);
    let look = s.cover();
    let own = calc(move || look.with(|k| !k.photo.is_empty()));
    view! {
        <Show when=yes!(on)>
            <Sheet title=t!("Ảnh bìa") pad="2px 16px 26px" on_close=move |_| s.cover_open.set(false)>
                <Show when=yes!(own)>
                    <div on:pointerdown=move |e| s.slide_cover(e) style="height: 120px; margin-bottom: 14px; border-radius: 14px; overflow: hidden; cursor: ns-resize; touch-action: none">
                        <Banner look={look} {..} style="display: block; height: 100%" />
                    </div>
                </Show>
                <Pick />
            </Sheet>
        </Show>
    }
}
