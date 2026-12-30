//! MCP hai chiều: cho hệ thống khác gọi vào app, và cho Zét dùng công cụ của hệ thống khác.

use super::panels::PanelBox;
use super::remote::Named;
use super::ui::{Card, Ui};
use crate::join::Field;
use crate::prelude::*;
use blitz_core::id::derived;
use blitz_core::wire::origin;
use wasm_bindgen_futures::JsFuture;

/// Tên tạm khi người dùng không đặt: tên máy chủ, hoặc tên chương trình.
fn called(at: &str) -> String {
    match origin(at).as_deref().and_then(|o| o.split_once("://")) {
        Some((_, host)) => host.to_owned(),
        None => at.split_whitespace().next().unwrap_or_default().rsplit(['/', '\\']).next().unwrap_or_default().to_owned(),
    }
}

impl Ui {
    pub fn load_door(self) {
        spawn_local(async move {
            if let Ok(door) = api::door().await {
                self.st.door.set(door);
            }
        });
    }

    pub fn link_card(self, open: Option<Panel>) -> Card {
        let (on, links) = self.app.local.with(|l| (l.mcp, l.links.clone()));
        let door = self.st.door.get();
        let what = t!("Cho hệ thống khác dùng app này");
        let note = t!("Claude Code, Codex hay app khác trên máy này xem, thêm và sửa được task, habit, board và khối trong Profile, nhưng không xóa được gì");
        let flip = move |_: ev::MouseEvent| {
            self.app.set_local(|l| l.mcp = !l.mcp);
            self.load_door();
        };
        let mut rows = vec![Line::new(what, [Ctl::switch(what, on, flip)]).note(door.trouble.filter(|_| on).unwrap_or_else(|| note.into()))];
        if on {
            let menu = move |e: ev::MouseEvent| {
                self.choose(&e, t!("Chép cách nối"), || {
                    vec![
                        MenuItem::new(t!("Cho Claude Code"), "copy", move |_| self.copy_door(DoorFor::Claude)),
                        MenuItem::new(t!("Cho Codex"), "copy", move |_| self.copy_door(DoorFor::Codex)),
                        MenuItem::new(t!("Cho app khác"), "copy", move |_| self.copy_door(DoorFor::Other)),
                        MenuItem::new(t!("Đổi mã khóa"), "refresh-cw", move |_| self.ask_renew()).danger(),
                    ]
                });
            };
            let pick = Ctl { kind: "pick", what: t!("Chép cách nối").into(), label: t!("Chép").into(), press: menu.into(), ..Ctl::default() };
            rows.push(Line::new(t!("Cách nối vào app"), [pick]).note(t!("{}, chỉ mở trong máy này và cần mã khóa", door.url)));
        }
        let add = Ctl::button(t!("Thêm"), "soft", "plus", move |_: ev::MouseEvent| self.st.panel.set(Some(Panel::Link)));
        let why = t!("Zét tự đọc khi cần, còn việc làm thay đổi bên đó thì hỏi bạn trước");
        rows.push(Line::new(t!("Cho Zét dùng hệ thống khác"), [add]).note(why));
        rows.extend(links.into_iter().map(|l| self.link_line(l)));
        Card { panel: open.filter(|p| *p == Panel::Link), ..Card::new(t!("Nối với hệ thống khác, qua MCP"), rows) }
    }

    fn link_line(self, link: Link) -> Line {
        let Link { id, name, at, on, tools } = link;
        let n = tools.len();
        let mine = id.clone();
        let flip = self.on_local(move |l| {
            if let Some(x) = l.links.iter_mut().find(|x| x.id == mine) {
                x.on = !x.on;
            }
        });
        let (title, place) = (name.clone(), at.clone());
        let more = Ctl::more(t!("Tùy chọn {name}", name), move |e: ev::MouseEvent| {
            let (id, at, gone) = (id.clone(), at.clone(), name.clone());
            let (id2, at2) = (id.clone(), at.clone());
            self.menu(self.near(&e), name.clone(), || {
                vec![
                    MenuItem::new(t!("Đọc lại công cụ"), "refresh-cw", move |_| self.read_link(id2.clone(), at2.clone())),
                    MenuItem::new(t!("Bỏ hệ thống này"), "x", move |_| self.drop_link(id.clone(), at.clone(), gone.clone())).danger(),
                ]
            });
        });
        Line::new(title.clone(), [Ctl::switch(title, on, flip), more]).note(t!("{n} công cụ, {place}", n, place)).icon("plug", "sky")
    }

    fn copy_door(self, how: DoorFor) {
        spawn_local(async move {
            let words = match api::door_words(how).await {
                Ok(words) => words,
                Err(e) => return self.app.say(e.0),
            };
            let done = JsFuture::from(window().navigator().clipboard().write_text(&words)).await;
            self.app.say(match how {
                _ if done.is_err() => t!("Chưa chép được. Bạn thử lại nhé"),
                DoorFor::Claude => t!("Đã chép. Dán vào cửa sổ dòng lệnh rồi bấm Enter"),
                DoorFor::Codex => t!("Đã chép. Dán vào cuối file config.toml của Codex"),
                DoorFor::Other => t!("Đã chép. Dán vào phần MCP trong cài đặt của app kia"),
            });
        });
    }

