//! Từ CountPaper.dc.html của bản vẽ: mặt của một đếm ngày, gồm icon, tên, con số thật to và ngày của nó. Thẻ trên bảng
//! ([`CountCard`]), hình xem trước của [`CountPicker`] và đầu bảng chi tiết đều vẽ bằng nó.
use crate::prelude::*;
use blitz_core::{Count, fmt};
use kit::view::Word;

/// Những gì cần để vẽ một đếm ngày. Con số do `core` tính ở `Count::read`.
#[derive(Clone, Debug, Default, PartialEq, serde::Deserialize)]
#[serde(default)]
pub struct CountFace {
    /// Từng con số và đơn vị của nó, nhiều nhất hai.
    pub parts: Vec<(i64, String)>,
    /// Đang đếm lên từ một ngày đã qua.
    pub up: bool,
    /// Hôm nay đúng là ngày đó.
    pub today: bool,
    /// "Còn tới 6/2/2027"
    pub line: String,
    pub icon: String,
    #[serde(deserialize_with = "kit::view::word")]
    pub look: Word, // ["plain","full","frame","dots"]
}

/// Icon của một đếm ngày ở những nơi phải có icon: đầu bảng chi tiết, dòng chữ, ô lịch. Chưa chọn thì là đồng hồ cát.
pub fn count_icon(own: &str) -> &str {
    if own.is_empty() { "hourglass" } else { own }
}

impl CountFace {
    pub fn of(t: &blitz_core::Task, today: Day) -> Option<CountFace> {
        t.counting().map(|c| CountFace::read(c, today))
    }

    pub fn read(c: &Count, today: Day) -> CountFace {
        let r = c.read(today);
        let parts = r.parts.iter().map(|(n, unit)| (*n, (*unit).to_owned())).collect();
        CountFace { parts, up: r.up, today: r.today, line: r.line, icon: c.icon.clone(), look: c.look.as_str() }
    }

    /// Đúng ngày mà không có con số nào để đọc. Ngày kỷ niệm của một thứ đang đếm lên thì vẫn có: "2 năm".
    fn bare(&self) -> bool {
        self.today && self.parts.iter().all(|(n, _)| *n == 0)
    }
}

/// Một con số đã thành chữ, và đơn vị của nó.
#[derive(Clone, PartialEq)]
struct Part {
    n: String,
    unit: String,
}

/// Mặt giấy của từng kiểu: lớp ngoài, rồi tờ giấy bên trong khung. Kiểu không có khung thì lớp trong không vẽ gì.
fn skin(look: Word, wide: bool) -> (String, &'static str) {
    let pad = match (look, wide) {
        ("frame", true) => "6px",
        ("frame", false) => "14px 14px 17px",
        (_, true) => "7px 12px 7px 10px",
        (_, false) => "15px 12px 13px",
    };
    let (radius, rim) = if wide { (12, 3) } else { (16, 5) };
    let face = match look {
        "plain" => "background: var(--paper); border-color: var(--line)",
        "dots" if wide => "background: radial-gradient(circle, rgba(255, 255, 255, .34) 0 4px, transparent 4.5px) 0 0 / 18px 18px, var(--face); border-color: var(--edge)",
        "dots" => "background: radial-gradient(circle, rgba(255, 255, 255, .3) 0 8px, transparent 8.5px) 0 0 / 34px 34px, radial-gradient(circle, rgba(255, 255, 255, .3) 0 8px, transparent 8.5px) 17px 17px / 34px 34px, var(--face); border-color: var(--edge)",
        _ => "background: var(--face); border-color: var(--edge)",
    };
    // Viền răng cưa như màn hình máy cũ: bốn bóng cứng lệch bốn phía chừa lại góc, hai bóng nữa là bóng đổ.
    let sheet = match (look, wide) {
        ("frame", false) => "margin: 0 4px 4px 0; padding: 10px 6px 9px; background: #fffbef; box-shadow: 0 -4px var(--hink), 0 4px var(--hink), -4px 0 var(--hink), 4px 0 var(--hink), 4px 8px var(--edge), 8px 4px var(--edge)",
        ("frame", true) => "margin: 3px; padding: 3px 9px 3px 7px; background: #fffbef; box-shadow: 0 -3px var(--hink), 0 3px var(--hink), -3px 0 var(--hink), 3px 0 var(--hink)",
        _ => "",
    };
    (format!("box-sizing: border-box; width: 100%; padding: {pad}; border-width: 2px 2px {rim}px; border-style: solid; border-radius: {radius}px; {face}"), sheet)
}

