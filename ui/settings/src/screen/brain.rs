//! Trang AI và giọng nói.
//!
//! Với Codex và Claude Code, app không giữ khóa nào: nút đăng nhập mở công cụ của hãng, người dùng tự đăng nhập ở đó.
//! AI và nghe qua API nằm ở `remote.rs`, MCP nằm ở `links.rs`.
//!
//! Trên Android, AI chỉ có đường API: Codex, Claude Code và cửa MCP đều cần máy tính, nên không hiện ra ở đó. Gói nghe thì
//! máy nào cũng có.

use super::ui::{Card, Ui};
use crate::prelude::*;
use blitz_core::fmt::bytes;
use blitz_core::tongue::weight;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;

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
    pub fn load_ai(self) {
        if !bridge::is_native() {
            return;
        }
        self.check_ai();
        if !self.touch {
            self.load_door();
        }
        spawn_local(async move {
            self.load_pack().await;
            if let Some(mics) = microphones().await {
                self.st.mics.set(mics);
            }
        });
    }

    /// Hỏi máy đang có gì cho những tiếng đã chọn.
    pub async fn load_pack(self) {
        let tongues = self.app.local.with_untracked(|l| l.tongues.clone());
        if let Ok(pack) = api::voice_pack(&tongues).await {
            // Người dùng vừa đổi tiếng thì câu trả lời này cũ rồi.
            if self.app.local.with_untracked(|l| l.tongues == tongues) {
                self.st.pack.set(pack);
            }
        }
    }

    /// Còn phải tải bao nhiêu byte. Chưa hỏi được máy thì kể cả gói.
    pub fn pack_left(self) -> u64 {
        self.st.pack.with(|p| match p.left {
            0 if !p.full => self.app.local.with(|l| weight(&l.tongues)),
            left => left,
        })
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
        let mut rows = if self.touch { vec![] } else { self.tool_lines(&ai) };
        rows.extend(self.api_lines(&ai));
        let open = self.st.panel.get().filter(|_| !self.phone);
        let brain = Card { panel: open.filter(|p| matches!(p, Panel::Api | Panel::Model)), ..Card::new("AI", rows) };
        let mut voice = self.ear_lines();
        voice.extend([self.tongue_line(), self.pack_line(), self.mic_line()]);
        let voice = Card { panel: open.filter(|p| matches!(p, Panel::Ear | Panel::Tongues)), ..Card::new(t!("Giọng nói"), voice) };
        let mut cards = vec![brain, voice];
        if !self.touch {
            cards.push(self.link_card(open));
        }
        cards
    }

    /// Chọn AI nào, và hai công cụ của gói tháng.
    fn tool_lines(self, ai: &AiState) -> Vec<Line> {
        let now = self.app.local.with(|l| l.ai);
        let choice = |kind: AiKind| {
            let login = of(ai, kind);
            Choice { label: name(kind).into(), on: now == kind, press: On::from(move |_| self.choose_ai(kind, login)) }
        };
        let items = [AiKind::Codex, AiKind::Claude, AiKind::Api].map(choice).into();
        let which = Ctl { kind: "seg", what: t!("Dùng AI nào").into(), items, ..Ctl::default() };
        let tools = [AiTool::Codex, AiTool::Claude].map(|kind| self.tool_line(kind, of(ai, kind.into())));
        let note = match now {
            AiKind::Api => t!("App gọi thẳng bằng khóa của bạn. Model nào tính tiền thì dòng dưới ghi rõ"),
            _ => t!("App dùng gói tháng bạn đang có, không tính thêm tiền"),
        };
        std::iter::once(Line::new(t!("Dùng AI nào"), [which]).note(note)).chain(tools).collect()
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
        } else {
            self.app.say(t!("Đăng nhập {} trước rồi chọn nhé", name(kind)));
        }
    }

    fn tool_line(self, kind: AiTool, login: AiLogin) -> Line {
        let name = name(kind.into());
        let note = t!("Qua {} trên máy này", tool(kind));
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
        let hear = t!("Nghe ngay trên máy, miễn phí và không cần mạng");
        let more = || {
            Ctl::more(t!("Tùy chọn gói nghe"), move |e: ev::MouseEvent| {
                self.menu(self.near(&e), t!("Gói nghe"), || {
                    vec![MenuItem::new(t!("Xóa khỏi máy"), "trash-2", move |_| self.drop_pack()).danger()]
                });
            })
        };
        let (note, controls) = match self.app.voice.get() {
            Some(part) => {
                let stop = Ctl::button(t!("Dừng"), "soft", "", move |_: ev::MouseEvent| {
                    spawn_local(async move {
                        let _ = api::voice_stop().await;
                    });
                });
                let done = f64::from(part);
                (hear.to_owned(), vec![Ctl::meter(t!("Đang tải gói nghe"), done, "sky"), Ctl::text(format!("{part}%")), stop])
            }
            None if pack.full => (hear.to_owned(), vec![Ctl::state(t!("Đã có trên máy"), "mint"), more()]),
            None => {
                let label = if pack.ready {
                    t!("Tải thêm")
                } else if pack.part.is_some() {
                    t!("Tải tiếp")
                } else {
                    t!("Tải về")
                };
                let get = Ctl::button(label, "primary", "download", move |_: ev::MouseEvent| self.get_pack());
                let size = bytes(self.pack_left());
                (t!("Cần tải {size}. {hear}", size, hear), std::iter::once(get).chain(pack.ready.then(more)).collect())
            }
        };
        Line::new(t!("Gói nghe"), controls).note(note)
    }

    pub fn get_pack(self) {
        let tongues = self.app.local.with_untracked(|l| l.tongues.clone());
        spawn_local(async move {
            if let Err(e) = api::voice_get(&tongues).await {
                self.app.say(e.0);
                return;
            }
            // Người dùng bấm Dừng cũng về tới đây, nên hỏi lại phần nền thay vì đoán là đã xong.
            self.load_pack().await;
            if self.st.pack.with_untracked(|p| p.full) {
                self.app.say(t!("Gói nghe đã sẵn sàng"));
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
        let own = if self.touch { t!("Theo {}", kit::screen::handheld()) } else if bridge::is_mac() || bridge::is_linux() { t!("Theo máy").into() } else { t!("Theo Windows").into() };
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
