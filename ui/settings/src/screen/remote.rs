//! AI và nghe giọng nói qua API: khóa, model, giá, và số tiền đã trả.
//!
//! Khóa đi thẳng từ ô nhập tới nơi cất khóa của máy (`shell/src/vault.rs`), trạng thái của màn không giữ nó. Model tính tiền thì ở đâu hiện
//! ra cũng phải nói rõ là tính tiền.

use super::panels::PanelBox;
use super::ui::Ui;
use crate::join::Field;
use crate::prelude::*;
use blitz_core::fmt::{dollars, fold};
use blitz_core::wire::{is_near, is_openrouter, origin, tidy_base};

/// OpenRouter có hàng trăm model, nên danh sách chỉ hiện chừng này; gõ để tìm tiếp.
const SHOWN: usize = 60;

/// "$0,027". Giá của API nhỏ nên giữ tới bốn số lẻ.
fn price(p: Price) -> String {
    match p {
        Price::Unknown => t!("Chưa rõ giá, có thể mất tiền").into(),
        Price::Free => t!("Miễn phí").into(),
        Price::Tokens(out, back) => t!("{} cho 1 triệu token gửi đi, {} cho 1 triệu token trả lời", dollars(out), dollars(back)),
        Price::Hour(h) => t!("{} cho một giờ nói", dollars(h)),
    }
}

fn tag(p: Price) -> Ctl {
    match p {
        Price::Unknown => Ctl::state(t!("Chưa rõ giá"), "yellow"),
        Price::Free => Ctl::state(t!("Miễn phí"), "mint"),
        _ => Ctl::state(t!("Tính tiền"), "coral"),
    }
}

/// Model khớp mọi chữ đang tìm. Không có cái nào thì chữ vừa gõ được coi là tên model, vì có máy chủ không kể hết.
fn found(all: &[AiModel], typed: &str) -> Vec<AiModel> {
    let want = fold(typed);
    let fits = |m: &&AiModel| {
        let text = fold(&format!("{} {}", m.name, m.id));
        want.split_whitespace().all(|w| text.contains(w))
    };
    let got: Vec<AiModel> = all.iter().filter(fits).take(SHOWN).cloned().collect();
    let own = typed.trim();
    if got.is_empty() && !own.is_empty() { vec![AiModel { id: own.into(), name: own.into(), price: Price::Unknown }] } else { got }
}

impl Ui {
    fn opens(self, panel: Panel) -> On {
        On::from(move |_| self.st.panel.set(Some(panel)))
    }

    /// Dòng khóa API, model trả lời và số tiền tháng này.
    pub fn api_lines(self, ai: &AiState) -> Vec<Line> {
        let set = self.app.local.with(|l| l.api.clone());
        let name = set.name();
        let (state, act) = match ai.api {
            AiLogin::In if is_near(&set.base) => (Ctl::state(t!("Chạy trên máy này"), "mint"), t!("Đổi")),
            AiLogin::In => (Ctl::state(t!("Khóa dùng được"), "mint"), t!("Đổi")),
            AiLogin::Missing => (Ctl::state(t!("Chưa có khóa"), "gray"), t!("Thêm khóa")),
            AiLogin::Out => (Ctl::state(t!("Khóa không đúng"), "coral"), t!("Thay khóa")),
            _ if self.st.ai_busy.get() => (Ctl::state(t!("Đang xem"), "gray"), t!("Đổi")),
            _ => (Ctl::state(t!("Chưa rõ"), "gray"), t!("Đổi")),
        };
        let key = Line::new("API", [state, Ctl::button(act, "soft", "", self.opens(Panel::Api))]);
        let note = if self.touch { t!("Zét trả lời qua {name}, bằng khóa của bạn", name) } else { t!("Qua {name}, dùng được cả khi không có Codex hay Claude Code", name) };
        let mut rows = vec![key.note(note)];
        if ai.api != AiLogin::Missing {
            rows.push(self.model_line(t!("Model trả lời"), &set.model, Panel::Model));
        }
        let Spent { dollars: paid, heard, .. } = ai.spent;
        if paid > 0.0 || heard > 0.0 {
            let minutes = (heard / 60.0).ceil();
            let note = if heard > 0.0 { t!("Theo số {name} báo lại, trong đó có {minutes} phút nói", name, minutes) } else { t!("Theo số {name} báo lại", name) };
            rows.push(Line::new(t!("Đã trả cho API tháng này"), [Ctl::text(dollars(paid))]).note(note));
        }
        rows
    }