    fn ask_renew(self) {
        self.ask(|| Ask {
            title: t!("Đổi mã khóa").into(),
            text: t!("Đổi mã khóa? Mọi nơi đang nối vào app sẽ bị ngắt, và cần chép cách nối lại từ đầu.").into(),
            yes: t!("Đổi mã").into(),
            icon: "refresh-cw".into(),
            act: On::from(move |()| self.run(api::door_renew(), move |()| self.app.say(t!("Đã đổi mã khóa")))),
        });
    }

    /// Hỏi được thì mới thêm, nên trong danh sách không có hệ thống nào chưa từng nối.
    fn add_link(self, name: &str, at: &str, secret: String) {
        let (name, at) = (name.trim().to_owned(), at.trim().to_owned());
        if at.is_empty() {
            self.app.say(t!("Bạn dán địa chỉ hoặc lệnh của hệ thống đó nhé"));
            return;
        }
        // Id đi theo địa chỉ, nên thêm lại cùng một nơi là thay dòng cũ chứ không thành hai dòng.
        let id = derived(&["mcp", &at]);
        let ask = async move { api::link_read(&id, &at, Some(&secret)).await.map(|tools| (id, at, tools)) };
        self.run(ask, move |(id, at, tools)| {
            let name = if name.is_empty() { called(&at) } else { name };
            let n = tools.len();
            self.st.panel.set(None);
            self.app.say(t!("Đã nối {name}, có {n} công cụ", name, n));
            self.app.set_local(|l| {
                l.links.retain(|x| x.id != id);
                l.links.push(Link { id, name, at, on: true, tools });
            });
        });
    }

    fn read_link(self, id: Id, at: String) {
        let ask = async move { api::link_read(&id, &at, None).await.map(|tools| (id, tools)) };
        self.run(ask, move |(id, tools)| {
            let n = tools.len();
            self.app.say(t!("Đọc lại xong, có {n} công cụ", n));
            self.app.set_local(|l| {
                if let Some(x) = l.links.iter_mut().find(|x| x.id == id) {
                    x.tools = tools;
                }
            });
        });
    }

    fn drop_link(self, id: Id, at: String, name: String) {
        let ask = async move { api::link_forget(&id, &at).await.map(|()| id) };
        self.run(ask, move |id| {
            self.app.set_local(|l| l.links.retain(|x| x.id != id));
            self.app.say(t!("Đã bỏ {name}", name));
        });
    }
}

#[component]
pub fn LinkPanel(u: Ui) -> impl IntoView {
    let (name, at, secret) = (RwSignal::new(String::new()), RwSignal::new(String::new()), RwSignal::new(String::new()));
    let busy = u.st.busy;
    let save = move || {
        if !busy.get_untracked() {
            u.add_link(&name.get_untracked(), &at.get_untracked(), secret.get_untracked());
        }
    };
    let program = Memo::new(move |_| at.with(|at| !at.trim().is_empty() && !at.contains("://")));
    let act = calc(move || if busy.get() { t!("Đang nối") } else { t!("Nối") }.to_owned());
    let about = calc(move || {
        if program.get() {
            t!("App sẽ chạy lệnh này trên máy bạn mỗi khi Zét cần, nên chỉ dán lệnh từ nơi bạn tin.")
        } else {
            t!("Những gì Zét hỏi bên đó sẽ được gửi tới địa chỉ này, nên chỉ nối nơi bạn tin.")
        }
        .to_owned()
    });
    view! {
        <PanelBox u=u panel=Panel::Link>
            <Named label=t!("Tên")>
                <Field label=t!("Tên") hint=t!("Ví dụ: Lịch công ty") value=name most=60 on_enter=move |()| save() />
            </Named>
            <Named label=t!("Địa chỉ web, hoặc lệnh mở chương trình")>
                <Field label=t!("Địa chỉ web, hoặc lệnh mở chương trình") hint="https://example.com/mcp" value=at most=1000 on_enter=move |()| save() />
            </Named>
            {move || {
                let (label, hint) = if program.get() {
                    (t!("Biến môi trường, nếu lệnh cần"), t!("TÊN=giá trị, cách nhau bằng dấu cách"))
                } else {
                    (t!("Mã truy cập, nếu có"), t!("Dán mã vào đây"))
                };
                view! {
                    <Named label=label>
                        <Field label=label hint=hint value=secret most=2000 secret=true on_enter=move |()| save() />
                    </Named>
                }
            }}
            <p style="margin: 10px 0 0; font: 700 14px/1.5 Nunito, sans-serif; color: var(--ink-mid); text-wrap: pretty">
                <span>{txt!(about)}</span>
            </p>
            <div style="margin-top: 14px; display: flex; justify-content: flex-end; gap: 10px">
                <Button label=t!("Thôi" @ "nút") kind="soft" on_press=On::from(move |_| u.st.panel.set(None)) />
                <Button label=act kind="primary" on_press=On::from(move |_| save()) />
            </div>
        </PanelBox>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unnamed_system_is_called_after_its_place() {
        assert_eq!(called("https://mcp.notion.com/mcp"), "mcp.notion.com");
        assert_eq!(called(r"C:\bin\lich.exe --stdio"), "lich.exe");
        assert_eq!(called("npx -y @x/lich"), "npx");
    }
}
