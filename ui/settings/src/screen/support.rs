//! Nhóm "Ủng hộ tác giả" cuối trang Chung: link và mã QR của chủ dự án, ai dùng app cũng thấy như nhau. Chỉ có trong code,
//! chưa có trên bản vẽ.
//!
//! Thêm link thì viết vào [`LINKS`]. Thêm mã QR thì để ảnh vào `ui/app/assets/support/` rồi viết vào [`CODES`]. README cũng
//! có phần này, sửa thì sửa cả hai.

use super::panels::PanelBox;
use super::ui::Ui;
use crate::prelude::*;
use blitz_core::lang::english;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;

/// Tên hiện trên dòng, và địa chỉ đầy đủ `https://…`.
static LINKS: &[(&str, &str)] =
    &[("GitHub Sponsors", "https://github.com/sponsors/RealDangTan"), ("Buy Me a Coffee", "https://buymeacoffee.com/ledangtan53")];

struct Code {
    bank: &'static str,
    /// Đang mở app trên điện thoại thì không tự quét màn hình của mình được, nên phải có số để chép.
    account: &'static str,
    /// Tên file ảnh trong `ui/app/assets/support/`. Phải là PNG, có sẵn lề trắng quanh mã: ảnh này cũng là ảnh người dùng tải về.
    file: &'static str,
}

/// Mã VietQR, chưa điền sẵn số tiền. Chỉ app ngân hàng ở Việt Nam đọc được.
static CODES: &[Code] = &[Code { bank: "Techcombank", account: "8383838354", file: "techcombank.png" }];

impl Ui {
    pub fn support_lines(self) -> Vec<Line> {
        let hello = Line::new(t!("Thích BlitzBlitz thì mời mình ly cà phê nhé"), Vec::<Ctl>::new());
        let show = move |_: ev::MouseEvent| self.st.panel.set(Some(Panel::Support));
        let bank = Line::new(t!("Chuyển khoản ở Việt Nam"), [Ctl::button(t!("Xem mã"), "soft", "hand-heart", show)])
            .note(t!("Chỉ dùng được với app ngân hàng ở Việt Nam. Ở nước ngoài thì dùng cách khác trong mục này nhé"));
        let mut out = vec![hello.note(t!("App miễn phí. Không ủng hộ thì bạn vẫn dùng đủ mọi thứ"))];
        out.extend(LINKS.iter().map(|&(name, url)| {
            let open = move |_: ev::MouseEvent| self.open_page(url);
            Line::new(name, [Ctl::button(t!("Mở trang"), "soft", "heart", open)]).note(url.trim_start_matches("https://"))
        }));
        // Cách nào hợp với người đang đọc thì đứng trước. Dùng tiếng Anh vẫn có thể là người ở Việt Nam, nên không giấu đi.
        out.insert(if english() { out.len() } else { 1 }, bank);
        out
    }

    /// Lưu ảnh mã QR. Điện thoại thì vào thư viện ảnh, để app ngân hàng chọn được. PC thì vào thư mục Tải về.
    fn save_code(self, bank: &'static str, file: &'static str) {
        spawn_local(async move {
            let name = format!("BlitzBlitz {bank}.png");
            let said = match image(file).await {
                Some(image) if bridge::is_android() => match api::picture_save(&image, &name).await {
                    Ok(()) => t!("Đã lưu {name} vào thư viện ảnh", name),
                    Err(e) => e.0,
                },
                Some(image) if to_downloads(&name, &image) => t!("Đang lưu {name} vào thư mục Tải về", name),
                _ => t!("Chưa tải được ảnh. Bạn thử lại nhé").to_owned(),
            };
            self.app.say(said);
        });
    }
}

async fn image(file: &str) -> Option<web_sys::Blob> {
    let reply: web_sys::Response = JsFuture::from(window().fetch_with_str(&format!("support/{file}"))).await.ok()?.dyn_into().ok()?;
    if !reply.ok() {
        return None;
    }
    JsFuture::from(reply.blob().ok()?).await.ok()?.dyn_into().ok()
}

/// Bảng các mã QR. Nền trắng ở cả bản tối, vì nhiều app chỉ quét được mã đậm trên nền trắng.
#[component]
pub fn SupportPanel(u: Ui) -> impl IntoView {
    let close = On::from(move |_| u.st.panel.set(None));
    let code = move |&Code { bank, account, file }: &Code| {
        let copy = move |_: ev::MouseEvent| u.copy(account, t!("Đã chép số tài khoản"), t!("Chưa chép được, bạn gõ tay nhé"));
        let save = move |_: ev::MouseEvent| u.save_code(bank, file);
        view! {
            <figure style="margin: 0; display: flex; flex-direction: column; align-items: center; gap: 8px">
                <img src=format!("support/{file}") alt=t!("Mã QR để ủng hộ qua {bank}", bank) draggable="false" style="display: block; box-sizing: border-box; width: 260px; max-width: 100%; height: auto; padding: 12px; background: #ffffff; border: 2px solid var(--line-2); border-bottom-width: 5px; border-radius: 18px" />
                <figcaption style="font: 800 16px/1.4 Nunito, sans-serif; text-align: center">
                    {bank}
                    <div style="font-size: 20px; user-select: text; -webkit-user-select: text">{account}</div>
                </figcaption>
                <div style="display: flex; flex-wrap: wrap; justify-content: center; gap: 8px">
                    <Button label=t!("Tải ảnh QR") kind="soft" icon="download" on_press=save />
                    <Button label=t!("Chép số tài khoản") kind="soft" icon="copy" on_press=copy />
                </div>
            </figure>
        }
    };
    let how = if u.touch {
        t!("Chỉ dùng được với app ngân hàng ở Việt Nam. Tải ảnh QR về, rồi chọn ảnh đó ở phần quét mã của app ngân hàng.")
    } else {
        t!("Chỉ dùng được với app ngân hàng ở Việt Nam. Quét mã bằng điện thoại, hoặc tải ảnh QR về.")
    };
    view! {
        <PanelBox u=u panel=Panel::Support>
            <p style="margin: 0 0 14px; font: 700 15px/1.5 Nunito, sans-serif; color: var(--ink-2); text-align: center; text-wrap: pretty">{how}</p>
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
