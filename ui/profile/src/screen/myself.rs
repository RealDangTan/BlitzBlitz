//! Bảng MYSELF.md: đọc chữ người dùng đưa vào, nhờ Zét xếp lại khi cần, và xuất trang ra một file mới.
use crate::dom;
use crate::prelude::*;
use blitz_core::blocks;
use blitz_core::myself::{self, Part};
use blitz_core::{BlockKind, Hue};
use wasm_bindgen_futures::JsFuture;
use web_sys::File;

/// File viết về một người không dài tới mức này, nên quá là chọn nhầm file.
const BIGGEST: f64 = 1_000_000.0;
const FILE: &str = "MYSELF-blitzblitz.md";

impl State {
    pub(super) fn open_myself(self) {
        self.cover_open.set(false);
        self.myself.set(Some(MyselfBox::default()));
    }

    /// Lỡ đóng lúc chưa đưa vào thì vẫn mở lại được, chữ còn nguyên.
    pub(super) fn close_myself(self) {
        self.stop_zet();
        let Some(m) = self.myself.get_untracked() else { return };
        self.myself.set(None);
        if !m.text.trim().is_empty() {
            self.app.say_button(t!("Chưa đưa khối nào vào trang"), t!("Mở lại"), move |()| {
                self.app.said.set(None);
                self.myself.set(Some(m.clone()));
            });
        }
    }

    fn change_myself(self, f: impl FnOnce(&mut MyselfBox)) {
        self.myself.update(|m| {
            if let Some(m) = m {
                f(m);
            }
        });
    }

    /// Đọc một file, không bao giờ ghi vào nó.
    fn read_myself(self, file: File) {
        let name = file.name().to_lowercase();
        if ![".md", ".markdown", ".txt"].iter().any(|end| name.ends_with(end)) {
            return self.change_myself(|m| m.oops = t!("Mình chỉ đọc được file .md và .txt.").into());
        }
        if file.size() > BIGGEST {
            return self.change_myself(|m| m.oops = t!("File này to quá. Bạn xem lại có chọn nhầm không nhé.").into());
        }
        spawn_local(async move {
            let text = JsFuture::from(file.text()).await.ok().and_then(|t| t.as_string());
            self.change_myself(|m| match text {
                Some(text) => (m.text, m.was, m.oops) = (text, None, String::new()),
                None => m.oops = t!("Không đọc được file này. Bạn thử chọn lại nhé.").into(),
            });
        });
    }

    fn ask_zet(self) {
        let Some(m) = self.myself.get_untracked().filter(|m| !m.busy) else { return };
        let turn = self.next_ask();
        self.change_myself(|m| (m.busy, m.oops) = (true, String::new()));
        spawn_local(async move {
            let got = api::ai_myself(&m.text).await;
            // Đã bấm Dừng hoặc đóng bảng thì câu trả lời này không còn ai đợi.
            if self.zet_turn.get_value() != turn {
                return;
            }
            self.change_myself(|m| {
                m.busy = false;
                match got {
                    Ok(md) => m.was = Some(std::mem::replace(&mut m.text, md)),
                    Err(e) => m.oops = e.0,
                }
            });
        });
    }

    fn stop_zet(self) {
        if self.myself.with_untracked(|m| m.as_ref().is_some_and(|m| m.busy)) {
            self.next_ask();
            self.change_myself(|m| m.busy = false);
            spawn_local(async {
                let _ = api::ai_stop().await;
            });
        }
    }

    fn next_ask(self) -> u32 {
        self.zet_turn.update_value(|n| *n += 1);
        self.zet_turn.get_value()
    }

    fn take_myself(self) {
        let Some(m) = self.myself.get_untracked().filter(|m| !m.busy) else { return };
        let page = myself::read(&m.text);
        let (action, all, fresh) = self.app.peek(|d| {
            let fresh = myself::preview(d, &page).parts.iter().filter(|(_, old)| !old).count();
            (myself::take(d, &page), page.parts.len(), fresh)
        });
        spawn_local(async move {
            match self.app.act(action).await {
                Ok(reply) => {
                    self.myself.set(None);
                    let said = if fresh > 0 { t!("Đã đưa {all} khối vào trang, {fresh} khối mới", all, fresh) } else { t!("Đã đưa {all} khối vào trang", all) };
                    self.app.say_undo(said, reply.batch);
                }
                Err(e) => self.change_myself(|m| m.oops = e.0),
            }
        });
    }

