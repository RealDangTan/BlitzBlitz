//! Từ PetIsle.dc.html của bản vẽ.
//!
//! Chỗ đứng của mọi thứ tính theo phần trăm hòn đảo, nên widget to và nhỏ dùng chung một cách sắp. Hòn đảo luôn là ban
//! ngày, nên cả khung giữ màu sáng.
use crate::prelude::*;
use wasm_bindgen::JsCast;

/// Các ô đất để đặt đồ: tâm, bề ngang và bề dọc, phần trăm. Có mấy ô thì hiện mấy ô đầu.
const LOTS: [[f64; 4]; 4] = [[30.0, 73.0, 32.0, 21.0], [69.0, 71.0, 32.0, 21.0], [50.0, 63.0, 24.0, 14.0], [50.0, 83.0, 26.0, 13.0]];

/// Chỗ mọc hoa sau khi quét dọn, khóm nở trước đứng trước.
const BLOOMS: [(f64, f64); 8] = [(37.0, 81.0), (61.0, 60.0), (83.0, 66.0), (15.0, 62.0), (57.0, 77.0), (72.0, 86.0), (27.0, 58.0), (45.0, 73.0)];
const PETALS: [&str; 4] = ["#ff9cc7", "#ffd21f", "#ffffff", "#b99cff"];

/// Căn nhà nhỏ: tường, mái, rồi khung cửa.
const HUT: &str = r##"<ellipse cx="66" cy="120" rx="58" ry="8" fill="#2fb873"/><path d="M92 14h16v32H92Z" fill="#c96a45"/><path d="M89 10h22v9H89Z" fill="#e07f5c"/><path d="M18 58H114V112Q114 120 106 120H26Q18 120 18 112Z" fill="#e5b98a"/><path d="M18 58H114V108Q114 116 106 116H26Q18 116 18 108Z" fill="#fff0d6"/><path d="M4 66Q2 60 8 54L56 14Q66 6 76 14L124 54Q130 60 128 66Q124 72 114 68H18Q8 72 4 66Z" fill="#c23a4a"/><path d="M4 60Q2 54 8 48L56 8Q66 0 76 8L124 48Q130 54 128 60Q124 66 114 62H18Q8 66 4 60Z" fill="#ff6f7d"/><path d="M24 44L58 16" stroke="#ffb3ba" stroke-width="6" stroke-linecap="round"/><path d="M40 116V92Q40 70 66 70T92 92V116Z" fill="#8a5a2b"/><path d="M46 116V93Q46 76 66 76T86 93V116Z" fill="#5d3a1a"/>"##;
/// Cánh cửa, đóng lại khi nó đi xa.
const HUT_DOOR: &str = r##"<path d="M46 116V93Q46 76 66 76T86 93V116Z" fill="#eda066"/><path d="M59 84l14-1l1 13l-14 1Z" fill="#fffbe8"/><circle cx="79" cy="101" r="2.600" fill="#8a5a2b"/>"##;

/// Sóng: chỗ, bề ngang và lệch nhịp mấy giây.
const WAVES: [(f64, f64, f64, f64); 4] = [(3.0, 30.0, 22.0, 0.0), (86.0, 27.0, 30.0, -2.0), (1.5, 92.0, 34.0, -3.0), (78.0, 96.0, 26.0, -1.0)];

/// Chữ trên tấm bảng gỗ cạnh cổng, cạnh ổ và trên đầu con chưa có tên.
const SIGN: &str = "z-index: 120; height: 28px; box-sizing: border-box; padding: 0 10px; border: 2px solid #c98f52; border-radius: 10px; background: #ffffff; display: flex; align-items: center; font: 800 13px/1 Nunito, sans-serif; color: #4a2a10; white-space: nowrap; font-variant-numeric: tabular-nums";

/// Một con thú đang ở trên đảo.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Folk {
    pub id: Id,
    pub name: String,
    pub sp: String,
    pub stage: &'static str,
    pub form: String,
    pub wear: Vec<String>,
    /// Chân đứng ở đâu, phần trăm.
    pub at: (f64, f64),
    pub flip: bool,
    /// Đang đi sang chỗ mới.
    pub walk: bool,
    /// Vừa đi xa về, còn đeo túi.
    pub bag: bool,
    /// Đang được chọn: to lên và vui.
    pub picked: bool,
    /// Vừa nở, chưa có tên. Trên đầu có tấm biển mời đặt tên.
    pub fresh: bool,
}

