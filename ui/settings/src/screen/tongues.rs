//! Những tiếng mà gói nghe trên máy hiểu: dòng "Tiếng bạn nói" và bảng chọn. Mỗi tiếng là một model tải riêng, xem
//! `blitz_core::tongue`. Chỉ có trong code, chưa có trên bản vẽ.

use super::panels::PanelBox;
use super::ui::Ui;
use crate::join::Field;
use crate::prelude::*;
use blitz_core::fmt::{bytes, fold};
use blitz_core::lang::english;
use blitz_core::tongue::{self, Tongue};

/// Tiếng đã chọn đứng đầu, rồi tới tiếng của giao diện, rồi theo bảng chữ cái.
fn sorted(chosen: &[String], home: &str) -> Vec<Tongue> {
    let mut all: Vec<Tongue> = tongue::all().collect();
    let on = |t: &Tongue| chosen.iter().any(|c| c == t.code);
    all.sort_by_cached_key(|t| (!on(t), t.code != home, fold(t!(t.name))));
    all
}

/// Tiếng có tên khớp mọi chữ đang tìm.
fn found(all: &[Tongue], typed: &str) -> Vec<Tongue> {
    let want = fold(typed);
    all.iter().filter(|t| want.split_whitespace().all(|w| fold(t!(t.name)).contains(w))).copied().collect()
}

/// Danh sách sau khi bấm vào một tiếng. `None` là không bỏ được, vì phải còn ít nhất một tiếng.
fn toggled(chosen: &[String], code: &str) -> Option<Vec<String>> {
    let mut next = chosen.to_vec();
    match next.iter().position(|c| c == code) {
        Some(at) => {
            next.remove(at);
        }
        None => next.push(code.into()),
    }
    (!next.is_empty()).then_some(next)
}

impl Ui {
    pub fn tongue_line(self) -> Line {
        let names: Vec<_> = self.app.local.with(|l| l.tongues.iter().filter_map(|code| Some(t!(tongue::find(code)?.name))).collect());
        let open = move |_: ev::MouseEvent| self.st.panel.set(Some(Panel::Tongues));
        Line::new(t!("Tiếng bạn nói"), [Ctl::button(t!("Đổi"), "soft", "", open)]).note(names.join(", "))
    }

    fn toggle_tongue(self, code: &str) {
        match toggled(&self.app.local.with_untracked(|l| l.tongues.clone()), code) {
            Some(next) => {
                self.app.set_local(|l| l.tongues = next);
                spawn_local(async move {
                    self.load_pack().await;
                });
            }
            None => self.app.say(t!("Cần chọn ít nhất một tiếng")),
        }
    }
}

