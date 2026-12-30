//! Từ PlaceMenu.dc.html của bản vẽ.
use crate::prelude::*;

/// Inbox hoặc một Task folder, kèm các Section bên trong.
#[derive(Clone, Debug, Default, PartialEq, serde::Deserialize)]
#[serde(default)]
pub struct PlaceFolder {
    pub id: String,
    pub title: String,
    pub icon: String,
    pub hue: Hue,
    pub sections: Vec<PlaceSection>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Deserialize)]
#[serde(default)]
pub struct PlaceSection {
    pub id: String,
    pub title: String,
    pub hue: Hue,
}

impl PlaceFolder {
    fn holds(&self, id: &str) -> bool {
        self.id == id || self.sections.iter().any(|s| s.id == id)
    }
}

#[derive(Clone, PartialEq)]
struct Row {
    id: String,
    title: String,
    icon: String,
    hue: Hue,
    on: bool,
    open: bool,
    chevron: &'static str,
    secs: Vec<PlaceSection>,
}

#[component]
pub fn PlaceMenu(
    #[prop(into, default = t!("Để vào đâu").into())] label: Signal<String>,
    #[prop(into, default = 560.0.into())] tall: Signal<f64>,
    #[prop(into)] folders: Signal<Vec<PlaceFolder>>,
    /// Id của Section đang chọn, hoặc của thư mục khi việc không nằm trong Section nào.
    #[prop(into)]
    value: Signal<String>,
    /// Báo id của Section, hoặc của thư mục khi nó chưa có Section nào.
    #[prop(into, optional)]
    on_pick: On<String>,
    #[prop(into, optional)] phone: Signal<bool>,
) -> impl IntoView {
    let shell = calc(move || {
        if phone.get() {
            return String::new();
        }
        // Chỉ cả bảng cuộn. Danh sách Section mà cuộn riêng thì lồng hai thanh cuộn, dòng cuối bị cắt ngang.
        format!("max-height: min({}px, max(360px, calc(100vh - 342px))); overflow: hidden auto; overscroll-behavior: contain; scrollbar-width: thin; background: var(--paper); border: 2px solid var(--line-2); border-bottom: 6px solid var(--line-2); border-radius: 20px; padding: 8px", tall.get())
    });
    let row_h = calc(move || if phone.get() { 44 } else { 36 });
    // Thư mục đang mở. Chưa bấm gì thì là thư mục chứa chỗ đang chọn.
    let open = RwSignal::new(None::<String>);
    let home = Memo::new(move |_| value.with(|v| folders.with(|all| all.iter().find(|f| f.holds(v)).map(|f| f.id.clone()))));
    let now = calc(move || open.get().or(home.get()).or_else(|| folders.with(|f| f.first().map(|f| f.id.clone()))).unwrap_or_default());
    let rows = Memo::new(move |_| {
        let (now, home) = (now.get(), home.get());
        folders.with(|all| {
            all.iter()
                .map(|f| {
                    let here = f.id == now;
                    let open = here && !f.sections.is_empty();
                    Row {
                        id: f.id.clone(),
                        title: f.title.clone(),
                        icon: f.icon.clone(),
                        hue: f.hue,
                        on: home.as_ref() == Some(&f.id),
                        open,
                        chevron: if here { "open" } else { "closed" },
                        secs: f.sections.clone(),
                    }
                })
                .collect::<Vec<_>>()
        })
    });
    let press = move |id: String| {
        // Thư mục chưa có Section nào thì chọn luôn cả thư mục.
        let empty = folders.with_untracked(|all| all.iter().any(|f| f.id == id && f.sections.is_empty()));
        open.set(Some(if now.get_untracked() == id { String::new() } else { id.clone() }));
        if empty {
            on_pick.call(id);
        }
    };
    // Cuộn vừa đủ để thấy đoạn từ `top` tới `end`. Đoạn dài hơn bảng thì ưu tiên đầu đoạn. Trên điện thoại bảng không tự
    // cuộn nên hàm này không làm gì.
    let group = NodeRef::<html::Div>::new();
    let show = move |top: i32, end: i32| {
        let Some(list) = group.get_untracked() else { return };
        let (at, tall) = (list.scroll_top(), list.client_height());
        if end > at + tall {
            list.set_scroll_top(top.min(end - tall));
        } else if top < at {
            list.set_scroll_top(top);
        }
    };
    view! {
        <div>
            <div role="group" aria-label=at!(label) node_ref=group style=css!("position: relative; width: 100%; box-sizing: border-box; {}; display: flex; flex-direction: column; gap: 2px", shell)>
                <Each list=rows key=|i, _| i let:f>
                    {
                    // Thư mục vừa bấm mở thì kéo cho thấy các Section của nó.
                    let secs = NodeRef::<html::Div>::new();
                    Effect::new(move |_| if let Some(el) = secs.get() && open.with_untracked(Option::is_some) { show(el.offset_top() - 48, el.offset_top() + el.offset_height()) });
                    view! {
                    <div style="flex: none">
                        <div>
                            <DockItem title=sig!(f.title) icon=sig!(f.icon) hue=calc(move || f.with(|f| f.hue.as_str())) count="" chevron=sig!(f.chevron) selected=sig!(f.on) on_press=move |_| press(f.with_untracked(|f| f.id.clone())) />
                        </div>
                        <Show when=yes!(f.open)>
                            <div role="menu" aria-label=at!(f.title) node_ref=secs style="margin: 2px 0 6px 19px; padding-left: 9px; border-left: 3px solid var(--line)">
                                <Each list=sig!(f.secs) key=|i, _| i let:s>
                                    {
                                    let on = calc(move || value.with(|v| s.with(|s| s.id == *v)));
                                    let bg = calc(move || if on.get() { "var(--sky)" } else { "transparent" });
                                    let el = NodeRef::<html::Button>::new();
                                    Effect::new(move |_| if on.get() && let Some(el) = el.get() { show(el.offset_top() - 48, el.offset_top() + el.offset_height()) });
                                    view! {
                                    <button type="button" role="menuitemradio" aria-checked=at!(on) data-hue=at!(s.hue) node_ref=el on:click=move |_| on_pick.call(s.with_untracked(|s| s.id.clone())) style=css!("width: 100%; min-height: {}px; padding: 3px 10px; border: 0; border-radius: 12px; background: {}; display: flex; align-items: center; gap: 10px; color: var(--ink); font: 800 15px/1.25 Nunito, sans-serif; text-align: left; cursor: pointer", row_h, bg)>
                                        <span aria-hidden="true" style="flex: none; width: 16px; height: 16px; border-radius: 5px; background: var(--face); border-bottom: 3px solid var(--edge); box-sizing: border-box" />
                                        <span style="flex: 1; min-width: 0">
                                            <span>{txt!(s.title)}</span>
                                        </span>
                                        <Show when=yes!(on)>
                                            <Icon icon="check" size=18.0 fill="none" stroke="var(--blue)" w=3.6 />
                                        </Show>
                                    </button>
                                    }}
                                </Each>
                            </div>
                        </Show>
                    </div>
                    }}
                </Each>
            </div>
        </div>
    }
}
