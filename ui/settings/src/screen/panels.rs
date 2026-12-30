//! Các bảng mở ngay trong một nhóm cài đặt. Ở đây có các bảng của trang Máy và sao lưu: nối máy, đổi tên máy, chọn thư
//! mục sao lưu. Bảng của trang AI nằm ở `remote.rs`, `tongues.rs` và `links.rs`, bảng hình nền và bảng icon app ở
//! `looks.rs`, mã QR để ủng hộ ở `support.rs`.

use super::links::LinkPanel;
use super::looks::{IconPanel, WallPanel};
use super::remote::{ApiPanel, ModelPanel};
use super::support::SupportPanel;
use super::tongues::TonguePanel;
use super::ui::Ui;
use crate::join::{Field, JoinForm};
use crate::prelude::*;
use blitz_core::wire::{DirInfo, Root};
use ::parts::FolderPick;

/// Bảng đang mở, cho cả máy tính lẫn tấm trượt của điện thoại.
#[component]
pub fn PanelBody(u: Ui, panel: Panel) -> impl IntoView {
    match panel {
        Panel::Pair => view! { <PairPanel u=u /> }.into_any(),
        Panel::Rename => view! { <RenamePanel u=u /> }.into_any(),
        Panel::Folder => view! { <FolderPanel u=u /> }.into_any(),
        Panel::Api => view! { <ApiPanel u=u /> }.into_any(),
        Panel::Model => view! { <ModelPanel u=u ear=false /> }.into_any(),
        Panel::Ear => view! { <ModelPanel u=u ear=true /> }.into_any(),
        Panel::Tongues => view! { <TonguePanel u=u /> }.into_any(),
        Panel::Link => view! { <LinkPanel u=u /> }.into_any(),
        Panel::Walls => view! { <WallPanel u=u /> }.into_any(),
        Panel::Icons => view! { <IconPanel u=u /> }.into_any(),
        Panel::Support => view! { <SupportPanel u=u /> }.into_any(),
    }
}

/// Khung của một bảng. Tấm trượt của điện thoại đã có tên bảng, nên chỉ máy tính viết tên ở đây.
#[component]
pub fn PanelBox(u: Ui, panel: Panel, children: Children) -> impl IntoView {
    view! {
        <div style=if u.phone { "padding: 6px 0 0" } else { "padding: 18px 0" }>
            {(!u.phone).then(|| view! {
                <h4 style="margin: 0 0 12px; font-size: 19px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.15">
                    {panel.title()}
                </h4>
            })}
            {children()}
        </div>
    }
}

#[component]
fn PairPanel(u: Ui) -> impl IntoView {
    let on = Memo::new(move |_| u.st.pair.with(|p| p.on));
    let close = On::from(move |_| u.st.panel.set(None));
    move || {
        if on.get() {
            view! { <PairCard code=u.st.code phone=u.phone on_copy=On::from(move |_| u.copy_code()) on_close=close /> }.into_any()
        } else {
            view! { <PairSetup u=u close=close /> }.into_any()
        }
    }
}

/// Trang đăng ký Cloudflare, và trang dựng kho từ thư mục `server/` của repo này. Cloudflare tự chép code và chạy
/// `npm run deploy`, nên người dùng không phải gõ lệnh nào.
const SIGN_UP: &str = "https://dash.cloudflare.com/sign-up";
const DEPLOY: &str = "https://deploy.workers.cloudflare.com/?url=https://github.com/RealDangTan/BlitzBlitz/tree/main/server";