    fn model_line(self, what: &'static str, m: &AiModel, panel: Panel) -> Line {
        if m.id.is_empty() {
            return Line::new(what, [Ctl::button(t!("Chọn model"), "soft", "", self.opens(panel))]).note(t!("Chưa chọn model nào"));
        }
        let note = if m.price == Price::Free { m.name.clone() } else { format!("{}. {}", m.name, price(m.price)) };
        Line::new(what, [tag(m.price), Ctl::button(t!("Đổi"), "soft", "", self.opens(panel))]).note(note)
    }

    /// Nghe bằng gói trên máy hay qua API, và model đang nghe. Android không có gói nghe nên chỉ còn bật hay tắt, và model
    /// luôn hiện để người dùng thấy giá trước khi bật.
    pub fn ear_lines(self) -> Vec<Line> {
        let set = self.app.local.with(|l| l.api.clone());
        if self.touch {
            let (what, name, far) = (t!("Nghe qua API"), set.name(), !set.hears);
            let switch = Ctl::switch(what, set.hears, move |_: ev::MouseEvent| self.hear_by(far));
            let note = t!("Bật thì nút micro nghe được bạn nói. Tiếng nói được gửi tới {name} để đổi thành chữ, cần mạng và thường tính tiền. Chữ hiện dần nên một câu được gửi vài lần", name);
            return vec![Line::new(what, [switch]).note(note), self.model_line(t!("Model nghe"), &set.ear, Panel::Ear)];
        }
        let item = |label: &str, far: bool| Choice { label: label.into(), on: set.hears == far, press: On::from(move |_| self.hear_by(far)) };
        let items = vec![item(t!("Gói trên máy"), false), item(t!("Qua API"), true)];
        let which = Ctl { kind: "seg", what: t!("Nghe bằng gì").into(), items, ..Ctl::default() };
        let name = set.name();
        let note = match set.hears {
            false => t!("Tiếng nói không rời khỏi máy. Nghe qua API thì đúng hơn, nhưng cần mạng và thường tính tiền").into(),
            true => t!("Tiếng nói được gửi tới {name} để đổi thành chữ. Chữ hiện dần nên một câu được gửi, và tính tiền, vài lần. Mất mạng thì app dùng gói trên máy, nếu có", name),
        };
        let mut rows = vec![Line::new(t!("Nghe bằng gì"), [which]).note(note)];
        if set.hears {
            rows.push(self.model_line(t!("Model nghe"), &set.ear, Panel::Ear));
        }
        rows
    }

    fn hear_by(self, far: bool) {
        if far && self.needs_key() {
            return;
        }
        self.app.set_local(|l| l.api.hears = far);
        if far && self.app.local.with_untracked(|l| l.api.ear.id.is_empty()) {
            self.st.panel.set(Some(Panel::Ear));
        }
    }

    /// Chưa có khóa dùng được thì mở ô nhập khóa.
    pub fn needs_key(self) -> bool {
        let none = matches!(self.st.ai.with_untracked(|ai| ai.api), AiLogin::Missing | AiLogin::Out);
        if none {
            self.st.panel.set(Some(Panel::Api));
            self.app.say(t!("Bạn thêm khóa API trước nhé"));
        }
        none
    }

    /// Lưu địa chỉ và khóa. Không gõ khóa thì dùng khóa đã cất cho địa chỉ đó, nếu có.
    fn save_key(self, typed: &str, key: String) {
        let base = tidy_base(typed);
        if origin(&base).is_none() {
            self.app.say(t!("Địa chỉ cần bắt đầu bằng https://. Chỉ địa chỉ ngay trên máy này mới dùng http:// được."));
            return;
        }
        if key.trim().is_empty() {
            self.use_base(base);
            self.st.panel.set(None);
            self.check_ai();
            return;
        }
        let ask = async move { api::api_key(&base, &key).await.map(|login| (base, login)) };
        self.run(ask, move |(base, login)| {
            self.use_base(base);
            self.st.ai.update(|ai| ai.api = login);
            let (name, blank) = self.app.local.with_untracked(|l| (l.api.name(), l.api.model.id.is_empty()));
            if login == AiLogin::Out {
                self.app.say(t!("{name} không nhận khóa này. Bạn chép lại rồi dán lần nữa nhé", name));
                return;
            }
            self.st.panel.set(blank.then_some(Panel::Model));
            if login != AiLogin::In {
                self.app.say(t!("Đã cất khóa, nhưng chưa hỏi được {name} xem khóa có đúng không", name));
            } else if self.app.local.with_untracked(|l| l.ai == AiKind::Api) {
                self.app.say(t!("Đã nối với {name}", name));
            } else {
                self.app.say_button(t!("Đã nối với {name}", name), t!("Dùng API luôn"), move |()| self.app.set_local(|l| l.ai = AiKind::Api));
            }
        });
    }