#[component]
pub fn TonguePanel(u: Ui) -> impl IntoView {
    // Xếp một lần lúc mở bảng, để dòng vừa bấm không nhảy đi chỗ khác.
    let home = if english() { "en" } else { "vi" };
    let all = StoredValue::new(u.app.local.with_untracked(|l| sorted(&l.tongues, home)));
    let typed = RwSignal::new(String::new());
    let list = Memo::new(move |_| all.with_value(|all| typed.with(|typed| found(all, typed))));
    let none = calc(move || list.with(Vec::is_empty));
    let left = calc(move || u.pack_left());
    let lacks = calc(move || left.get() > 0 && u.app.voice.get().is_none());
    let sum = calc(move || if lacks.get() { t!("Cần tải {}", bytes(left.get())) } else { String::new() });
    let close = On::from(move |_| u.st.panel.set(None));
    let get = On::from(move |_| {
        u.get_pack();
        u.st.panel.set(None);
    });
    view! {
        <PanelBox u=u panel=Panel::Tongues>
            <p style="margin: 0 0 12px; font: 700 15px/1.5 Nunito, sans-serif; color: var(--ink-2); text-wrap: pretty">
                {t!("Mỗi tiếng là một gói tải riêng. Chọn từ hai tiếng trở lên thì app tự nhận ra bạn đang nói tiếng nào, kể cả khi bạn pha hai tiếng trong một câu.")}
            </p>
            <Field label=t!("Tìm tiếng") hint=t!("Tìm tiếng") value=typed on_enter=On::default() />
            <div data-scroll role="group" aria-label=t!("Tiếng bạn nói") style="margin: 10px 0 14px; max-height: 300px; overflow: auto; scrollbar-width: thin; scrollbar-color: var(--line-2) transparent; display: flex; flex-direction: column; gap: 2px">
                <Each list=list key=|_, t: &Tongue| t.code let:t>
                    {let t = t.get_untracked();
                    let on = calc(move || u.app.local.with(|l| l.tongues.iter().any(|c| c == t.code)));
                    let here = calc(move || u.st.pack.with(|p| p.have.iter().any(|c| c == t.code)));
                    let note = calc(move || if here.get() { t!("Đã có trên máy").to_owned() } else { bytes(t.model.bytes) });
                    let rim = calc(move || if on.get() { "#1a3fa8" } else { "var(--line-2)" });
                    let fill = calc(move || if on.get() { "#2560f0" } else { "var(--paper)" });
                    view! {
                        <button type="button" role="checkbox" aria-checked=at!(on) on:click=move |_| u.toggle_tongue(t.code) style="width: 100%; min-height: 48px; padding: 6px 10px; border: 0; border-radius: 12px; background: transparent; color: var(--ink); display: flex; align-items: center; gap: 12px; text-align: left; cursor: pointer">
                            <span aria-hidden="true" style=css!("flex: none; width: 24px; height: 24px; box-sizing: border-box; border: 2px solid {}; border-bottom-width: 3px; border-radius: 8px; background: {}; display: flex; align-items: center; justify-content: center", rim, fill)>
                                <Show when=yes!(on)>
                                    <Icon icon="check" size=15.0 fill="none" stroke="#ffffff" w=4.0 />
                                </Show>
                            </span>
                            <span style="flex: 1; min-width: 0; font: 800 16px/1.3 Nunito, sans-serif">{t!(t.name)}</span>
                            <span style="flex: none; font: 700 14px/1.3 Nunito, sans-serif; color: var(--ink-mid)">
                                <span>{txt!(note)}</span>
                            </span>
                        </button>
                    }}
                </Each>
                <Show when=yes!(none)>
                    <p style="margin: 6px 10px; font: 700 15px/1.4 Nunito, sans-serif; color: var(--ink-mid)">{t!("Gói nghe chưa có tiếng này")}</p>
                </Show>
            </div>
            <div style="display: flex; flex-wrap: wrap; align-items: center; justify-content: flex-end; gap: 10px">
                <span aria-live="polite" style="flex: 1; min-width: 0; font: 700 15px/1.4 Nunito, sans-serif; color: var(--ink-2)">
                    <span>{txt!(sum)}</span>
                </span>
                <Button label=t!("Xong") kind=calc(move || if lacks.get() { "soft" } else { "primary" }) on_press=close />
                <Show when=yes!(lacks)>
                    <Button label=t!("Tải về") kind="primary" icon="download" on_press=get />
                </Show>
            </div>
        </PanelBox>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chosen_tongues_come_first_then_the_one_of_the_interface() {
        let codes: Vec<_> = sorted(&["en".into(), "ja".into()], "vi").iter().map(|t| t.code).collect();
        assert_eq!(codes[2], "vi");
        assert!(codes[..2].contains(&"en") && codes[..2].contains(&"ja"));
        assert_eq!(codes.len(), tongue::all().count());
    }

    #[test]
    fn a_tongue_is_found_without_its_accents() {
        let all: Vec<Tongue> = tongue::all().collect();
        assert_eq!(found(&all, "viet").iter().map(|t| t.code).collect::<Vec<_>>(), ["vi"]);
        assert!(found(&all, "tieng sao hoa").is_empty());
    }

    #[test]
    fn at_least_one_tongue_stays() {
        assert_eq!(toggled(&["en".into()], "vi"), Some(vec!["en".into(), "vi".into()]));
        assert_eq!(toggled(&["en".into(), "vi".into()], "en"), Some(vec!["vi".into()]));
        assert_eq!(toggled(&["en".into()], "en"), None);
    }
}