/// Lần đầu nối máy: máy này dựng kho mới, hay vào kho của máy khác.
#[component]
fn PairSetup(u: Ui, close: On) -> impl IntoView {
    // Dựng kho phải qua vài trang web. Làm việc đó trên PC dễ hơn nhiều, nên máy Android mở ở ô nhập mã.
    let first = RwSignal::new(!u.touch);
    let server = RwSignal::new(u.st.pair.with_untracked(|p| p.server.clone()));
    let busy = u.st.busy;
    let start = move || {
        if !busy.get_untracked() {
            u.start_sync(server.get_untracked().trim().to_owned());
        }
    };
    let act = calc(move || if busy.get() { t!("Đang bật") } else { t!("Bật đồng bộ") }.to_owned());
    let join_name = if u.touch { t!("Nối với PC") } else { t!("Nối với máy khác") };
    let desk = !u.phone;
    view! {
        <div style=if desk { "padding: 18px 0" } else { "padding: 6px 0 0" }>
            {desk.then(|| view! {
                <h4 style="margin: 0 0 12px; font-size: 19px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.15">
                    {t!("Nối thêm một máy")}
                </h4>
            })}
            <div style="margin-bottom: 14px">
                <Segmented label=t!("Máy này là") fill=u.phone>
                    <SegItem icon="" label=t!("Máy đầu tiên") fill=u.phone on=first on_press=On::from(move |_| first.set(true)) />
                    <SegItem icon="" label=join_name fill=u.phone on=calc(move || !first.get()) on_press=On::from(move |_| first.set(false)) />
                </Segmented>
            </div>
            <Show when=yes!(first)>
                <p style="margin: 0 0 8px; font: 700 15px/1.5 Nunito, sans-serif; color: var(--ink-2); text-wrap: pretty">
                    {t!("Các máy khớp nhau qua một kho nhỏ trên mạng. Kho là của riêng bạn, đặt ở Cloudflare, miễn phí và không cần thẻ. Dữ liệu được khóa trước khi rời máy nên Cloudflare không đọc được.")}
                </p>
                <p style="margin: 0 0 18px; font: 700 15px/1.5 Nunito, sans-serif; color: var(--ink-2); text-wrap: pretty">
                    {t!("Chỉ dùng một máy thì bạn không cần kho. Kho chỉ dựng một lần, các máy sau quét mã là xong.")}
                </p>
                <ol style="margin: 0; padding: 0; list-style: none; display: flex; flex-direction: column; gap: 18px">
                    <GuideStep n=1 title=t!("Tạo tài khoản Cloudflare") note=t!("Có tài khoản rồi thì qua bước 2.")>
                        <Button label=t!("Mở trang đăng ký") kind="soft" icon="log-in" on_press=On::from(move |_| u.open_page(SIGN_UP)) />
                    </GuideStep>
                    <GuideStep n=2 title=t!("Dựng kho") note=t!("Cloudflare nhờ bạn đăng nhập GitHub hoặc GitLab để giữ một bản mã nguồn của kho; chưa có thì tạo miễn phí. Các ô khác để nguyên rồi bấm nút Deploy. Thấy mời nâng lên gói trả tiền thì bỏ qua.")>
                        <Button label=t!("Mở trang dựng kho") kind="soft" icon="cloud" on_press=On::from(move |_| u.open_page(DEPLOY)) />
                    </GuideStep>
                    <GuideStep n=3 title=t!("Chép địa chỉ của kho") note=t!("Dựng xong, Cloudflare hiện một địa chỉ có đuôi workers.dev. Bạn chép cả địa chỉ đó.") />
                    <GuideStep n=4 title=t!("Dán địa chỉ vào đây") note=t!("Kho vừa dựng có thể cần vài phút mới nối được, app tự thử lại. Dòng tên máy này ghi “Đang dùng” là đã nối.")>
                        <Field label=t!("Địa chỉ của kho") hint="blitzblitz.ten-cua-ban.workers.dev" value=server on_enter=move |()| start() />
                    </GuideStep>
                </ol>
                <div style="margin-top: 16px; display: flex; flex-wrap: wrap; gap: 10px">
                    <Button label=act kind="primary" on_press=On::from(move |_| start()) />
                    {desk.then(|| view! { <Button label=t!("Đóng") kind="soft" on_press=close /> })}
                </div>
            </Show>
            <Show when=move || !first.get()>
                <JoinForm on_join=move |()| u.joined() on_close=if desk { close } else { On::default() } />
            </Show>
        </div>
    }
}

