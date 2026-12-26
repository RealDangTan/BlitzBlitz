//! Trang Quà lên Level: đang ở Level mấy, món sắp mở, rồi cả con đường từ Level 2. Level nào tặng gì thì `core` quyết ở
//! `rewards.rs`; ở đây chỉ vẽ ra, và bấm vào quà nào thì đưa tới nơi dùng nó.
use super::main_page::Head;
use crate::prelude::*;
use ::parts::Coin;
use blitz_core::rewards::{self, Gift, Rung};
use blitz_core::wire::WidgetKind;
use blitz_core::{Prefs, fmt, isle, progress, shop};

/// Đi được nhiều Level rồi thì những bậc cũ gấp lại, để bậc đang đứng luôn nằm gần đầu trang. Ít hơn chừng này thì cứ để hết.
const FOLD_FROM: usize = 3;

/// Bậc gần nhất phía trước có quà.
#[derive(Clone, PartialEq)]
pub(super) struct Ahead {
    pub level: i64,
    left: i64,
    gifts: Vec<Gift>,
}

impl Ahead {
    pub fn names(&self) -> Vec<String> {
        self.gifts.iter().map(|g| g.name()).collect()
    }
}

/// Món sắp mở. Xu thì Level nào cũng có, nên chỉ kể khi phía trước không còn món nào khác.
pub(super) fn ahead(s: State) -> Memo<Ahead> {
    s.app.memo(|d, _| {
        let now = progress::level(d);
        let level = rewards::next(now.level);
        let (coins, own): (Vec<Gift>, Vec<Gift>) = rewards::gifts(level).into_iter().partition(|g| matches!(g, Gift::Coins(_)));
        Ahead { level, left: now.left_to(level), gifts: if own.is_empty() { coins } else { own } }
    })
}

impl State {
    /// Bấm vào một món quà: đã mở thì tới nơi dùng nó, chưa mở thì nói Level nào mở.
    fn open_gift(self, gift: Gift, level: i64, done: bool, touch: bool) {
        match gift {
            // Widget chưa được tặng vẫn mua được, và điện thoại không có trang bật widget của máy tính.
            Gift::Widget(kind) if !done || self.phone => self.see_ware(kind),
            _ if !done => self.app.say(shop::Lock::Level(level).tell(&gift.name())),
            _ => self.use_gift(gift, touch),
        }
    }

    /// Đưa một món đã có tới nơi dùng nó. Riêng hình nền thì treo lên luôn.
    pub(super) fn use_gift(self, gift: Gift, touch: bool) {
        self.shop_got.set(None);
        match gift {
            Gift::Widget(_) => self.open_widgets(),
            Gift::Coins(_) => self.go_into(Area::Shop, None),
            Gift::Wear(_) | Gift::Egg(_) => self.open_isle(touch),
            Gift::Look(_) => {
                self.app.say(t!("Mở một đếm ngày rồi vào Kiểu thẻ là thấy."));
                self.to_tab.call("tasks");
            }
            Gift::Cover { .. } => self.turn(Way::Swap, Area::Main, &self.place.get_untracked(), move || {
                self.go(Area::Main, None);
                self.cover_open.set(true);
            }),
            Gift::Wall { code, .. } => {
                let prefs = self.app.peek(|d| d.prefs());
                self.app.send(Action::Save(vec![Prefs { wall: code.into(), ..prefs }.into()]));
                self.to_tab.call("tasks");
            }
        }
    }

    /// Mở Shop, đứng sẵn ở widget này.
    fn see_ware(self, kind: WidgetKind) {
        self.go_into(Area::Shop, None);
        if let Some(good) = shop::good(kind) {
            self.shop_tab.set("all");
            self.shop_pick.set(good.code);
        }
    }
}

/// Dòng nhỏ dưới tên quà: bấm vào thì được gì.
pub(super) fn use_text(gift: Gift, done: bool, phone: bool) -> &'static str {
    match gift {
        Gift::Widget(_) if !done || phone => t!("Xem trong Shop"),
        _ if !done => "",
        Gift::Widget(_) => t!("Bật trong Cài đặt"),
        Gift::Coins(_) => t!("Ghé Shop"),
        Gift::Wear(_) | Gift::Egg(_) => t!("Mở đảo"),
        Gift::Look(_) => t!("Dùng cho đếm ngày"),
        Gift::Cover { .. } => t!("Đổi ảnh bìa"),
        Gift::Wall { .. } => t!("Treo lên màn Tasks"),
    }
}

