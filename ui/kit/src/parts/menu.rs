//! Từ Menu.dc.html của bản vẽ.
use crate::prelude::*;
use crate::view::{Word, word};

#[component]
pub fn Menu(
    #[prop(into, default = t!("Tùy chọn").into())] label: Signal<String>,
    #[prop(into, optional)] items: Signal<Vec<MenuItem>>,
    /// Dòng thấp hơn, cho menu dùng chuột nằm ngoài desktop.
    #[prop(into, optional)]
    dense: Signal<bool>,
) -> impl IntoView {
    let tall = calc(move || if dense.get() { 34 } else { 42 });
    let rows = calc(move || items.get().into_iter().enumerate().map(|(i, m)| Row::new(i, m)).collect::<Vec<_>>());
    view! {
        <div>
            <div role="menu" aria-label=at!(label) style="width: 100%; box-sizing: border-box; background: var(--paper); border: 2px solid var(--line-2); border-bottom: 6px solid var(--line-2); border-radius: 20px; padding: 8px; display: flex; flex-direction: column">
                <Each list=rows key=|i, _| i let:m>
                    <Show when=yes!(m.it.head)>
                        <div style=css!("{}; font-size: 13px; font-weight: 800; color: var(--ink-3)", m.head_look)>
                            <span>{txt!(m.it.label)}</span>
                        </div>
                    </Show>
                    <Show when=yes!(m.it.colors)>
                        <div style="padding: 6px 10px 10px">
                            <div style="min-height: 32px; display: flex; align-items: center; gap: 10px; font: 800 15px/1.25 Nunito, sans-serif; color: var(--ink)">
                                <Icon icon="palette" size=20.0 fill="none" stroke="var(--ink)" w=2.4 />
                                <span>{txt!(m.it.label)}</span>
                            </div>
                            <div style="margin-top: 4px">
                                <ColorPick hue=sig!(m.it.now) on_pick=sig!(m.it.pick) />
                            </div>
                        </div>
                    </Show>
                    <Show when=yes!(m.item)>
                        <button type="button" role="menuitem" data-hue=at!(m.hue) on:click=fire!(m.it.press) style=css!("width: 100%; min-height: {}px; padding: {}px 10px; border: 0; border-radius: 12px; background: {}; display: flex; align-items: center; gap: 10px; color: {}; font: 800 15px/1.25 Nunito, sans-serif; text-align: left; cursor: pointer", tall, m.pad, m.bg, m.ink)>
                            <Show when=yes!(m.it.icon)>
                                <Icon icon=sig!(m.it.icon) size=20.0 fill=sig!(m.fill) stroke=sig!(m.ink) w=2.4 />
                            </Show>
                            <Show when=yes!(m.it.dot)>
                                <span aria-hidden="true" style="flex: none; width: 15px; height: 15px; box-sizing: border-box; border-radius: 5px; background: var(--face); border-bottom: 3px solid var(--edge)" />
                            </Show>
                            <span style="flex: 1; min-width: 0">
                                <span>{txt!(m.it.label)}</span>
                                <Show when=yes!(m.it.sub)>
                                    <span style="display: block; margin-top: 1px; font-size: 13px; font-weight: 700; color: var(--ink-3)">
                                        <span>{txt!(m.it.sub)}</span>
                                    </span>
                                </Show>
                            </span>
                            <Show when=yes!(m.it.keys)>
                                <span aria-hidden="true" style="flex: none; font-size: 13px; color: var(--ink-3); white-space: nowrap">
                                    <span>{txt!(m.it.keys)}</span>
                                </span>
                            </Show>
                            <Show when=yes!(m.it.on)>
                                <Icon icon="check" size=18.0 fill="none" stroke="var(--blue)" w=3.6 />
                            </Show>
                        </button>
                    </Show>
                </Each>
            </div>
        </div>
    }
}

/// Một dòng của [`Menu`]: `MenuItem::new("Đổi tên", "pencil", move |_| ...)`, nối thêm `.with_sub(...)`, `.on(...)` nếu cần.
#[derive(Clone, Default, PartialEq, serde::Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct MenuItem {
    pub label: String,
    /// Dòng nhỏ dưới nhãn.
    pub sub: String,
    /// Phím tắt làm cùng việc này, đứng ở cuối dòng. Trống khi không có.
    pub keys: String,
    /// Trống thì không có icon.
    pub icon: String,
    #[serde(deserialize_with = "word")]
    pub hue: Word,
    /// Chấm màu theo `hue`, thay cho icon.
    pub dot: bool,
    /// Đang được chọn, có dấu tích.
    pub on: bool,
    pub danger: bool,
    #[serde(skip)]
    pub press: On,
    /// Dòng tiêu đề, không bấm được.
    pub head: bool,
    /// Dòng chọn màu: `now` là màu đang có, `pick` nhận màu mới.
    pub colors: bool,
    #[serde(deserialize_with = "word")]
    pub now: Word,
    #[serde(skip)]
    pub pick: On<&'static str>,
}

impl MenuItem {
    pub fn new(label: impl Into<String>, icon: impl Into<String>, press: impl Into<On>) -> Self {
        MenuItem { label: label.into(), icon: icon.into(), press: press.into(), ..Self::default() }
    }

    pub fn head(label: impl Into<String>) -> Self {
        MenuItem { label: label.into(), head: true, ..Self::default() }
    }

    pub fn colors(label: impl Into<String>, now: &'static str, pick: impl Into<On<&'static str>>) -> Self {
        MenuItem { label: label.into(), colors: true, now, pick: pick.into(), ..Self::default() }
    }

    pub fn with_sub(self, sub: impl Into<String>) -> Self {
        MenuItem { sub: sub.into(), ..self }
    }

    pub fn keys(self, keys: impl Into<String>) -> Self {
        MenuItem { keys: keys.into(), ..self }
    }

    pub fn hue(self, hue: &'static str) -> Self {
        MenuItem { hue, ..self }
    }

    pub fn dot(self) -> Self {
        MenuItem { dot: true, ..self }
    }

    pub fn on(self, on: bool) -> Self {
        MenuItem { on, ..self }
    }

    pub fn danger(self) -> Self {
        MenuItem { danger: true, ..self }
    }
}

/// Một dòng kèm phần nhìn đã tính.
#[derive(Clone)]
struct Row {
    it: MenuItem,
    item: bool,
    hue: Option<&'static str>,
    head_look: &'static str,
    bg: &'static str,
    pad: u8,
    fill: &'static str,
    ink: &'static str,
}

impl Row {
    fn new(i: usize, it: MenuItem) -> Row {
        Row {
            item: !it.head && !it.colors,
            hue: Some(it.hue).filter(|h| !h.is_empty()),
            head_look: if i > 0 { "margin-top: 6px; padding: 10px 10px 4px; border-top: 2px solid var(--line)" } else { "padding: 6px 10px 4px" },
            bg: if it.on { "var(--pick)" } else { "transparent" },
            pad: if it.sub.is_empty() { 4 } else { 6 },
            fill: if it.hue.is_empty() { "none" } else { "var(--face)" },
            ink: if it.danger { "var(--red)" } else { "var(--ink)" },
            it,
        }
    }
}