/// Một bước trong hướng dẫn dựng kho.
#[component]
fn GuideStep(n: u8, title: &'static str, note: &'static str, #[prop(optional)] children: Option<Children>) -> impl IntoView {
    view! {
        <li style="display: flex; gap: 14px">
            <span aria-hidden="true" style="flex: none; width: 34px; height: 34px; display: grid; place-items: center; background: #2560f0; border-radius: 12px; color: #ffffff; font: 800 17px/1 Nunito, sans-serif">
                {n}
            </span>
            <div style="flex: 1; min-width: 0">
                <h5 style="margin: 5px 0 0; font: 800 17px/1.35 Nunito, sans-serif; color: var(--ink)">
                    {title}
                </h5>
                <p style="margin: 3px 0 10px; font: 700 15px/1.5 Nunito, sans-serif; color: var(--ink-2); text-wrap: pretty">
                    {note}
                </p>
                {children.map(|c| c())}
            </div>
        </li>
    }
}

#[component]
fn RenamePanel(u: Ui) -> impl IntoView {
    let name = RwSignal::new(u.st.pair.with_untracked(|p| p.devices.iter().find(|d| d.me).map(|d| d.name.clone())).unwrap_or_default());
    let save = move || {
        let name = name.get_untracked().trim().to_owned();
        if name.is_empty() {
            u.app.say(t!("Bạn đặt cho máy một cái tên nhé"));
        } else {
            u.rename(name);
        }
    };
    view! {
        <div style=if u.phone { "padding: 4px 0 0" } else { "padding: 16px 0 18px" }>
            <Field label=t!("Tên máy này") value=name most=60 on_enter=move |()| save() />
            <div style="margin-top: 14px; display: flex; justify-content: flex-end; gap: 10px">
                <Button label=t!("Thôi" @ "nút") kind="soft" on_press=On::from(move |_| u.st.panel.set(None)) />
                <Button label=t!("Lưu tên") kind="primary" on_press=On::from(move |_| save()) />
            </div>
        </div>
    }
}

/// Một thư mục trong danh sách chọn.
#[derive(Clone, PartialEq)]
struct Dir {
    path: String,
    name: String,
    note: String,
    deep: bool,
}

impl From<Root> for Dir {
    fn from(r: Root) -> Dir {
        // Tên ổ đĩa đã nói đủ, khỏi lặp lại đường dẫn.
        let note = if r.name.contains(r.path.trim_end_matches(['\\', '/'])) { t!("Ổ đĩa").into() } else { r.path.clone() };
        Dir { path: r.path, name: r.name, note, deep: true }
    }
}

impl From<DirInfo> for Dir {
    fn from(d: DirInfo) -> Dir {
        let note = match (d.dirs, d.files) {
            (0, 0) => t!("Trống").into(),
            (0, files) => t!("{files} file", files),
            (dirs, 0) => t!("{dirs} thư mục", dirs),
            (dirs, files) => t!("{dirs} thư mục, {files} file", dirs, files),
        };
        Dir { path: d.path, name: d.name, note, deep: d.deep }
    }
}

