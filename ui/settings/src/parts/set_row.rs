//! Từ SetRow.dc.html của bản vẽ.
use crate::prelude::*;

/// Một dòng cài đặt: tên, lời giải thích và các ô điều khiển.
#[derive(Clone, PartialEq, serde::Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Line {
    pub title: String,
    pub note: String,
    pub icon: String,
    #[serde(deserialize_with = "word")]
    pub hue: Word,
    /// Có đường kẻ phía trên.
    pub line: bool,
    pub controls: Vec<Ctl>,
    /// Bấm chuột phải, hoặc nhấn giữ trên điện thoại.
    #[serde(skip)]
    pub on_menu: On,
}

impl Default for Line {
    fn default() -> Line {
        Line { title: String::new(), note: String::new(), icon: String::new(), hue: "sky", line: false, controls: Vec::new(), on_menu: On::default() }
    }
}

impl Line {
    pub fn new(title: impl Into<String>, controls: impl Into<Vec<Ctl>>) -> Line {
        Line { title: title.into(), controls: controls.into(), ..Line::default() }
    }

    pub fn note(self, note: impl Into<String>) -> Line {
        Line { note: note.into(), ..self }
    }

    pub fn icon(self, icon: impl Into<String>, hue: &'static str) -> Line {
        Line { icon: icon.into(), hue, ..self }
    }
}

/// Ô điều khiển nằm dưới chữ, và phần nó được chiếm trên dòng.
#[derive(Clone)]
struct Under {
    it: Ctl,
    look: &'static str,
}

impl Under {
    fn new(it: Ctl) -> Under {
        let look = match it.kind {
            "seg" => "flex: 1 1 auto; min-width: 0",
            "meter" => "flex: 1 1 110px; min-width: 0",
            _ => "flex: none",
        };
        Under { it, look }
    }
}

#[component]
pub fn SetRow(
    #[prop(into)] row: Signal<Line>,
    #[prop(into, optional)] phone: Signal<bool>,
) -> impl IntoView {
    let (title, note, icon, hue) = (sig!(row.title), sig!(row.note), sig!(row.icon), sig!(row.hue));
    let has_icon = calc(move || !icon.with(String::is_empty));
    let has_note = calc(move || !note.with(String::is_empty));
    let rule = calc(move || if row.with(|r| r.line) { "2px solid var(--line)" } else { "0" });
    let desk = calc(move || !phone.get());
    let list = sig!(row.controls);
    // Trên điện thoại, công tắc và nút "…" ở bên phải; những ô còn lại xuống dòng khi chữ không đủ chỗ.
    let aside = calc(move || list.get().into_iter().filter(Ctl::is_small).collect::<Vec<_>>());
    let under = calc(move || list.get().into_iter().filter(|c| !c.is_small()).map(Under::new).collect::<Vec<_>>());
    let has_under = calc(move || !under.get().is_empty());
    let need = calc(move || {
        let wide = |s: &String, px: f64| s.encode_utf16().count() as f64 * px;
        let note = note.with(|n| wide(n, 7.2)).min(if has_icon.get() { 130.0 } else { 190.0 });
        title.with(|t| wide(t, 8.4)).max(note).round()
    });
    let room = calc(move || if list.with(|l| l.iter().any(|c| c.kind == "meter")) { "100%" } else { "auto" });
    // Phía dưới có nút thì ô bên phải lên ngang với tên. Chỉ có chữ trạng thái thì cả dòng vẫn thẳng hàng.
    let tall = calc(move || under.with(|u| u.iter().any(|u| !matches!(u.it.kind, "state" | "text"))));
    let lift = calc(move || if tall.get() { "align-self: flex-start; margin-top: -6px" } else { "" });
    let menu = move |e: ev::MouseEvent| {
        let open = row.with_untracked(|r| r.on_menu);
        if open.is_set() {
            e.prevent_default();
            open.call(e);
        }
    };
    view! {
        <div>
            <Show when=yes!(phone)>
                <div data-row=at!(title) on:contextmenu=menu style=css!("width: 100%; min-height: 66px; box-sizing: border-box; padding: 11px 0; border-top: {}; display: flex; align-items: center; gap: 12px", rule)>
                    <Show when=yes!(has_icon)>
                        <span data-hue=at!(hue) style="flex: none; width: 44px; height: 44px; box-sizing: border-box; background: var(--tint); border: 2px solid var(--light); border-bottom: 4px solid var(--light); border-radius: 14px; display: flex; align-items: center; justify-content: center">
                            <Icon icon=icon size=24.0 fill="var(--fill)" stroke="var(--tink)" w=2.0 />
                        </span>
                    </Show>
                    <div style="flex: 1; min-width: 0; display: flex; flex-wrap: wrap; align-items: center; gap: 9px 12px">
                        <div style=css!("flex: 999 1 {}px; min-width: 0", need)>
                            <div style="font: 800 16px/1.3 Nunito, sans-serif; color: var(--ink); text-wrap: pretty">
                                <span>{txt!(title)}</span>
                            </div>
                            <Show when=yes!(has_note)>
                                <div style="margin-top: 2px; font: 700 14px/1.4 Nunito, sans-serif; color: var(--ink-mid); text-wrap: pretty">
                                    <span>{txt!(note)}</span>
                                </div>
                            </Show>
                        </div>
                        <Show when=yes!(has_under)>
                            <div style=css!("flex: 1 0 {}; max-width: 100%; display: flex; align-items: center; gap: 10px", room)>
                                <Each list=under key=|i, _| i let:c>
                                    <div style=at!(c.look)>
                                        <SetControl it=sig!(c.it) phone=phone />
                                    </div>
                                </Each>
                            </div>
                        </Show>
                    </div>
                    <Each list=aside key=|i, _| i let:c>
                        <div style=css!("flex: none; {}", lift)>
                            <SetControl it=c phone=phone />
                        </div>
                    </Each>
                </div>
            </Show>
            <Show when=yes!(desk)>
                <div data-row=at!(title) on:contextmenu=menu style=css!("width: 100%; min-height: 70px; box-sizing: border-box; padding: 10px 0; border-top: {}; display: flex; align-items: center; gap: 14px", rule)>
                    <Show when=yes!(has_icon)>
                        <span data-hue=at!(hue) style="flex: none; width: 44px; height: 44px; box-sizing: border-box; background: var(--tint); border: 2px solid var(--light); border-bottom: 4px solid var(--light); border-radius: 14px; display: flex; align-items: center; justify-content: center">
                            <Icon icon=icon size=24.0 fill="var(--fill)" stroke="var(--tink)" w=2.0 />
                        </span>
                    </Show>
                    <div style="flex: 1; min-width: 0">
                        <div style="font: 800 16px/1.3 Nunito, sans-serif; color: var(--ink); text-wrap: pretty">
                            <span>{txt!(title)}</span>
                        </div>
                        <Show when=yes!(has_note)>
                            <div style="margin-top: 2px; font: 700 14px/1.4 Nunito, sans-serif; color: var(--ink-mid); text-wrap: pretty">
                                <span>{txt!(note)}</span>
                            </div>
                        </Show>
                    </div>
                    <div style="flex: none; display: flex; align-items: center; gap: 10px">
                        <Each list=list key=|i, _| i let:c>
                            <SetControl it=c />
                        </Each>
                    </div>
                </div>
            </Show>
        </div>
    }
}