#[component]
pub(super) fn LevelsPage() -> impl IntoView {
    let s = State::here();
    let phone = s.phone;
    let touch = Frame::here().touch;
    let (room, pad, gap) = if phone { ("56px 0 0", "14px 14px 96px", 14) } else { ("0", "22px 28px 44px", 18) };
    let now = s.app.memo(|d, _| progress::level(d).level);
    let path = s.app.memo(|d, _| rewards::path(d));
    let no_isle = s.app.memo(|d, _| isle::opening_level(d).is_none());
    let count = calc(move || {
        let own = |done: bool| path.with(|p| p.iter().filter(|r| r.done || !done).flat_map(|r| &r.gifts).filter(|g| !matches!(g, Gift::Coins(_))).count());
        t!("Đã mở {} trên {} món", own(true), own(false))
    });
    let all = RwSignal::new(false);
    // Bậc vừa qua và bậc đang đứng luôn hiện.
    let past = Memo::new(move |_| path.with(|p| p.iter().filter(|r| r.done).count()).saturating_sub(2));
    let can_fold = calc(move || past.get() >= FOLD_FROM);
    let fold = calc(move || if all.get() { t!("Thu các Level đã qua").to_owned() } else { t!("Xem {} Level đã qua", past.get()) });
    let shown = Memo::new(move |_| {
        let skip = if can_fold.get() && !all.get() { past.get() } else { 0 };
        path.with(|p| p[skip..].to_vec())
    });
    view! {
        <section aria-label=t!("Quà lên Level") style=format!("position: absolute; inset: {room}; display: flex; flex-direction: column")>
            {(!phone).then(|| view! {
                <header style="flex: none; height: 78px; box-sizing: border-box; padding: 0 28px 0 14px; border-bottom: 2px solid var(--line); background: var(--paper); display: flex; align-items: center; gap: 6px">
                    <IconButton icon="chevron-left" label=t!("Về Main") kind="plain" size=46.0 glyph=27.0 w=2.8 on_press=move |_| s.go(Area::Main, None) />
                    <h1 style="margin: 0; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; font-size: 29px; line-height: 1.2">
                        {t!("Quà lên Level")}
                    </h1>
                </header>
            })}
            <div data-scroll style="flex: 1; min-height: 0; overflow: auto">
                <div style=format!("max-width: 960px; margin: 0 auto; padding: {pad}; box-sizing: border-box; color: var(--ink); font-family: Nunito, sans-serif")>
                    <div style=format!("display: grid; grid-template-columns: repeat(auto-fit, minmax(min(100%, 330px), 1fr)); gap: {gap}px")>
                        <NowCard />
                        <NextCard />
                    </div>
                    <Show when=yes!(no_isle)>
                        <div data-hue="yellow" style=format!("margin-top: {gap}px; padding: 12px 16px; border-radius: 20px; background: var(--tint); display: flex; flex-wrap: wrap; align-items: center; gap: 10px 14px; color: var(--tink)")>
                            <Coin size=34.0 />
                            <span style="flex: 1 1 200px; min-width: 0; font-size: 16px; line-height: 1.4; font-weight: 700; text-wrap: pretty">
                                {t!("Mở đảo rồi thì mỗi Level mới có thêm một hộp xu để tiêu ở Shop.")}
                            </span>
                            <Button label=t!("Mở đảo") icon="tree-palm" kind="color" hue="mint" on_press=move |_| s.open_isle(touch) />
                        </div>
                    </Show>
                    <div style="margin: 28px 0 14px; display: flex; flex-wrap: wrap; align-items: baseline; gap: 2px 12px">
                        <Head text=t!("Con đường quà") />
                        <span style="font-size: 16px; line-height: 1.4; font-weight: 700; color: var(--ink-2)">{txt!(count)}</span>
                    </div>
                    <p style="margin: -8px 0 16px; font-size: 16px; line-height: 1.45; color: var(--ink-2); text-wrap: pretty">
                        {t!("Tới Level nào thì quà ở đó là của bạn luôn, không hết hạn.")}
                    </p>
                    <Show when=yes!(can_fold)>
                        <div style="margin-bottom: 14px; display: flex">
                            <Button label=fold kind="soft" on_press=move |_| all.update(|a| *a = !*a) />
                        </div>
                    </Show>
                    <ol style="margin: 0; padding: 0; list-style: none">
                        <Each list=shown key=|_, r| r.level let:r>
                            <Step r=r now=now />
                        </Each>
                    </ol>
                    <p style="margin: 4px 0 0; font-size: 16px; line-height: 1.45; font-weight: 700; color: var(--ink-2); text-align: center; text-wrap: pretty">
                        {t!("Đi tiếp thì Level nào cũng có hộp xu, càng lên càng to.")}
                    </p>
                </div>
            </div>
        </section>
    }
}