    /// Sang máy chủ khác thì model và cách nghe về như lúc đầu của máy chủ đó, vì tên model mỗi nơi một khác.
    fn use_base(self, base: String) {
        self.app.set_local(|l| {
            if l.api.base != base {
                l.api = ApiSet::at(&base);
            }
        });
    }

    fn forget_key(self) {
        let base = self.app.local.with_untracked(|l| l.api.base.clone());
        self.run(async move { api::api_key(&base, "").await }, move |login| {
            self.st.ai.update(|ai| ai.api = login);
            self.st.panel.set(None);
            self.app.say(t!("Đã xóa khóa khỏi máy này"));
        });
    }

    fn use_model(self, m: AiModel, ear: bool) {
        self.st.panel.set(None);
        let (name, cost) = (m.name.clone(), price(m.price));
        self.app.say(if m.price == Price::Free { t!("Đã chọn {name}, miễn phí", name) } else { t!("Đã chọn {name}. {cost}", name, cost) });
        self.app.set_local(|l| if ear { l.api.ear = m } else { l.api.model = m });
    }
}

/// Tên hiện phía trên một ô nhập.
#[component]
pub fn Named(label: &'static str, children: Children) -> impl IntoView {
    view! {
        <div style="margin-top: 12px">
            <div aria-hidden="true" style="margin: 0 0 6px; font: 800 14px/1.3 Nunito, sans-serif; color: var(--ink-2)">{label}</div>
            {children()}
        </div>
    }
}

#[component]
pub fn ApiPanel(u: Ui) -> impl IntoView {
    let base = RwSignal::new(u.app.local.with_untracked(|l| l.api.base.clone()));
    let key = RwSignal::new(String::new());
    let busy = u.st.busy;
    let has_key = calc(move || !matches!(u.st.ai.with(|ai| ai.api), AiLogin::Missing) && !is_near(&u.app.local.with(|l| l.api.base.clone())));
    let save = move || {
        if !busy.get_untracked() {
            u.save_key(&base.get_untracked(), key.get_untracked());
        }
    };
    let act = calc(move || if busy.get() { t!("Đang thử") } else { t!("Lưu khóa") }.to_owned());
    view! {
        <PanelBox u=u panel=Panel::Api>
            <p style="margin: 0; font: 700 15px/1.5 Nunito, sans-serif; color: var(--ink-2); text-wrap: pretty">
                {if u.touch {
                    t!("Khóa OpenRouter lấy ở openrouter.ai, mục Keys. Nơi khác có API kiểu OpenAI thì dán địa chỉ của nó vào ô đầu.")
                } else {
                    t!("Khóa OpenRouter lấy ở openrouter.ai, mục Keys. Nơi khác có API kiểu OpenAI, kể cả máy chủ chạy ngay trên máy này, thì dán địa chỉ của nó vào ô đầu.")
                }}
            </p>
            <Named label=t!("Địa chỉ API")>
                <Field label=t!("Địa chỉ API") hint=ApiSet::OPENROUTER value=base on_enter=move |()| save() />
            </Named>
            <Named label=t!("Khóa API")>
                <Field label=t!("Khóa API") hint=t!("Để trống nếu khóa đã lưu trên máy này") value=key most=1000 secret=true on_enter=move |()| save() />
            </Named>
            <p style="margin: 10px 0 0; font: 700 14px/1.5 Nunito, sans-serif; color: var(--ink-mid); text-wrap: pretty">
                {if u.touch {
                    t!("Khóa được mã hóa bằng Android Keystore, không vào bản sao lưu và không sang máy khác.")
                } else if bridge::is_mac() || bridge::is_linux() {
                    t!("Khóa nằm trong kho mật khẩu của máy, không vào bản sao lưu và không sang máy khác.")
                } else {
                    t!("Khóa nằm trong kho mật khẩu của Windows, không vào bản sao lưu và không sang máy khác.")
                }}
            </p>
            <div style="margin-top: 14px; display: flex; flex-wrap: wrap; justify-content: flex-end; gap: 10px">
                <Show when=yes!(has_key)>
                    <Button label=t!("Xóa khóa") kind="plain" on_press=On::from(move |_| u.forget_key()) />
                </Show>
                <Button label=t!("Thôi" @ "nút") kind="soft" on_press=On::from(move |_| u.st.panel.set(None)) />
                <Button label=act kind="primary" on_press=On::from(move |_| save()) />
            </div>
        </PanelBox>
    }
}

