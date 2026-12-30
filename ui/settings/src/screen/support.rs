//! Nhóm "Ủng hộ tác giả" cuối trang Chung: link và mã QR của chủ dự án, ai dùng app cũng thấy như nhau. Chỉ có trong code,
//! chưa có trên bản vẽ.
//!
//! Thêm link thì viết vào [`LINKS`]. Thêm mã QR thì để ảnh vào `ui/app/assets/support/` rồi viết vào [`CODES`]. README cũng
//! có phần này, sửa thì sửa cả hai.

use super::panels::PanelBox;
use super::ui::Ui;
use crate::prelude::*;

/// Tên hiện trên dòng, và địa chỉ đầy đủ `https://…`.
static LINKS: &[(&str, &str)] =
    &[("GitHub Sponsors", "https://github.com/sponsors/RealDangTan"), ("Buy Me a Coffee", "https://buymeacoffee.com/ledangtan53")];

struct Code {
    bank: &'static str,
    /// Đang mở app trên điện thoại thì không tự quét màn hình của mình được, nên phải có số để chép.
    account: &'static str,
    /// Tên file ảnh trong `ui/app/assets/support/`.
    file: &'static str,
}

/// Mã VietQR, chưa điền sẵn số tiền.
static CODES: &[Code] = &[Code { bank: "Techcombank", account: "8383838354", file: "techcombank.svg" }];

impl Ui {
    pub fn support_lines(self) -> Vec<Line> {
        let hello = Line::new(t!("Thích BlitzBlitz thì mời mình ly cà phê nhé"), Vec::<Ctl>::new());
        let show = move |_: ev::MouseEvent| self.st.panel.set(Some(Panel::Support));
        let mut out = vec![
            hello.note(t!("App miễn phí. Không ủng hộ thì bạn vẫn dùng đủ mọi thứ")),
            Line::new(t!("Chuyển khoản ngân hàng"), [Ctl::button(t!("Xem mã"), "soft", "hand-heart", show)])
                .note(t!("Dành cho app ngân hàng ở Việt Nam. Quét mã QR hoặc chép số tài khoản")),
        ];
        out.extend(LINKS.iter().map(|&(name, url)| {
            let open = move |_: ev::MouseEvent| self.open_page(url);
            Line::new(name, [Ctl::button(t!("Mở trang"), "soft", "heart", open)]).note(url.trim_start_matches("https://"))
        }));
        out
    }
}

/// Bảng các mã QR. Nền trắng ở cả bản tối, vì nhiều app chỉ quét được mã đậm trên nền trắng.
#[component]
pub fn SupportPanel(u: Ui) -> impl IntoView {
    let close = On::from(move |_| u.st.panel.set(None));
    let code = move |&Code { bank, account, file }: &Code| {
        let copy = move |_: ev::MouseEvent| u.copy(account, t!("Đã chép số tài khoản"), t!("Chưa chép được, bạn gõ tay nhé"));
        view! {
            <figure style="margin: 0; display: flex; flex-direction: column; align-items: center; gap: 8px">
                <img src=format!("support/{file}") alt=t!("Mã QR để ủng hộ qua {bank}", bank) draggable="false" style="display: block; box-sizing: border-box; width: 260px; max-width: 100%; height: auto; padding: 12px; background: #ffffff; border: 2px solid var(--line-2); border-bottom-width: 5px; border-radius: 18px" />
                <figcaption style="font: 800 16px/1.4 Nunito, sans-serif; text-align: center">
                    {bank}
                    <div style="font-size: 20px; user-select: text; -webkit-user-select: text">{account}</div>
                </figcaption>
                <Button label=t!("Chép số tài khoản") kind="soft" icon="copy" on_press=copy />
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