/// Khung của hai thẻ đầu trang: nền nhạt, có tia sáng tỏa ra từ phía hình.
#[component]
fn Glow(hue: &'static str, label: &'static str, children: Children) -> impl IntoView {
    view! {
        <section data-hue=hue aria-label=label style="position: relative; min-width: 0; box-sizing: border-box; padding: 18px 20px 20px; border: 2px solid var(--edge); border-bottom-width: 7px; border-radius: 26px; background: var(--tint); overflow: hidden; display: flex; flex-wrap: wrap; align-items: center; gap: 14px 18px; color: var(--tink)">
            <span aria-hidden="true" style="position: absolute; left: 84px; top: 50%; width: 560px; height: 560px; margin: -280px 0 0 -280px; border-radius: 50%; background: repeating-conic-gradient(var(--halo) 0 10deg, transparent 10deg 30deg); -webkit-mask-image: radial-gradient(closest-side, #000 25%, transparent); mask-image: radial-gradient(closest-side, #000 25%, transparent)" />
            {children()}
        </section>
    }
}

#[component]
fn NowCard() -> impl IntoView {
    let s = State::here();
    let level = s.app.memo(|d, _| progress::level(d));
    let n = calc(move || level.with(|l| l.level));
    let left = calc(move || level.with(|l| t!("Còn {} XP tới Level {}", fmt::number(l.need - l.into), l.level + 1)));
    let part = calc(move || level.with(|l| l.into as f64 * 100.0 / l.need.max(1) as f64));
    let far = calc(move || level.with(|l| format!("{} / {} XP", fmt::number(l.into), fmt::number(l.need))));
    view! {
        <Glow hue="yellow" label=t!("Level của bạn")>
            <span style="position: relative; flex: none; width: 104px; height: 104px; display: flex; align-items: center; justify-content: center">
                <span aria-hidden="true" style="position: absolute; inset: 0">
                    <Icon icon="star" size=104.0 fill="var(--face)" stroke="var(--edge)" w=1.6 />
                </span>
                <span style="position: relative; padding-top: 7px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; font-size: 38px; line-height: 1; color: var(--hink)">
                    {txt!(n)}
                </span>
            </span>
            <div style="position: relative; flex: 1 1 170px; min-width: 0">
                <h2 style="margin: 0; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; font-size: 28px; line-height: 1.15">
                    "Level " {txt!(n)}
                </h2>
                <p style="margin: 2px 0 10px; font-size: 16px; line-height: 1.35; font-weight: 700">{txt!(left)}</p>
                <Meter label=left value=part hue="yellow" fill=true />
                <p style="margin: 6px 0 0; font-size: 14px; line-height: 1.3; font-weight: 700; font-variant-numeric: tabular-nums">{txt!(far)}</p>
            </div>
        </Glow>
    }
}