#[component]
fn FolderPanel(u: Ui) -> impl IntoView {
    // Các thư mục đã đi vào, từ ngoài vào trong. Trống là đang ở danh sách ổ đĩa.
    let trail = RwSignal::new(Vec::<(String, String)>::new());
    let dirs = RwSignal::new(Vec::<Dir>::new());
    let pick = RwSignal::new(None::<String>);
    let here = Memo::new(move |_| trail.with(|t| t.last().map(|(path, _)| path.clone())));
    Effect::new(move |_| {
        let at = here.get();
        pick.set(None);
        spawn_local(async move {
            let got: Result<Vec<Dir>, _> = match &at {
                None => api::roots().await.map(|r| r.into_iter().map(Dir::from).collect()),
                Some(path) => api::dirs(path).await.map(|d| d.into_iter().map(Dir::from).collect()),
            };
            // Người dùng đã đi tiếp thì câu trả lời này cũ rồi.
            if here.try_get_untracked() != Some(at) {
                return;
            }
            match got {
                Ok(list) => dirs.set(list),
                Err(e) => {
                    dirs.set(Vec::new());
                    u.app.say(e.0);
                }
            }
        });
    });
    let title = calc(move || trail.with(|t| t.last().map_or(t!("Chọn nơi lưu").to_owned(), |(_, name)| name.clone())));
    let inside = calc(move || trail.with(|t| !t.is_empty()));
    let chosen = calc(move || pick.get().or_else(|| here.get()));
    let path = calc(move || chosen.get().unwrap_or_else(|| t!("Bản sao lưu sẽ nằm trong thư mục bạn chọn").into()));
    let up = On::from(move |_| {
        trail.update(|t| {
            t.pop();
        });
    });
    let done = On::from(move |_| match chosen.get_untracked() {
        Some(dir) => u.keep_in(dir),
        None => u.app.say(t!("Bạn chọn một thư mục trước nhé")),
    });
    let empty = calc(move || inside.get() && dirs.with(Vec::is_empty));
    view! {
        <div style="padding: 14px 0 16px">
            <div style="min-height: 44px; display: flex; align-items: center; gap: 8px">
                <Show when=yes!(inside)>
                    <IconButton icon="chevron-left" label=t!("Ra ngoài một thư mục") kind="plain" size=40.0 glyph=22.0 w=3.0 on_press=up />
                </Show>
                <div style="flex: 1; min-width: 0">
                    <h4 style="margin: 0; font-size: 19px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.15; overflow: hidden; text-overflow: ellipsis; white-space: nowrap">
                        <span>{txt!(title)}</span>
                    </h4>
                    <div style="margin-top: 2px; font: 700 14px/1.4 Nunito, sans-serif; color: var(--ink-mid); overflow-wrap: anywhere">
                        <span>{txt!(path)}</span>
                    </div>
                </div>
            </div>
            <div data-scroll style="margin: 10px 0 14px; max-height: 260px; overflow: auto; scrollbar-width: thin; scrollbar-color: var(--line-2) transparent; display: flex; flex-direction: column; gap: 2px">
                <Each list=dirs key=|_, d: &Dir| d.path.clone() let:d>
                    <FolderPick title=sig!(d.name) note=sig!(d.note) deep=sig!(d.deep) hue=calc(move || if pick.get() == Some(d.with(|d| d.path.clone())) { "mint" } else { "yellow" })
                        on=calc(move || pick.get() == Some(d.with(|d| d.path.clone())))
                        on_press=On::from(move |_| pick.set(Some(d.with_untracked(|d| d.path.clone()))))
                        on_enter=On::from(move |_| trail.update(|t| t.push(d.with_untracked(|d| (d.path.clone(), d.name.clone()))))) />
                </Each>
                <Show when=yes!(empty)>
                    <p style="margin: 6px 10px; font: 700 15px/1.4 Nunito, sans-serif; color: var(--ink-mid)">{t!("Trong này không có thư mục con")}</p>
                </Show>
            </div>
            <div style="display: flex; justify-content: flex-end; gap: 10px">
                <Button label=t!("Thôi" @ "nút") kind="soft" on_press=On::from(move |_| u.st.panel.set(None)) />
                <Button label=t!("Để ở đây") kind="primary" on_press=done />
            </div>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_folder_says_what_is_inside() {
        let dir = |dirs, files| Dir::from(DirInfo { path: "D:\\a".into(), name: "a".into(), modified: 0, deep: dirs > 0, dirs, files }).note;
        assert_eq!(dir(0, 0), "Trống");
        assert_eq!(dir(2, 0), "2 thư mục");
        assert_eq!(dir(0, 7), "7 file");
        assert_eq!(dir(2, 7), "2 thư mục, 7 file");
    }

    #[test]
    fn a_drive_does_not_repeat_its_own_letter() {
        let root = |path: &str, name: &str| Dir::from(Root { path: path.into(), name: name.into(), icon: "hard-drive".into() }).note;
        assert_eq!(root("D:\\", "Ổ D:"), "Ổ đĩa");
        assert_eq!(root("C:\\Users\\a\\Documents", "Documents"), "C:\\Users\\a\\Documents");
    }
}