/// Mảnh giấy màu của đúng ngày: chỗ đứng tính bằng phần trăm, độ nghiêng, màu, và có phải hình tròn không.
const BITS: [(f64, f64, i32, &str, bool); 12] = [
    (5.0, 14.0, 24, "#ffd21f", false),
    (13.0, 40.0, -18, "#4cc3ff", true),
    (6.0, 68.0, 40, "#ff8fc0", false),
    (17.0, 84.0, 12, "#5fdd9d", false),
    (23.0, 10.0, -36, "#ff8a65", false),
    (36.0, 5.0, 0, "#c794ff", true),
    (66.0, 6.0, 30, "#5fdd9d", false),
    (79.0, 13.0, -20, "#ffd21f", true),
    (92.0, 20.0, 48, "#c794ff", false),
    (87.0, 46.0, -30, "#ff8a65", false),
    (94.0, 70.0, 16, "#4cc3ff", false),
    (82.0, 86.0, 0, "#ff8fc0", true),
];

#[component]
pub fn CountPaper(
    /// Trống thì không có dòng tên, cho chỗ đã có tên ở ngay trên.
    #[prop(into, optional)]
    title: Signal<String>,
    #[prop(into)] face: Signal<CountFace>,
    #[prop(into, default = "sky".into())] hue: Signal<&'static str>, // ["yellow","sky","coral","grape","mint","pink"]
    #[prop(into, optional)] alarm: Signal<bool>,
    #[prop(into, optional)] where_: Signal<String>,
    /// Một dòng dài của kiểu xem danh sách.
    #[prop(into, optional)]
    wide: Signal<bool>,
    #[prop(into, optional)] phone: Signal<bool>,
    /// Tên là một nút, cho người dùng bàn phím. Bấm vào nó thì sự kiện đi tiếp ra thẻ bọc ngoài.
    #[prop(optional)]
    keyed: bool,
) -> impl IntoView {
    let look = calc(move || face.with(|f| f.look));
    let plain = calc(move || matches!(look.get(), "plain" | ""));
    let shell = calc(move || skin(look.get(), wide.get()).0);
    let sheet = calc(move || skin(look.get(), wide.get()).1);
    let card = calc(move || !wide.get());
    // Mọi màu chữ đều đủ đậm trên nền của nó: vàng trên giấy trắng thì phải pha với màu mực của chính màu đó.
    let ink = calc(move || if plain.get() { "var(--ink)" } else { "var(--hink)" });
    let quiet = calc(move || if plain.get() { "var(--ink-3)" } else { "var(--hink)" });
    let number = calc(move || match look.get() {
        "dots" => "color: #ffffff; text-shadow: 2px 0 var(--hink), -2px 0 var(--hink), 0 2px var(--hink), 0 -2px var(--hink), 1.5px 1.5px var(--hink), -1.5px 1.5px var(--hink), 1.5px -1.5px var(--hink), -1.5px -1.5px var(--hink), 0 4px var(--hink)",
        "full" | "frame" => "color: var(--hink)",
        _ => "color: color-mix(in srgb, var(--edge) 60%, var(--tink))",
    });
    let parts = Memo::new(move |_| {
        face.with(|f| {
            if f.bare() {
                return vec![Part { n: t!("Hôm nay").into(), unit: String::new() }];
            }
            f.parts.iter().map(|(n, unit)| Part { n: fmt::number(*n), unit: unit.clone() }).collect()
        })
    });
    let size = calc(move || match (wide.get(), parts.with(Vec::len), face.with(CountFace::bare)) {
        (true, ..) => 24,
        (_, _, true) => 40,
        (_, 1, _) => 58,
        _ => 46,
    });
    let unit_size = calc(move || if wide.get() { 14 } else { 20 });
    let gap = calc(move || if wide.get() { "flex-end; gap: 0 7px" } else { "center; gap: 0 11px" });
    let party = calc(move || face.with(|f| f.today));
    let party_card = calc(move || party.get() && card.get());
    // "Hôm nay" đã là chữ to rồi thì dòng dưới không nhắc lại.
    let line = calc(move || face.with(|f| if f.bare() { String::new() } else { f.line.clone() }));
    // Ngày kỷ niệm thì con số vẫn là đã bao lâu, nên phải có thêm chữ này mới biết là hôm nay.
    let jubilee = calc(move || face.with(|f| f.today && !f.bare()));
    let has_icon = calc(move || face.with(|f| !f.icon.is_empty()));
    let has_head = calc(move || has_icon.get() || title.with(|t| !t.is_empty()));
    let has_foot = calc(move || alarm.get() || !line.get().is_empty() || jubilee.get());
    let badge = calc(move || {
        let size = if wide.get() { 28 } else { 32 };
        let look = if plain.get() { "background: var(--face)" } else { "background: rgba(255, 255, 255, .55)" };
        format!("flex: none; width: {size}px; height: {size}px; border-radius: 50%; {look}; display: flex; align-items: center; justify-content: center")
    });
    let glyph = calc(move || if wide.get() { 17.0 } else { 20.0 });
    let glyph_fill = calc(move || if plain.get() { "#ffffff" } else { "var(--face)" });
    let icon = calc(move || face.with(|f| f.icon.clone()));
    let name = move || {
        let named = calc(move || title.with(|t| !t.is_empty()));
        let button = "min-width: 0; padding: 0; border: 0; background: transparent; color: inherit; font: inherit; text-align: inherit; text-wrap: pretty; overflow-wrap: anywhere; cursor: pointer";
        view! {
            <Show when=yes!(named)>
                {if keyed {
                    view! {
                        <button type="button" data-cover style=button>
                            <span>{txt!(title)}</span>
                        </button>
                    }
                    .into_any()
                } else {
                    view! { <span style="min-width: 0; text-wrap: pretty; overflow-wrap: anywhere">{txt!(title)}</span> }.into_any()
                }}
            </Show>
        }
    };
    let sign = move || {
        view! {
            <Show when=yes!(has_icon)>
                <span aria-hidden="true" style=at!(badge)>
                    <Icon icon=icon size=glyph fill=glyph_fill stroke="var(--hink)" w=2.2 />
                </span>
            </Show>
        }
    };
    let digits = move || {
        view! {
            <span style=css!("display: flex; flex-wrap: wrap; align-items: baseline; justify-content: {}; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; white-space: nowrap; {}", gap, number)>
                <Each list=parts key=|i, _| i let:p>
                    <span>
                        <span style=css!("font-size: {}px; line-height: 1.06; letter-spacing: -.01em", size)>
                            <span>{txt!(p.n)}</span>
                        </span>
                        <Show when=yes!(p.unit)>
                            <span style=css!("margin-left: 5px; font-size: {}px; line-height: 1", unit_size)>
                                <span>{txt!(p.unit)}</span>
                            </span>
                        </Show>
                    </span>
                </Each>
            </span>
        }
    };
    let foot = move || {
        view! {
            <Show when=yes!(jubilee)>
                <span style="flex: none; padding: 3px 8px 2px; border-radius: 9px; background: var(--hink); color: #ffffff; font: 800 12px/1.25 Nunito, sans-serif">{t!("Hôm nay")}</span>
            </Show>
            <Show when=yes!(line)>
                <span style="min-width: 0">
                    <span>{txt!(line)}</span>
                </span>
            </Show>
            <Show when=yes!(alarm)>
                <span role="img" aria-label=t!("Có nhắc") title=t!("Có nhắc") style="flex: none">
                    <Icon icon="bell" size=14.0 fill="none" stroke=quiet w=2.8 />
                </span>
            </Show>
        }
    };
    let has_where = calc(move || where_.with(|w| !w.is_empty()));
    let place = move || {
        view! {
            <Show when=yes!(has_where)>
                <span style=css!("color: {}; font: 800 13px/1.2 Nunito, sans-serif; white-space: nowrap", quiet)>
                    <span>{txt!(where_)}</span>
                </span>
            </Show>
        }
    };
    // Điện thoại hẹp nên dòng ngày đứng dưới tên; máy tính thì cả thẻ là một dòng.
    let (stacked, single) = (calc(move || wide.get() && phone.get()), calc(move || wide.get() && !phone.get()));
    view! {
        <div>
            <div data-hue=at!(hue) style=css!("position: relative; {}; color: {}", shell, ink)>
                <Show when=yes!(party_card)>
                    <span aria-hidden="true" style="position: absolute; inset: 0; overflow: hidden; border-radius: 13px; pointer-events: none">
                        {BITS.map(|(x, y, turn, color, round)| {
                            let (w, radius) = if round { (9, "50%") } else { (6, "2px") };
                            view! { <span style=format!("position: absolute; left: {x}%; top: {y}%; width: {w}px; height: {}px; border-radius: {radius}; background: {color}; box-shadow: 0 0 0 1.5px var(--paper); transform: rotate({turn}deg)", if round { 9 } else { 12 }) /> }
                        }).collect_view()}
                    </span>
                </Show>
                <div style=css!("position: relative; {}", sheet)>
                    <Show when=yes!(card)>
                        <div style="display: flex; flex-direction: column; align-items: center; text-align: center">
                            <Show when=yes!(has_head)>
                                <div style="max-width: 100%; margin-bottom: 3px; display: flex; align-items: center; justify-content: center; gap: 8px; font: 800 17px/1.25 Nunito, sans-serif">
                                    {sign()} {name()}
                                </div>
                            </Show>
                            {digits()}
                            <Show when=yes!(has_foot)>
                                <div style=css!("max-width: 100%; margin-top: 3px; min-height: 18px; display: flex; flex-wrap: wrap; align-items: center; justify-content: center; gap: 3px 6px; color: {}; font: 700 14px/1.3 Nunito, sans-serif", quiet)>
                                    {foot()}
                                </div>
                            </Show>
                            <Show when=yes!(has_where)>
                                <div style="margin-top: 5px">{place()}</div>
                            </Show>
                        </div>
                    </Show>
                    <Show when=yes!(wide)>
                        <div style="min-height: 30px; display: flex; align-items: center; gap: 10px">
                            {sign()}
                            <div style="flex: 1; min-width: 0; display: flex; flex-direction: column; gap: 1px; font: 800 16px/1.3 Nunito, sans-serif">
                                {name()}
                                <Show when=yes!(stacked)>
                                    <span style=css!("display: flex; flex-wrap: wrap; align-items: center; gap: 2px 6px; color: {}; font: 700 13px/1.3 Nunito, sans-serif", quiet)>
                                        {foot()} {place()}
                                    </span>
                                </Show>
                            </div>
                            <Show when=yes!(single)>
                                <span style=css!("flex: none; display: flex; align-items: center; gap: 6px; color: {}; font: 700 14px/1.3 Nunito, sans-serif", quiet)>
                                    {foot()}
                                </span>
                                {place()}
                            </Show>
                            <span style="flex: none; min-width: 74px">{digits()}</span>
                        </div>
                    </Show>
                </div>
            </div>
        </div>
    }
}