#[component]
fn NextCard() -> impl IntoView {
    let s = State::here();
    let next = ahead(s);
    let gifts = Memo::new(move |_| next.with(|x| x.gifts.clone()));
    let names = calc(move || next.with(|x| x.names()));
    let left = calc(move || next.with(|x| t!("Còn {} XP tới Level {}", fmt::number(x.left), x.level)));
    // Một món thì hình to. Hai món thì nhỏ lại để vẫn đứng cạnh nhau trên điện thoại.
    let pictures = move || {
        let gifts = gifts.get();
        let (wide, high) = if gifts.len() > 1 { (112, 82.0) } else { (150, 104.0) };
        gifts
            .into_iter()
            .map(|g| {
                view! {
                    <span style=format!("width: {wide}px; box-sizing: border-box; padding: 10px; border: 2px solid var(--edge); border-bottom-width: 6px; border-radius: 20px; background: var(--paper); animation: shop-float 3.4s ease-in-out infinite")>
                        <GiftArt gift=g high=high />
                    </span>
                }
            })
            .collect_view()
    };
    view! {
        <Glow hue="grape" label=t!("Quà sắp mở")>
            <span style="position: relative; flex: none; max-width: 100%; display: flex; flex-wrap: wrap; gap: 10px">
                {pictures}
            </span>
            <div style="position: relative; flex: 1 1 170px; min-width: 0">
                <span style="display: inline-flex; align-items: center; gap: 6px; padding: 5px 11px 5px 8px; border-radius: 999px; background: var(--face); color: var(--hink); font: 800 14px/1.2 Nunito, sans-serif">
                    <Icon icon="gift" size=16.0 fill="none" stroke="var(--hink)" w=2.6 />
                    {t!("Quà sắp mở")}
                </span>
                <h2 style="margin: 8px 0 4px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; font-size: 23px; line-height: 1.2; text-wrap: balance; overflow-wrap: anywhere">
                    <Each list=names key=|i, _| i let:x>
                        <span style="display: block">{txt!(x)}</span>
                    </Each>
                </h2>
                <p style="margin: 0; font-size: 16px; line-height: 1.35; font-weight: 700">{txt!(left)}</p>
            </div>
        </Glow>
    }
}

