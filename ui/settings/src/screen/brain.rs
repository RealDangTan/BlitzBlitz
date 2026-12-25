//! Trang AI và giọng nói.
//!
//! Với Codex và Claude Code, app không giữ khóa nào: nút đăng nhập mở công cụ của hãng, người dùng tự đăng nhập ở đó.
//! AI và nghe qua API nằm ở `remote.rs`, MCP nằm ở `links.rs`.

use super::ui::{Card, Ui};
use crate::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;

const HEAR: &str = vi!("Đổi giọng nói thành chữ ngay trên máy, không cần mạng");

fn name(kind: AiKind) -> &'static str {
    match kind {
        AiKind::Codex => "ChatGPT",
        AiKind::Claude => "Claude",
        AiKind::Api => "API",
    }
}

/// Công cụ mà app gọi, đã có sẵn trên máy của người dùng.
fn tool(tool: AiTool) -> &'static str {
    match tool {
        AiTool::Codex => "Codex",
        AiTool::Claude => "Claude Code",
    }
}

fn of(ai: &AiState, kind: AiKind) -> AiLogin {
    match kind {
        AiKind::Codex => ai.codex,
        AiKind::Claude => ai.claude,
        AiKind::Api => ai.api,
    }
}

/// Micro của máy. Chưa cho phép dùng micro lần nào thì trình duyệt giấu tên, nên đánh số tạm.
async fn microphones() -> Option<Vec<(String, String)>> {
    let list = window().navigator().media_devices().ok()?.enumerate_devices().ok()?;
    let list: js_sys::Array = JsFuture::from(list).await.ok()?.dyn_into().ok()?;
    let inputs = list.iter().filter_map(|d| d.dyn_into::<web_sys::MediaDeviceInfo>().ok());
    // "default" và "communications" là tên khác của một micro đã có trong danh sách.
    let real = inputs.filter(|d| {
        d.kind() == web_sys::MediaDeviceKind::Audioinput && !["", "default", "communications"].contains(&d.device_id().as_str())
    });
    let named = |(i, d): (usize, web_sys::MediaDeviceInfo)| {
        let label = Some(d.label()).filter(|l| !l.is_empty()).unwrap_or_else(|| t!("Micro {}", i + 1));
        (d.device_id(), label)
    };
    Some(real.enumerate().map(named).collect())
}

impl Ui {
    /// AI và gói nghe chỉ chạy trên PC. Điện thoại nói thẳng điều đó thay vì đưa ra nút không làm được gì.
    fn pc_only(self) -> bool {
        self.touch && bridge::is_native()
    }

    pub fn load_ai(self) {
        if self.pc_only() || !bridge::is_native() {
            return;
        }
        self.check_ai();
        self.load_door();
        spawn_local(async move {
            if let Ok(pack) = api::voice_pack().await {
                self.st.pack.set(pack);
            }
            if let Some(mics) = microphones().await {
                self.st.mics.set(mics);
            }
        });
    }

    pub fn check_ai(self) {
        if self.st.ai_busy.get_untracked() {
            return;
        }
        self.st.ai_busy.set(true);
        spawn_local(async move {
            let state = api::ai_state().await;
            self.st.ai_busy.set(false);
            match state {
                Ok(state) => self.st.ai.set(state),
                Err(e) => self.app.say(e.0),
            }
        });
    }