    fn save_myself(self, text: &str) {
        let name = FILE;
        self.app.say(if dom::save_text(name, text) { t!("Đang lưu {name} vào thư mục Tải về", name) } else { t!("Chưa lưu được file. Bạn bấm Chép rồi dán ra chỗ khác nhé").into() });
    }
}

/// Một dòng kể trong khối có gì.
fn note(p: &Part) -> String {
    let names = |all: Vec<&str>| all.into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(", ");
    match p.kind {
        BlockKind::Text => p.text.replace('\n', " "),
        BlockKind::Stops => t!("{} mốc: {}", p.stops.len(), names(p.stops.iter().map(|s| s.title.as_str()).collect())),
        BlockKind::Tiles => names(p.tiles.iter().map(String::as_str).collect()),
        BlockKind::Chips | BlockKind::Pairs => names(p.pairs.iter().map(|p| p.name.as_str()).collect()),
    }
}

#[component]
pub(super) fn MyselfDialog() -> impl IntoView {
    let s = State::here();
    let phone = s.phone;
    let on = Memo::new(move |_| s.myself.with(Option::is_some));
    let now = calc(move || s.myself.get().unwrap_or_default());
    let page = Memo::new(move |_| now.with(|m| myself::read(&m.text)));
    let seen = Memo::new(move |_| page.with(|p| s.app.with(|d| myself::preview(d, p))));
    let found = calc(move || {
        let head = page.with(|p| {
            let title = if p.name.is_empty() { t!("Phần đầu trang").to_owned() } else { p.name.clone() };
            let links = p.links.iter().map(|l| l.name.as_str()).collect::<Vec<_>>().join(", ");
            let note = if p.intro.is_empty() { links.clone() } else { p.intro.clone() };
            let any = !(p.name.is_empty() && p.intro.is_empty() && links.is_empty());
            any.then(|| MyselfRow { title, note, icon: "user-round", hue: Hue::Yellow.as_str(), tag: t!("Đầu trang"), fresh: false })
        });
        let parts = seen.with(|v| {
            let row = |(p, old): &(Part, bool)| {
                let (icon, hue) = blocks::look(&p.title);
                MyselfRow { title: p.title.clone(), note: note(p), icon, hue: hue.as_str(), tag: if *old { t!("Thay khối cũ") } else { t!("Khối mới") }, fresh: !old }
            };
            v.parts.iter().map(row).collect::<Vec<_>>()
        });
        head.into_iter().chain(parts).collect::<Vec<_>>()
    });
    let outs = calc(move || s.app.with(|d| now.with(|m| myself::exports(d).into_iter().map(|x| (x.block.id.clone(), x.title, !m.skip.contains(&x.block.id))).collect::<Vec<_>>())));
    let out = Memo::new(move |_| {
        let ids: Vec<Id> = outs.get().into_iter().filter(|x| x.2).map(|x| x.0).collect();
        s.app.with(|d| myself::write(d, &ids))
    });
    let skip = move |id: Id| {
        s.change_myself(|m| match m.skip.iter().position(|x| *x == id) {
            Some(i) => drop(m.skip.remove(i)),
            None => m.skip.push(id),
        });
    };
    let panel = move || {
        view! {
            <div style="flex: 1; min-height: 0; display: grid; grid-template: minmax(0, 1fr) / minmax(0, 1fr)">
                <MyselfPanel phone=phone now=now found=found count=calc(move || seen.with(|v| v.parts.len())) kept=calc(move || seen.with(|v| v.kept.clone())) outs=outs out=out
                    on_tab=move |out| s.change_myself(|m| m.out = out)
                    on_text=move |text| s.change_myself(|m| (m.text, m.was, m.oops) = (text, None, String::new()))
                    on_file=move |f| s.read_myself(f)
                    on_ask=move |_| s.ask_zet()
                    on_stop=move |_| s.stop_zet()
                    on_back=move |_| s.change_myself(|m| if let Some(was) = m.was.take() { m.text = was })
                    on_take=move |_| s.take_myself()
                    on_skip=skip
                    on_save=move |_| s.save_myself(&out.get_untracked())
                    on_say=move |text: &'static str| s.app.say(text)
                    {..} style="min-height: 0" />
            </div>
        }
    };
    view! {
        <Show when=yes!(on)>
            {if phone {
                view! { <Page title="MYSELF.md" on_back=move |_| s.close_myself()>{panel()}</Page> }.into_any()
            } else {
                view! { <Dialog title="MYSELF.md" w=980 h=780 on_close=move |_| s.close_myself()>{panel()}</Dialog> }.into_any()
            }}
        </Show>
    }
}
