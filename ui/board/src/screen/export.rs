//! Bảng xuất board ra file: chọn phạm vi, loại file và nền, rồi lưu. PC lưu vào thư mục Tải về. Điện thoại và tablet chỉ có
//! PNG (người dùng chốt 30/12/2026), lưu vào thư viện ảnh.

use super::bench::{Bench, name_of};
use super::scene::One;
use crate::dom;
use crate::export::paper::{self, Made};
use crate::export::trace::{self, Stage};
use crate::export::{Format, Reach, plan};
use crate::prelude::*;
use blitz_core::wire::Oops;

impl Bench {
    pub fn open_export(self, reach: Reach) {
        self.end_naming();
        self.end_writing();
        self.end_crop();
        self.shut_card();
        self.export.set(Some(reach));
    }

    /// Xuất một board từ menu của nó. Bảng xuất đọc từ mặt vẽ, nên board phải được mở ra trước.
    pub fn export_board(self, id: &str) {
        if self.is_open(id) {
            return self.open_export(Reach::All);
        }
        let id = id.to_owned();
        scene(Way::Swap, move || {
            self.go(&id);
            self.open_export(Reach::All);
        });
    }

    pub fn shut_export(self) {
        self.export.set(None);
    }

    /// Dựng file rồi lưu. Trả về câu báo cho người dùng.
    async fn write_out(self, reach: &Reach, kind: Format, clear: bool) -> Result<String, Oops> {
        // Nét bút vừa viết cũng phải thành món thì mới có mặt trên trang.
        self.flush();
        paper::settled().await;
        let all = self.peek_all();
        let lots = plan::pages(&all, reach, kind == Format::Pdf);
        let broken = || Oops(t!("App chưa đọc được mặt vẽ. Bạn mở lại board rồi xuất lần nữa nhé.").into());
        let (Some(view), Some(world)) = (self.view.try_get_untracked().flatten(), self.world.try_get_untracked().flatten()) else { return Err(broken()) };
        let (pages, back) = {
            let stage = Stage::new(&view).ok_or_else(broken)?;
            let read = |lot: &Vec<One>| {
                let page = trace::draw(&stage, &world, lot, |t| untrack(|| self.wire(t)), |t| untrack(|| self.area(t)));
                let r = page.span?;
                let edge = plan::EDGE;
                Some((page, Rect::edges((r.x - edge).floor(), (r.y - edge).floor(), (r.r() + edge).ceil(), (r.b() + edge).ceil())))
            };
            (lots.iter().filter_map(read).collect::<Vec<_>>(), if clear { None } else { stage.color("var(--page)") })
        };
        if pages.is_empty() {
            return Err(Oops(t!("Chỗ này chưa có gì để xuất.").into()));
        }
        let Made { file, scale, lost } = paper::make(kind, pages, back, if self.touch { plan::AREA_TOUCH } else { plan::AREA }).await?;
        let name = plan::file_name(&self.export_title(reach), kind);
        // Khung web của Android không tự lưu được file do trang tạo ra, nên nhờ phần nền.
        let mut said = if self.touch && bridge::is_native() {
            api::picture_save(&file, &name).await?;
            t!("Đã lưu {name} vào thư viện ảnh", name)
        } else if dom::save(&name, &file) {
            t!("Đang lưu {name} vào thư mục Tải về", name)
        } else {
            return Err(Oops(t!("Không lưu được file vào thư mục Tải về. Bạn thử lại nhé.").into()));
        };
        if scale < 1.0 {
            said += &format!(". {}", t!("Board lớn quá nên ảnh chỉ bằng {}% cỡ thật", (scale * 100.0).round().max(1.0)));
        }
        if lost > 0 {
            said += &format!(". {}", t!("Còn {} ảnh chưa có trên máy này nên để trống", lost));
        }
        Ok(said)
    }

    /// Tên board, kèm tên khung khi chỉ xuất một khung.
    fn export_title(self, reach: &Reach) -> String {
        let board = self.peek_board().map(|b| name_of(&b)).unwrap_or_default();
        match reach {
            Reach::Frame(id) => format!("{board} {}", self.peek(id).map(|t| t.words()).unwrap_or_default()),
            _ => board,
        }
    }
}

#[component]
pub fn ExportLayer() -> impl IntoView {
    let b = Bench::here();
    view! {
        <Show when=move || b.export.with(Option::is_some)>
            <ExportCard />
        </Show>
    }
}

fn about(kind: Format) -> &'static str {
    match kind {
        Format::Png => t!("Ảnh nét gấp đôi, gửi hay dán vào đâu cũng được."),
        Format::Pdf => t!("Để in hoặc gửi đi. Xuất cả board thì mỗi khung một trang."),
        Format::Svg => t!("Mở ra sửa tiếp được trong Figma hay Illustrator."),
    }
}

/// Một phần của bảng, có tên ở trên.
fn part(label: &'static str, body: impl IntoView + 'static) -> impl IntoView {
    view! {
        <div role="group" aria-label=label>
            <div style="margin: 0 0 6px 2px; font-size: 14px; font-weight: 800; color: var(--ink-2)">{label}</div>
            {body}
        </div>
    }
}

const CHIPS: &str = "display: flex; flex-wrap: wrap; gap: 8px";