    pub fn brain(self) -> Vec<Card> {
        let ai = self.st.ai.get();
        let now = self.app.local.with(|l| l.ai);
        let choice = |kind: AiKind| {
            let login = of(&ai, kind);
            Choice { label: name(kind).into(), on: now == kind, press: On::from(move |_| self.choose_ai(kind, login)) }
        };
        // Khóa API nằm trong kho mật khẩu của Windows, nên AI qua API chỉ có trên PC.
        let kinds = [AiKind::Codex, AiKind::Claude, AiKind::Api].into_iter().filter(|k| !self.touch || *k != AiKind::Api);
        let which = Ctl { kind: "seg", what: t!("Dùng AI nào").into(), items: kinds.map(choice).collect(), ..Ctl::default() };
        let tools = [AiTool::Codex, AiTool::Claude].map(|kind| self.tool_line(kind, of(&ai, kind.into())));
        let note = match now {
            AiKind::Api => t!("App gọi thẳng bằng khóa của bạn. Model nào tính tiền thì dòng dưới ghi rõ"),
            _ => t!("App dùng gói tháng bạn đang có, không tính thêm tiền"),
        };
        let mut rows = vec![Line::new(t!("Dùng AI nào"), [which]).note(note)];
        if self.pc_only() {
            rows.clear();
        }
        rows.extend(tools);
        if self.touch {
            return vec![Card::new("AI", rows), Card::new(t!("Giọng nói"), self.voice_lines())];
        }
        rows.extend(self.api_lines(&ai));
        let open = self.st.panel.get().filter(|_| !self.phone);
        let brain = Card { panel: open.filter(|p| matches!(p, Panel::Api | Panel::Model)), ..Card::new("AI", rows) };
        let voice = self.ear_lines().into_iter().chain(self.voice_lines()).collect::<Vec<_>>();
        let voice = Card { panel: open.filter(|p| *p == Panel::Ear), ..Card::new(t!("Giọng nói"), voice) };
        vec![brain, voice, self.link_card(open)]
    }

    fn voice_lines(self) -> Vec<Line> {
        if self.pc_only() {
            vec![Line::new(t!("Gói nghe tiếng Việt"), [Ctl::state(t!("Chỉ chạy trên PC"), "gray")]).note(t!("Trên {} bạn dùng nút micro của bàn phím nhé", kit::screen::handheld()))]
        } else {
            vec![self.pack_line(), self.mic_line()]
        }
    }

    fn choose_ai(self, kind: AiKind, login: AiLogin) {
        if kind == AiKind::Api {
            if !self.needs_key() {
                self.app.set_local(|l| l.ai = kind);
                if self.app.local.with_untracked(|l| l.api.model.id.is_empty()) {
                    self.st.panel.set(Some(Panel::Model));
                }
            }
        } else if matches!(login, AiLogin::In | AiLogin::Unknown) {
            self.app.set_local(|l| l.ai = kind);
        } else if self.touch {
            self.app.say(t!("Đăng nhập {} trên PC trước rồi chọn nhé", name(kind)));
        } else {
            self.app.say(t!("Đăng nhập {} trước rồi chọn nhé", name(kind)));
        }
    }

    fn tool_line(self, kind: AiTool, login: AiLogin) -> Line {
        let name = name(kind.into());
        let note = t!("Qua {} {}", tool(kind), if self.touch { t!("trên PC") } else { t!("trên máy này") });
        if self.pc_only() {
            return Line::new(name, [Ctl::state(t!("Chỉ chạy trên PC"), "gray")]).note(note);
        }
        let waiting = self.st.login.get() == Some(kind);
        let busy = self.st.ai_busy.get();
        let sign_in = Ctl::button(t!("Đăng nhập"), "soft", "", move |_: ev::MouseEvent| self.sign_in(kind));
        let look = Ctl::button(t!("Xem lại"), "soft", "", move |_: ev::MouseEvent| self.check_ai());
        let (state, action, note) = match login {
            _ if waiting => {
                let stop = Ctl::button(t!("Thôi" @ "nút"), "soft", "", move |_: ev::MouseEvent| {
                    spawn_local(async move {
                        let _ = api::ai_stop().await;
                    });
                });
                (Ctl::state(t!("Đang chờ bạn đăng nhập"), "yellow"), Some(stop), note)
            }
            AiLogin::In => (Ctl::state(t!("Đã đăng nhập"), "mint"), None, note),
            AiLogin::Out => (Ctl::state(t!("Chưa đăng nhập"), "gray"), Some(sign_in), note),
            AiLogin::Paid => (
                Ctl::state(t!("Đang dùng API key"), "coral"),
                Some(sign_in),
                t!("Cách này có thể mất tiền nên app không dùng. Đăng nhập lại bằng gói tháng nhé").into(),
            ),
            AiLogin::Unknown if busy => (Ctl::state(t!("Đang xem"), "gray"), None, note),
            AiLogin::Unknown => (Ctl::state(t!("Chưa rõ"), "gray"), Some(look), note),
            AiLogin::Missing => {
                (Ctl::state(t!("Chưa cài"), "gray"), Some(look), t!("Cài {} vào máy này rồi bấm Xem lại", tool(kind)))
            }
        };
        // Android chỉ xem, vì đăng nhập phải làm trên PC.
        let action = action.filter(|_| !self.touch);
        Line::new(name, [Some(state), action].into_iter().flatten().collect::<Vec<_>>()).note(note)
    }

