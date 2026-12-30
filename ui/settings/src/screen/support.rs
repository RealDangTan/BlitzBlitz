//! Nhóm "Ủng hộ tác giả" cuối trang Chung: link và mã QR của chủ dự án, ai dùng app cũng thấy như nhau. Chỉ có trong code,
//! chưa có trên bản vẽ.
//!
//! Thêm link thì viết vào [`LINKS`]. Thêm mã QR thì để ảnh vào `ui/app/assets/support/` rồi viết vào [`CODES`]. Cả hai còn
//! trống thì nhóm này không hiện ra.

use super::panels::PanelBox;
use super::ui::Ui;
use crate::prelude::*;

/// Tên hiện trên dòng, và địa chỉ đầy đủ `https://…`.
static LINKS: &[(&str, &str)] = &[];
/// Tên hiện dưới mã, và tên file ảnh trong `ui/app/assets/support/`.
static CODES: &[(&str, &str)] = &[];

impl Ui {
    /// Các dòng của nhóm. Trống khi chưa có link hay mã nào.
    pub fn support_lines(self) -> Vec<Line> {
        let mut out = vec![];
        if CODES.iter().next().is_some() {
            let show = move |_: ev::MouseEvent| self.st.panel.set(Some(Panel::Support));
            out.push(Line::new(t!("Quét mã QR"), [Ctl::button(t!("Xem mã"), "soft", "hand-heart", show)]).note(t!("Mở app ngân hàng hay ví điện tử rồi quét")));
        }
        out.extend(LINKS.iter().map(|&(name, url)| {
            let open = move |_: ev::MouseEvent| self.open_page(url);
            Line::new(name, [Ctl::button(t!("Mở trang"), "soft", "heart", open)]).note(url.trim_start_matches("https://"))
        }));
        if !out.is_empty() {
            let hello = Line::new(t!("Thích BlitzBlitz thì mời mình ly cà phê nhé"), Vec::<Ctl>::new());
            out.insert(0, hello.note(t!("App miễn phí. Không ủng hộ thì bạn vẫn dùng đủ mọi thứ")));
        }
        out
    }
}

/// Bảng các mã QR. Nền trắng ở cả bản tối, vì nhiều app chỉ quét được mã đậm trên nền trắng.
#[component]
pub fn SupportPanel(u: Ui) -> impl IntoView {
    let close = On::from(move |_| u.st.panel.set(None));
    let code = |&(name, file): &(&'static str, &'static str)| {
        view! {
            <figure style="margin: 0; display: flex; flex-direction: column; align-items: center; gap: 8px">
                <img src=format!("support/{file}") alt=t!("Mã QR để ủng hộ qua {name}", name) draggable="false" style="display: block; box-sizing: border-box; width: 260px; max-width: 100%; height: auto; padding: 12px; background: #ffffff; border: 2px solid var(--line-2); border-bottom-width: 5px; border-radius: 18px" />
                <figcaption style="font: 800 16px/1.3 Nunito, sans-serif; text-align: center">
                    {name}
                </figcaption>
            </figure>
        }
    };
    view! {
        <PanelBox u=u panel=Panel::Support>
            <div style="display: flex; flex-wrap: wrap; justify-content: center; gap: 18px">
                {CODES.iter().map(code).collect_view()}
            </div>
            {(!u.phone).then(|| view! {
                <div style="margin-top: 14px">
                    <Button label=t!("Đóng") kind="soft" on_press=close />
                </div>
            })}
        </PanelBox>
    }
}