/// Con đang ở trong căn nhà nhỏ.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Hut {
    pub name: String,
    pub sp: String,
    pub stage: &'static str,
    pub form: String,
    pub wear: Vec<String>,
    pub mood: &'static str,
    /// Đi xa, hoặc mới về tới cổng và chưa vào nhà. Cửa đóng.
    pub away: bool,
}

/// Một món đồ đang đứng trên đảo.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Placed {
    pub id: Id,
    /// Mã món, xem `blitz_core::isle::GOODS`.
    pub item: String,
    pub at: (f64, f64),
}

/// Giữ một món đồ trong phần đất của đảo.
fn on_land((x, y): (f64, f64)) -> (f64, f64) {
    (x.clamp(10.0, 90.0).round(), y.clamp(40.0, 92.0).round())
}

fn spot((x, y): (f64, f64)) -> String {
    format!("position: absolute; left: {x}%; top: {y}%; z-index: {y:.0}; transform: translate(-50%, -100%); padding: 0; border: 0; background: transparent")
}

#[component]
pub fn PetIsle(
    #[prop(into, default = 530.0.into())] w: Signal<f64>,
    #[prop(into, default = 372.0.into())] h: Signal<f64>,
    #[prop(into, optional)] folk: Signal<Vec<Folk>>,
    #[prop(into, optional)] items: Signal<Vec<Placed>>,
    /// Căn nhà nhỏ. Chưa con nào vào ở thì chưa có nhà.
    #[prop(into, optional)]
    hut: Signal<Option<Hut>>,
    /// Bấy nhiêu khóm hoa đang nở.
    #[prop(into, optional)]
    blooms: Signal<usize>,
    /// Mấy ô đất.
    #[prop(into, default = 2usize.into())]
    plots: Signal<usize>,
    /// Đang sắp đồ: đồ kéo được, thú mờ đi.
    #[prop(into, optional)]
    edit: Signal<bool>,
    /// Món đang cầm.
    #[prop(into, optional)]
    held: Signal<Option<Id>>,
    /// Đảo mở rồi mới có cổng và ổ ấp.
    #[prop(into, default = true.into())]
    open: Signal<bool>,
    #[prop(into, optional)] gate_say: Signal<String>,
    #[prop(into, optional)] gate_tag: Signal<String>,
    #[prop(into, optional)] nest_tag: Signal<String>,
    /// Loài của quả trứng trong ổ, trống khi ổ trống.
    #[prop(into, optional)]
    egg: Signal<String>,
    #[prop(into, default = true.into())] zet: Signal<bool>,
    #[prop(into, default = "idle".into())] zet_mood: Signal<&'static str>,
    #[prop(into, optional)] say: Signal<String>,
    #[prop(into, optional)] on_pet: On<Id>,
    #[prop(into, optional)] on_item: On<Id>,
    /// Món đồ đang được kéo hoặc dời bằng phím tới chỗ mới.
    #[prop(into, optional)]
    on_move: On<(Id, (f64, f64))>,
    /// Thả ra.
    #[prop(into, optional)]
    on_drop: On<()>,
    #[prop(into, optional)] on_gate: On,
    #[prop(into, optional)] on_nest: On,
    #[prop(into, optional)] on_hut: On,
    #[prop(into, optional)] on_zet: On,
    /// Nằm trên mặt đảo: năng lượng, xu, nút.
    #[prop(optional)]
    children: Option<Children>,
) -> impl IntoView {
    let root = NodeRef::<html::Div>::new();
    let k = Memo::new(move |_| (w.get() / 530.0).clamp(0.76, 1.0) * (h.get() / 340.0).clamp(0.74, 1.0));
    let sized = move |px: f64| calc(move || (px * k.get()).round());

    let hand = StoredValue::new(None::<Drag>);
    let let_go = move || {
        if let Some(drag) = hand.try_update_value(Option::take).flatten() {
            drag.stop();
        }
    };
    on_cleanup(let_go);
    let grab = move |e: ev::PointerEvent, id: Id| {
        let it = e.current_target().and_then(|t| t.dyn_into::<web_sys::HtmlElement>().ok());
        let (Some(land), Some(it)) = (root.get_untracked(), it) else { return };
        if e.button() != 0 || !edit.get_untracked() {
            return;
        }
        e.prevent_default();
        crate::desk::focus(&it);
        on_item.call(id.clone());
        // Kéo theo chân món đồ, giữ nguyên chỗ tay đang cầm.
        let (land, it) = (land.get_bounding_client_rect(), it.get_bounding_client_rect());
        let (left, top, wide, tall) = (land.left(), land.top(), land.width(), land.height());
        let off = (it.left() + it.width() / 2.0 - f64::from(e.client_x()), it.bottom() - f64::from(e.client_y()));
        let go = move |e: ev::PointerEvent| {
            let (x, y) = (f64::from(e.client_x()) + off.0 - left, f64::from(e.client_y()) + off.1 - top);
            on_move.call((id.clone(), on_land((x / wide * 100.0, y / tall * 100.0))));
        };
        let_go();
        hand.set_value(Some(Drag::start(go, move |_| on_drop.call(()))));
    };
    let step = move |e: ev::KeyboardEvent, x: Placed| {
        let by = match e.key().as_str() {
            "ArrowLeft" => (-3.0, 0.0),
            "ArrowRight" => (3.0, 0.0),
            "ArrowUp" => (0.0, -3.0),
            "ArrowDown" => (0.0, 3.0),
            _ => return,
        };
        if edit.get_untracked() {
            e.prevent_default();
            on_move.call((x.id, on_land((x.at.0 + by.0, x.at.1 + by.1))));
        }
    };

    let wave = |(x, y, wide, late): (f64, f64, f64, f64)| {
        let look = format!("position: absolute; left: {x}%; top: {y}%; width: {wide}px; height: 4px; border-radius: 2px; background: rgba(255,255,255,.75); animation: isle-wave 5s ease-in-out {late}s infinite");
        view! { <span aria-hidden="true" style=look /> }
    };
    let waves = WAVES.into_iter().map(wave).collect_view();
    let lots = calc(move || {
        let rim = if edit.get() { "#ffffff" } else { "transparent" };
        let lot = |[x, y, a, b]: [f64; 4]| {
            let (left, top) = (x - a / 2.0, y - b / 2.0);
            format!("position: absolute; left: {left}%; top: {top}%; width: {a}%; height: {b}%; box-sizing: border-box; border-radius: 50%; background: #8cebbb; border: 3px dashed {rim}")
        };
        LOTS.into_iter().take(plots.get()).map(lot).collect::<Vec<_>>()
    });

    let (gate_w, gate_h) = (sized(84.0), sized(78.0));
    let nest_w = sized(82.0);
    let has_egg = calc(move || egg.with(|e| !e.is_empty()));
    let bare = calc(move || !has_egg.get());
    let nest_h = calc(move || {
        let part: f64 = if has_egg.get() { 1.0 } else { 0.5 };
        (nest_w.get() * part).round()
    });
    let straw = calc(move || (nest_w.get() * 0.4).round());
    let of_nest = move |part: f64| calc(move || (nest_w.get() * part).round());
    let (egg_size, egg_x, egg_y) = (of_nest(0.86), of_nest(0.07), of_nest(0.13));
    let nest_say = calc(move || match (nest_tag.get(), has_egg.get()) {
        (tag, _) if !tag.is_empty() => t!("Ổ ấp: {tag}", tag),
        (_, true) => t!("Ổ ấp").to_owned(),
        _ => t!("Ổ ấp, đang trống").to_owned(),
    });
    let has_hut = calc(move || hut.with(Option::is_some));
    let host = Memo::new(move |_| hut.get().unwrap_or_default());
    let hut_say = calc(move || host.with(|h| if h.away { t!("Nhà của {}, giờ đang vắng", h.name) } else { t!("Về nhà với {}", h.name) }));
    // Đang sắp đồ thì căn nhà mờ đi, để lấy được món đứng khuất sau nó.
    let hut_look = calc(move || {
        let more = if edit.get() { "pointer-events: none; opacity: .45" } else { "cursor: pointer" };
        format!("transform: translate(-50%, -100%) scale({:.2}); {more}", k.get())
    });
    let (in_door, shut) = (calc(move || host.with(|h| !h.away)), calc(move || host.with(|h| h.away)));
    let door_at = calc(move || if host.with(|h| h.stage == "adult") { "left: -17px; top: -28px" } else { "left: -13px; top: -22px" });
    let door_size = calc(move || if host.with(|h| h.stage == "adult") { 74.0 } else { 66.0 });
    let flowers = calc(move || (0..blooms.get().min(BLOOMS.len())).collect::<Vec<_>>());
    let zet_size = calc(move || (66.0 * k.get() + 6.0).round());
    let pier = calc(move || zet_size.get() + 18.0);
    let say_y = calc(move || zet_size.get() + 32.0);
    let tail = calc(move || (zet_size.get() / 2.0 - 6.0).round());

    view! {
        <div>
            <div node_ref=root role="group" aria-label=t!("Hòn đảo") style=css!("position: relative; width: {}px; height: {}px; overflow: hidden; border-radius: 16px; background: #74d0ef; color-scheme: light; font-family: Nunito, 'Segoe UI', sans-serif; user-select: none; -webkit-user-select: none", w, h)>
                <svg aria-hidden="true" viewBox="0 0 100 100" preserveAspectRatio="none" style="position: absolute; inset: 0; width: 100%; height: 100%; display: block" inner_html=include_str!("art/pet-isle.svg") />
                <svg aria-hidden="true" width="92" height="34" viewBox="0 0 92 34" style="position: absolute; left: 42%; top: 3%; display: block">
                    <path d={"M14 32h58a15 15 0 0 0 0-30a19 19 0 0 0-30-1a17 17 0 0 0-24 9a11 11 0 0 0-4 22z"} fill="#ffffff" />
                </svg>
                {waves}
                <Each list=lots key=|i, _| i let:look>
                    <span aria-hidden="true" style=css!("{}", look) />
                </Each>
                <Each list=flowers key=|_, i| *i let:i>
                    {
                    let i = i.get_untracked();
                    let ((x, y), color) = (BLOOMS[i], PETALS[i % PETALS.len()]);
                    view! {
                    <svg aria-hidden="true" width="30" height="30" viewBox="0 0 30 30" style=format!("position: absolute; left: {x}%; top: {y}%; z-index: {y:.0}; transform: translate(-50%, -100%); display: block; overflow: visible; pointer-events: none")>
                        <path d="M15 29V15M15 25q-6 0-7-5M15 23q6 0 7-5" fill="none" stroke="#2fb873" stroke-width="3" stroke-linecap="round" />
                        <g fill=color>
                            <circle cx="15" cy="5" r="4.4" />
                            <circle cx="20" cy="9" r="4.4" />
                            <circle cx="18" cy="14.500" r="4.4" />
                            <circle cx="12" cy="14.500" r="4.4" />
                            <circle cx="10" cy="9" r="4.4" />
                        </g>
                        <circle cx="15" cy="10" r="3.6" fill="#ff9a3d" />
                    </svg>
                    }
                    }
                </Each>
                <Show when=yes!(has_hut)>
                    <button type="button" on:click=fire!(on_hut) aria-label=at!(hut_say) title=at!(hut_say) style=css!("position: absolute; left: 50%; top: 53%; z-index: 45; width: 132px; height: 128px; padding: 0; border: 0; background: transparent; transform-origin: 50% 100%; {}", hut_look)>
                        <svg aria-hidden="true" width="132" height="128" viewBox="0 0 132 128" style="position: absolute; left: 0; top: 0; display: block" inner_html=HUT />
                        <Show when=yes!(in_door)>
                            <span aria-hidden="true" style="position: absolute; left: 46px; top: 76px; width: 40px; height: 40px; overflow: hidden; border-radius: 20px 20px 0 0; display: block">
                                <span style=css!("position: absolute; {}; display: block", door_at)>
                                    <Pet sp=sig!(host.sp) stage=sig!(host.stage) form=sig!(host.form) wear=sig!(host.wear) mood=sig!(host.mood) size=door_size />
                                </span>
                            </span>
                        </Show>
                        <Show when=yes!(shut)>
                            <svg aria-hidden="true" width="132" height="128" viewBox="0 0 132 128" style="position: absolute; left: 0; top: 0; display: block" inner_html=HUT_DOOR />
                        </Show>
                    </button>
                </Show>
                <Show when=yes!(open)>
                    <button type="button" on:click=fire!(on_gate) aria-label=at!(gate_say) style="position: absolute; left: 21%; top: 50%; z-index: 40; transform: translate(-50%, -100%); padding: 0; border: 0; background: transparent; cursor: pointer">
                        <svg aria-hidden="true" width=at!(gate_w) height=at!(gate_h) viewBox="0 0 90 84" style="display: block; overflow: visible" inner_html=include_str!("art/pet-isle-gate.svg") />
                    </button>
                </Show>
                <Show when=yes!(gate_tag)>
                    <span style=format!("position: absolute; left: 10px; top: 52%; {SIGN}")>
                        <span>{txt!(gate_tag)}</span>
                    </span>
                </Show>
                <Show when=yes!(open)>
                    <button type="button" on:click=fire!(on_nest) aria-label=at!(nest_say) style=css!("position: absolute; left: 79%; top: 49%; z-index: 48; transform: translate(-50%, -100%); width: {}px; height: {}px; padding: 0; border: 0; background: transparent; cursor: pointer", nest_w, nest_h)>
                        <Show when=yes!(has_egg)>
                            <span style=css!("position: absolute; left: {}px; bottom: {}px; display: block", egg_x, egg_y)>
                                <Pet sp=egg stage="egg" size=egg_size />
                            </span>
                        </Show>
                        <svg aria-hidden="true" width=at!(nest_w) height=at!(straw) viewBox="0 0 84 34" style="position: absolute; left: 0; bottom: 0; display: block; overflow: visible">
                            <Show when=yes!(bare)>
                                <path d={"M6 12a36 9 0 1 0 72 0a36 9 0 1 0-72 0Z"} fill="#8a5a2b" />
                            </Show>
                            <path d={"M2 12Q42 30 82 12Q82 34 42 34T2 12Z"} fill="#b9783f" />
                            <path d={"M2 9Q42 27 82 9Q82 30 42 30T2 9Z"} fill="#e8b868" />
                            <path d={"M10 16l14 9M26 20l16 7M44 26l16-8M62 22l13-9M-2 12l9 5M86 11l-10 6"} fill="none" stroke="#b9783f" stroke-width="3" stroke-linecap="round" />
                        </svg>
                    </button>
                </Show>
                <Show when=yes!(nest_tag)>
                    <span style=format!("position: absolute; right: 10px; top: 51%; {SIGN}")>
                        <span>{txt!(nest_tag)}</span>
                    </span>
                </Show>
                <Each list=items key=|_, x| x.id.clone() let:x>
                    {
                    let name = calc(move || x.with(|x| blitz_core::isle::good(&x.item).map_or("", |g| t!(g.name))));
                    let label = calc(move || if edit.get() { t!("Dời {}, dùng phím mũi tên", name.get()) } else { name.get().to_owned() });
                    let size = calc(move || {
                        let px: f64 = x.with(|x| match x.item.as_str() {
                            "cay-tao" => 108.0,
                            "tham-da-ngoai" => 92.0,
                            "khom-hoa" => 68.0,
                            "bui-co" => 66.0,
                            _ => 74.0,
                        });
                        (px * k.get()).round()
                    });
                    let on = calc(move || held.with(|h| x.with(|x| h.as_ref() == Some(&x.id))));
                    let look = calc(move || {
                        let more = match (edit.get(), on.get()) {
                            (true, true) => "cursor: grab; outline: 3px solid var(--blue); background: rgba(255,255,255,.55)",
                            (true, false) => "cursor: grab; outline: 3px dashed rgba(255,255,255,.9)",
                            _ => "pointer-events: none",
                        };
                        format!("{}; touch-action: none; border-radius: 14px; outline-offset: 3px; {more}", x.with(|x| spot(x.at)))
                    });
                    let tab = calc(move || if edit.get() { "0" } else { "-1" });
                    let id = move || x.with_untracked(|x| x.id.clone());
                    // Bàn phím: Enter để cầm, mũi tên để dời, nhả phím thì đặt xuống.
                    view! {
                    <button type="button" on:pointerdown=move |e| grab(e, id()) on:click=move |_| on_item.call(id())
                        on:keydown=move |e| step(e, x.get_untracked()) on:keyup=move |_| on_drop.call(())
                        tabindex=at!(tab) aria-label=at!(label) style=css!("{}", look)>
                        <ShopArt art=sig!(x.item) size=size />
                    </button>
                    }
                    }
                </Each>
                <Each list=folk key=|_, x| x.id.clone() let:x>
                    {
                    let size = calc(move || {
                        let (base, big): (f64, f64) = x.with(|x| (if x.stage == "adult" { 112.0 } else { 90.0 }, if x.picked { 1.25 } else { 1.0 }));
                        (base * big * k.get()).round()
                    });
                    let bag_size = calc(move || (size.get() * 0.4).round());
                    let look = calc(move || {
                        let more = if edit.get() { "pointer-events: none; opacity: .55" } else { "cursor: pointer" };
                        let walk = if x.with(|x| x.walk) { "transition: left 2.4s ease-in-out, top 2.4s ease-in-out" } else { "" };
                        format!("{}; {more}; {walk}", x.with(|x| spot(x.at)))
                    });
                    let mood = calc(move || x.with(|x| match () {
                        () if x.walk => "chay",
                        () if x.picked => "happy",
                        () => "idle",
                    }));
                    let label = calc(move || x.with(|x| if x.fresh { t!("{} vừa nở!", x.name) } else { x.name.clone() }));
                    let nameless = calc(move || !edit.get() && x.with(|x| x.fresh && !x.picked));
                    view! {
                    <button type="button" on:click=move |_| on_pet.call(x.with_untracked(|x| x.id.clone())) aria-label=at!(label) style=css!("{}", look)>
                        <Show when=yes!(nameless)>
                            <span style=format!("position: absolute; left: 50%; bottom: 100%; transform: translateX(-50%); {SIGN}")>{t!("Đặt tên")}</span>
                        </Show>
                        <Pet sp=sig!(x.sp) stage=sig!(x.stage) form=sig!(x.form) wear=sig!(x.wear) mood=mood flip=sig!(x.flip) size=size />
                        <Show when=yes!(x.bag)>
                            <svg aria-hidden="true" width=at!(bag_size) height=at!(bag_size) viewBox="0 0 40 40" style="position: absolute; right: -10%; bottom: 2%; display: block; overflow: visible" inner_html=include_str!("art/pet-isle-bag.svg") />
                        </Show>
                    </button>
                    }
                    }
                </Each>
                {children.map(|c| c())}
                <Show when=yes!(zet)>
                    <div aria-hidden="true" style=css!("position: absolute; right: 2px; bottom: 4px; z-index: 110; width: {}px; height: 16px; border-radius: 5px; background: repeating-linear-gradient(90deg, #d99a55 0 14px, #b9783f 14px 17px); border-bottom: 4px solid #8a5a2b; box-sizing: border-box", pier) />
                    <button type="button" on:click=fire!(on_zet) aria-label=t!("Zét") style="position: absolute; right: 10px; bottom: 14px; z-index: 111; padding: 0; border: 0; background: transparent; cursor: pointer">
                        <Zet size=zet_size mood=zet_mood />
                    </button>
                </Show>
                <Show when=yes!(say)>
                    <div style=css!("position: absolute; right: 10px; bottom: {}px; z-index: 125; animation: isle-in .24s ease both", say_y)>
                        <ZetSay text=say tail=tail />
                    </div>
                </Show>
            </div>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn things_stay_on_the_land() {
        assert_eq!(on_land((-20.0, 200.0)), (10.0, 92.0));
        assert_eq!(on_land((55.4, 12.0)), (55.0, 40.0));
    }
}