    fn sign_in(self, kind: AiTool) {
        if self.st.login.get_untracked().is_some() {
            return;
        }
        self.st.login.set(Some(kind));
        spawn_local(async move {
            let done = api::ai_login(kind).await;
            self.st.login.set(None);
            match done {
                Ok(login) => {
                    self.st.ai.update(|ai| match kind {
                        AiTool::Codex => ai.codex = login,
                        AiTool::Claude => ai.claude = login,
                    });
                    if login == AiLogin::In {
                        self.app.say(t!("Đã đăng nhập {}", name(kind.into())));
                    }
                }
                Err(e) => self.app.say(e.0),
            }
        });
    }

    fn pack_line(self) -> Line {
        let pack = self.st.pack.get();
        let hear = t!(HEAR);
        let (note, controls) = match self.app.voice.get() {
            Some(part) => {
                let stop = Ctl::button(t!("Dừng"), "soft", "", move |_: ev::MouseEvent| {
                    spawn_local(async move {
                        let _ = api::voice_stop().await;
                    });
                });
                let done = f64::from(part);
                (t!("Khoảng 466 MB. {hear}", hear), vec![Ctl::meter(t!("Đang tải gói nghe"), done, "sky"), Ctl::text(format!("{part}%")), stop])
            }
            None if pack.ready => {
                let more = Ctl::more(t!("Tùy chọn gói nghe"), move |e: ev::MouseEvent| {
                    self.menu(self.near(&e), t!("Gói nghe"), || {
                        vec![MenuItem::new(t!("Xóa khỏi máy"), "trash-2", move |_| self.drop_pack()).danger()]
                    });
                });
                (hear.to_owned(), vec![Ctl::state(t!("Đã có trên máy"), "mint"), more])
            }
            None => {
                let (label, note) = match pack.part {
                    Some(p) => (t!("Tải tiếp"), t!("Đã tải {p}% của khoảng 466 MB. {hear}", p, hear)),
                    None => (t!("Tải về"), t!("Khoảng 466 MB. {hear}", hear)),
                };
                (note, vec![Ctl::button(label, "primary", "download", move |_: ev::MouseEvent| self.get_pack())])
            }
        };
        Line::new(t!("Gói nghe tiếng Việt"), controls).note(note)
    }

    fn get_pack(self) {
        spawn_local(async move {
            if let Err(e) = api::voice_get().await {
                self.app.say(e.0);
                return;
            }
            // Người dùng bấm Dừng cũng về tới đây, nên hỏi lại phần nền thay vì đoán là đã xong.
            if let Ok(pack) = api::voice_pack().await {
                self.st.pack.set(pack);
                if pack.ready {
                    self.app.say(t!("Gói nghe tiếng Việt đã sẵn sàng"));
                }
            }
        });
    }

    fn drop_pack(self) {
        self.run(api::voice_remove(), move |()| {
            self.st.pack.set(VoicePack::default());
            self.app.say(t!("Đã xóa gói nghe"));
        });
    }

    fn mic_line(self) -> Line {
        let own = if self.touch { t!("Theo {}", kit::screen::handheld()) } else { t!("Theo Windows").into() };
        let mic = self.app.local.with(|l| l.mic.clone());
        let mics = self.st.mics.get();
        // Micro đã chọn mà đang rút ra thì app dùng micro của máy, nên chữ trên nút cũng nói vậy.
        let label = mics.iter().find(|(id, _)| *id == mic).map_or_else(|| own.clone(), |(_, name)| name.clone());
        let missing = !mics.iter().any(|(id, _)| *id == mic);
        let open = move |e: ev::MouseEvent| {
            let item = |id: String, name: String, on: bool| MenuItem::new(name, "", self.on_local(move |l| l.mic = id.clone())).on(on);
            self.choose(&e, t!("Micro"), || {
                let first = item(String::new(), own.clone(), missing);
                let rest = mics.iter().map(|(id, name)| item(id.clone(), name.clone(), *id == mic));
                std::iter::once(first).chain(rest).collect()
            });
        };
        Line::new(t!("Micro"), [Ctl { kind: "pick", what: t!("Micro").into(), label, press: open.into(), ..Ctl::default() }])
    }
}