/// Một bậc: cái nút tròn trên đường, và thẻ quà bên cạnh.
#[component]
fn Step(r: Signal<Rung>, now: Memo<i64>) -> impl IntoView {
    let s = State::here();
    let phone = s.phone;
    let n = r.with_untracked(|r| r.level);
    // Bậc chia hết cho năm có món lớn, nên nút của nó to hơn.
    let big = n % 5 == 0;
    let (rail, gap, below, pad) = if phone { (50, 10, 14, "11px 12px 13px") } else { (66, 16, 18, "14px 18px 18px") };
    let (size, glyph) = match (phone, big) {
        (true, false) => (40, 19.0),
        (true, true) => (50, 25.0),
        (_, false) => (50, 24.0),
        (_, true) => (64, 32.0),
    };
    let done = Memo::new(move |_| r.with(|r| r.done));
    let here = Memo::new(move |_| now.get() == n);
    let walked = Memo::new(move |_| now.get() > n);
    let current = calc(move || here.get().then_some("step"));
    let road = calc(move || if walked.get() { "var(--face)" } else { "var(--line-2)" });
    let knob = calc(move || if done.get() { "yellow" } else { "gray" });
    let halo = calc(move || if here.get() { "0 0 0 6px var(--halo)" } else { "none" });
    let icon = calc(move || match (here.get(), done.get()) {
        (true, _) => "star",
        (_, true) => "check",
        _ if big => "gift",
        _ => "lock",
    }.to_owned());
    let fill = calc(move || if here.get() { "#ffffff" } else { "none" });
    let card = calc(move || match (here.get(), done.get()) {
        (true, _) => "border-color: var(--edge); background: var(--tint)",
        (_, true) => "border-color: var(--line-2); background: var(--paper)",
        _ => "border-color: var(--line); background: var(--soft)",
    });
    let state = calc(move || match (here.get(), done.get()) {
        (true, _) => t!("Bạn đang ở đây").to_owned(),
        (_, true) => t!("Đã mở").to_owned(),
        _ => t!("Còn {} XP", fmt::number(r.with(|r| r.left))),
    });
    // XP tăng thì chỉ dòng chữ ở trên đổi, hình quà không phải vẽ lại.
    let gifts = Memo::new(move |_| r.with(|r| (r.done, r.gifts.clone())));
    let bare = calc(move || gifts.with(|g| g.1.is_empty()));
    let tiles = move || {
        let (done, list) = gifts.get();
        list.into_iter().map(|g| view! { <GiftTile gift=g level=n done=done /> }).collect_view()
    };
    view! {
        <li aria-current=at!(current) style=format!("display: flex; gap: {gap}px")>
            <div aria-hidden="true" style=format!("position: relative; flex: none; width: {rail}px; display: flex; justify-content: center; align-items: flex-start")>
                <span data-hue="yellow" style=css!("position: absolute; left: 50%; top: 12px; bottom: -12px; width: 8px; margin-left: -4px; border-radius: 4px; background: {}", road) />
                <span data-hue=at!(knob) style=css!("position: relative; z-index: 1; width: {size}px; height: {size}px; box-sizing: border-box; border: 2px solid var(--edge); border-bottom-width: 6px; border-radius: 50%; background: var(--face); box-shadow: {}; display: flex; align-items: center; justify-content: center", halo)>
                    <Icon icon=icon size=glyph fill=fill stroke="var(--hink)" w=3.0 />
                </span>
            </div>
            <section data-hue="yellow" aria-label=format!("Level {n}") style=css!("flex: 1; min-width: 0; box-sizing: border-box; margin-bottom: {below}px; padding: {pad}; border-width: 2px 2px 6px; border-style: solid; border-radius: 22px; {}", card)>
                <div style="min-height: 34px; display: flex; flex-wrap: wrap; align-items: center; gap: 2px 10px">
                    <h3 style="flex: 1; margin: 0; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; font-size: 22px; line-height: 1.2; white-space: nowrap">
                        {format!("Level {n}")}
                    </h3>
                    <span style="font-size: 15px; line-height: 1.3; font-weight: 800; color: var(--ink-2)">{txt!(state)}</span>
                    <Show when=yes!(here)>
                        <span aria-hidden="true" style="margin: -6px 0 -2px">
                            <Zet size=46.0 mood="idle" />
                        </span>
                    </Show>
                </div>
                <Show when=yes!(bare)>
                    <p style="margin: 6px 0 0; font-size: 15px; line-height: 1.45; color: var(--ink-2); text-wrap: pretty">
                        {t!("Level này chỉ có xu, mà xu thì tính từ lúc bạn mở đảo.")}
                    </p>
                </Show>
                <div style="margin-top: 10px; display: flex; flex-wrap: wrap; gap: 9px">
                    {tiles}
                </div>
            </section>
        </li>
    }
}

#[component]
fn GiftTile(gift: Gift, level: i64, done: bool) -> impl IntoView {
    let s = State::here();
    let (phone, touch) = (s.phone, Frame::here().touch);
    let room = match gift {
        Gift::Coins(_) => "flex: 0 1 100px",
        _ if phone => "flex: 1 1 118px; max-width: 200px",
        Gift::Cover { .. } | Gift::Wall { .. } => "flex: 1 1 230px; max-width: 340px",
        Gift::Look(_) => "flex: 1 1 150px; max-width: 200px",
        _ => "flex: 1 1 134px; max-width: 190px",
    };
    let high = if phone { 72.0 } else { 84.0 };
    let hint = use_text(gift, done, phone);
    let hint = (!hint.is_empty()).then(|| view! { <span style="font: 800 13px/1.25 Nunito, sans-serif; color: var(--blue)">{hint}</span> });
    view! {
        <button type="button" on:click=move |_| s.open_gift(gift, level, done, touch) style=format!("{room}; min-width: 0; box-sizing: border-box; padding: 9px 9px 10px; border: 2px solid var(--line); border-bottom-width: 5px; border-radius: 17px; background: var(--paper); display: flex; flex-direction: column; align-items: stretch; gap: 5px; color: var(--ink); text-align: center; cursor: pointer")>
            <GiftArt gift=gift high=high />
            <span style="font: 800 15px/1.25 Nunito, sans-serif; text-wrap: balance; overflow-wrap: anywhere">{gift.name()}</span>
            {hint}
        </button>
    }
}