/// Chọn model trả lời, hoặc model nghe khi `ear`.
#[component]
pub fn ModelPanel(u: Ui, ear: bool) -> impl IntoView {
    let set = u.app.local.with_untracked(|l| l.api.clone());
    let now = if ear { set.ear.id.clone() } else { set.model.id.clone() };
    let (all, trouble, busy) = (RwSignal::new(Vec::<AiModel>::new()), RwSignal::new(String::new()), RwSignal::new(true));
    if ear && is_openrouter(&set.base) {
        // Danh sách chung của OpenRouter không kể model nghe, nên đưa ra những cái đã đo với tiếng Việt.
        all.set(AiModel::ears());
        busy.set(false);
    } else {
        spawn_local(async move {
            let got = api::api_models(&set.base).await;
            // Bảng có thể đã đóng trong lúc chờ.
            if busy.try_get_untracked().is_none() {
                return;
            }
            busy.set(false);
            match got {
                Ok(list) => all.set(list),
                Err(e) => trouble.set(e.0),
            }
        });
    }
    let typed = RwSignal::new(String::new());
    let list = Memo::new(move |_| all.with(|all| typed.with(|typed| found(all, typed))));
    let more = calc(move || list.with(Vec::len) == SHOWN);
    let first = move || {
        if let Some(m) = list.with_untracked(|l| l.first().cloned()) {
            u.use_model(m, ear);
        }
    };
    let now = StoredValue::new(now);
    view! {
        <PanelBox u=u panel=if ear { Panel::Ear } else { Panel::Model }>
            <Field label=t!("Tìm model") hint=t!("Gõ để tìm, hoặc dán đúng tên model") value=typed on_enter=move |()| first() />
            <p aria-live="polite" style="margin: 8px 4px 0; font: 700 14px/1.4 Nunito, sans-serif; color: var(--ink-mid)">
                {move || if busy.get() { t!("Đang hỏi danh sách model").to_owned() } else { trouble.get() }}
            </p>
            <div data-scroll role="radiogroup" aria-label=t!("Chọn model") style="margin: 6px 0 14px; max-height: 300px; overflow: auto; scrollbar-width: thin; scrollbar-color: var(--line-2) transparent; display: flex; flex-direction: column; gap: 2px">
                <Each list=list key=|_, m: &AiModel| m.id.clone() let:m>
                    {let on = calc(move || m.with(|m| now.with_value(|now| m.id == *now)));
                    let free = calc(move || m.with(|m| m.price == Price::Free));
                    let cost = calc(move || m.with(|m| price(m.price)));
                    let back = calc(move || if on.get() { "var(--pick)" } else { "transparent" });
                    let ink = calc(move || if free.get() { "var(--green)" } else { "var(--ink-mid)" });
                    view! {
                        <button type="button" role="radio" aria-checked=at!(on) on:click=move |_| u.use_model(m.get_untracked(), ear) style=css!("width: 100%; min-height: 52px; padding: 7px 12px; border: 0; border-radius: 14px; background: {}; color: var(--ink); text-align: left; cursor: pointer", back)>
                            <span style="display: block; font: 800 15px/1.3 Nunito, sans-serif; overflow-wrap: anywhere">
                                <span>{txt!(m.name)}</span>
                            </span>
                            <span style=css!("display: block; margin-top: 1px; font: 700 13px/1.35 Nunito, sans-serif; color: {}", ink)>
                                <span>{txt!(cost)}</span>
                            </span>
                        </button>
                    }}
                </Each>
                <Show when=yes!(more)>
                    <p style="margin: 6px 12px; font: 700 14px/1.4 Nunito, sans-serif; color: var(--ink-mid)">{t!("Còn nữa. Gõ tên để thấy model khác")}</p>
                </Show>
            </div>
            <div style="display: flex; justify-content: flex-end; gap: 10px">
                <Button label=t!("Thôi" @ "nút") kind="soft" on_press=On::from(move |_| u.st.panel.set(None)) />
            </div>
        </PanelBox>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_prices_keep_their_digits() {
        assert_eq!(price(Price::Hour(0.012)), "$0,012 cho một giờ nói");
    }

    #[test]
    fn a_model_is_found_by_any_of_its_words() {
        let all = AiModel::ears();
        assert_eq!(found(&all, "").len(), all.len());
        assert_eq!(found(&all, "1.7b qwen").iter().map(|m| m.id.as_str()).collect::<Vec<_>>(), ["qwen/qwen3-asr-1.7b"]);
    }

    #[test]
    fn an_unlisted_model_can_be_typed_and_never_counts_as_free() {
        let got = found(&AiModel::ears(), " ai-cua-toi/v1 ");
        assert_eq!((got[0].id.as_str(), got[0].price), ("ai-cua-toi/v1", Price::Unknown));
    }
}