#[component]
fn ExportCard() -> impl IntoView {
    let b = Bench::here();
    let title = if b.touch { t!("Xuất ra ảnh") } else { t!("Xuất ra file") };
    let close = On::from(move |_: ev::MouseEvent| b.shut_export());
    back_closes(move |()| b.shut_export());
    let (kind, clear) = (RwSignal::new(Format::Png), RwSignal::new(false));
    let (busy, wrong) = (RwSignal::new(false), RwSignal::new(String::new()));

    let one = move |reach: Reach, label: String| {
        let own = reach.clone();
        let on = Memo::new(move |_| b.export.with(|r| r.as_ref() == Some(&own)));
        view! { <Chip label=label icon="" on=on on_press=move |_| b.export.set(Some(reach.clone())) /> }
    };
    // Mở từ menu của vài món thì đó là các món đang chọn. Chỉ chọn một khung thì đã có nút riêng của khung đó.
    let picked = match b.export.get_untracked() {
        Some(Reach::Picked(ids)) => ids,
        _ => b.picked.get_untracked(),
    };
    let all = b.peek_all();
    let frames: Vec<&One> = all.iter().filter(|t| t.what() == What::Frame).collect();
    let single = matches!(&picked[..], [id] if frames.iter().any(|f| f.id == *id));
    let some = (!picked.is_empty() && !single).then(|| {
        let label = t!("{} món đang chọn", picked.len());
        one(Reach::Picked(picked), label)
    });
    let named = |f: &One| {
        let name = f.words();
        // Khung chưa đặt tên thì gọi như nhãn của nó trên mặt vẽ.
        one(Reach::Frame(f.id.clone()), if name.trim().is_empty() { t!("Khung mới").to_owned() } else { name })
    };
    let frames = frames.into_iter().map(named).collect_view();
    let reaches = view! { <div style=format!("{CHIPS}; max-height: 134px; overflow: auto; scrollbar-width: thin; scrollbar-color: var(--line-2) transparent")>{one(Reach::All, t!("Cả board").to_owned())} {some} {frames}</div> };

    let kinds = (!b.touch).then(|| part(t!("Loại file"), view! {
        <Segmented label=t!("Loại file") fill=true>
            {Format::ALL.map(|k| view! {
                <div style="flex: 1; min-width: 0">
                    <SegItem icon="" label=k.name() fill=true on=calc(move || kind.get() == k) on_press=move |_| kind.set(k) />
                </div>
            }).collect_view()}
        </Segmented>
        <div style="margin: 6px 2px 0; font-size: 14px; line-height: 1.4; color: var(--ink-2)">{move || about(kind.get())}</div>
    }));
    let ground = move || {
        let chip = |to: bool, label: &'static str| view! { <Chip label=label icon="" on=calc(move || clear.get() == to) on_press=move |_| clear.set(to) /> };
        part(t!("Nền" @ "file"), view! { <div style=CHIPS>{chip(false, t!("Nền board"))} {chip(true, t!("Trong suốt"))}</div> })
    };

    let start = move |_: ev::MouseEvent| {
        let Some(reach) = b.export.get_untracked().filter(|_| !busy.get_untracked()) else { return };
        let kind = kind.get_untracked();
        // PDF không có nền trong suốt.
        let clear = clear.get_untracked() && kind != Format::Pdf;
        busy.set(true);
        wrong.set(String::new());
        spawn_local(async move {
            let done = b.write_out(&reach, kind, clear).await;
            // Bảng có khi đã bị đóng giữa chừng, lúc đó `try_set` trả lại giá trị chứ không đặt.
            let open = busy.try_set(false).is_none();
            match done {
                Ok(said) => {
                    if open {
                        b.shut_export();
                    }
                    b.app.say(said);
                }
                Err(Oops(why)) if open => wrong.set(why),
                Err(Oops(why)) => b.app.say(why),
            }
        });
    };
    let label = calc(move || if busy.get() { t!("Đang xuất") } else { t!("Xuất") }.to_owned());
    view! {
        <div style="position: absolute; inset: 0; z-index: 45; padding: 22px; box-sizing: border-box; display: flex; align-items: center; justify-content: center">
            <button type="button" data-cover tabindex="-1" aria-label=t!("Đóng") on:click=fire!(close) style="position: absolute; inset: 0; width: 100%; padding: 0; border: 0; background: var(--shade); cursor: default; animation: bz-fade .18s ease" />
            <section role="dialog" aria-label=title style="position: relative; width: min(460px, 100%); max-height: 100%; box-sizing: border-box; background: var(--paper); border: 2px solid var(--line-2); border-bottom: 6px solid var(--line-2); border-radius: 22px; display: flex; flex-direction: column; overflow: hidden; animation: bz-rise .22s ease">
                <div style="flex: none; min-height: 60px; box-sizing: border-box; padding: 6px 10px 4px 22px; display: flex; align-items: center; gap: 8px">
                    <h2 style="margin: 0; flex: 1; min-width: 0; font-size: 22px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.15">{title}</h2>
                    <IconButton icon="x" label=t!("Đóng") kind="plain" size=40.0 glyph=20.0 w=2.8 on_press=close />
                </div>
                <div data-scroll style="flex: 1; min-height: 0; overflow: auto; overscroll-behavior: contain; scrollbar-width: thin; scrollbar-color: var(--line-2) transparent; box-sizing: border-box; padding: 4px 22px 18px; display: flex; flex-direction: column; gap: 18px">
                    {part(t!("Xuất phần nào"), reaches)}
                    {kinds}
                    <Show when=move || kind.get() != Format::Pdf>{ground()}</Show>
                </div>
                <div style="flex: none; padding: 0 22px 18px; display: flex; align-items: center; gap: 14px">
                    <div role="alert" style="flex: 1; min-width: 0; font-size: 14px; font-weight: 700; line-height: 1.4; color: var(--red)">{move || wrong.get()}</div>
                    <div style="flex: none"><Button label=label icon="download" on_press=start /></div>
                </div>
            </section>
        </div>
    }
}
