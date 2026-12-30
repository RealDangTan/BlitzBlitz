//! Shop: đổi Xu lấy widget cho màn hình máy, đồ làm đẹp cho app và đồ cho đảo. Giá và luật nằm ở `core/src/shop.rs`.
use crate::prelude::*;
use super::levels::use_text;
use ::parts::Coin;
use blitz_core::act::Play;
use blitz_core::coins::{self, Purse};
use blitz_core::rewards::Gift;
use blitz_core::shop::{self, Ware};
use blitz_core::wire::{Go, WidgetGroup, WidgetKind};
use blitz_core::{TripLen, isle, rules};

const TABS: [(&str, &str); 5] = [("all", vi!("Tất cả")), ("dress", vi!("Làm đẹp")), ("widget", "Widget"), ("isle", vi!("Đảo")), ("mine", vi!("Của bạn"))];

/// Một nhóm món trên trang.
#[derive(Clone, PartialEq)]
struct Group {
    title: &'static str,
    note: String,
    /// Sạp hôm nay nằm trong một hộp riêng.
    stall: bool,
    wares: Vec<Ware>,
}

impl State {
    /// Làm một việc với cửa hàng rồi báo lại. Không có gì để báo thì `said` trống.
    fn trade(self, play: Play, said: String, then: impl FnOnce() + 'static) {
        spawn_local(async move {
            match self.app.act(Action::Isle(play)).await {
                Ok(_) => {
                    then();
                    if !said.is_empty() {
                        self.app.say(said);
                    }
                }
                Err(e) => self.app.say(e.0),
            }
        });
    }

    fn buy(self, w: Ware) {
        let code = w.good.code;
        self.trade(Play::Buy { item: code.into() }, String::new(), move || {
            self.react("jump");
            self.shop_got.set(Some(code));
        });
    }

    fn give_back(self, w: Ware) {
        let Some((id, paid)) = self.app.peek(|d| shop::to_return(d, w.good.code).map(|x| (x.id.clone(), x.paid))) else { return };
        let said = t!("Đã trả {}, nhận lại {} xu", t!(w.good.name), paid);
        self.trade(Play::GiveBack { decor: id }, said, move || {
            // Trả rồi thì widget đó thôi nằm trên màn hình.
            let on = w.widget().filter(|kind| self.app.local.with_untracked(|l| l.widget(*kind).on));
            if let Some(kind) = on {
                self.app.set_local(|l| l.change(kind, |w| w.on = false));
            }
        });
    }

    fn keep_good(self, w: Ware) {
        let name = t!(w.good.name);
        let (item, said) =
            if w.kept { (None, t!("Đã thôi giữ {name}", name)) } else { (Some(w.good.code.to_owned()), t!("Giữ {name} ở sạp cho tới khi bạn mua", name)) };
        self.trade(Play::Keep { item }, said, || {});
    }

    /// Mở đảo: ngay trong app trên điện thoại và tablet; trên máy tính thì đưa ra ngoài màn hình, kể cả khi nó đang thu nhỏ
    /// hay nép vào mép.
    pub(super) fn open_isle(self, touch: bool) {
        self.shop_got.set(None);
        if touch {
            self.app.go.set(Some(Go::Isle));
            return;
        }
        self.app.set_local(|l| {
            l.change(WidgetKind::Isle, |w| {
                w.turn_on();
                (w.fold, w.edge) = (false, None);
            });
        });
        self.app.say(t!("Đảo đang ở ngoài màn hình máy"));
    }

    pub(super) fn open_widgets(self) {
        self.shop_got.set(None);
        self.app.go.set(Some(Go::Settings("widget".into())));
    }

    /// Từ Cài đặt sang: đứng sẵn ở món đang hỏi tới.
    pub(super) fn watch_shop_calls(self) {
        Effect::new(move |_| {
            let Some(Go::Shop(code)) = self.app.go.get() else { return };
            self.app.go.set(None);
            self.go(Area::Shop, None);
            let dress = shop::DRESS.iter().map(|d| d.1.code);
            let goods = shop::WIDGETS.iter().map(|w| w.1.code).chain(dress).chain(isle::GOODS.iter().map(|g| g.code));
            if let Some(code) = goods.into_iter().find(|c| *c == code) {
                self.shop_tab.set("all");
                self.shop_pick.set(code);
            }
        });
    }
}

/// Các nhóm của một trang con. Nhóm trống thì không hiện.
fn groups(tab: &str, all: &[Ware], day_start: u8) -> Vec<Group> {
    let take = |f: &dyn Fn(&Ware) -> bool| all.iter().filter(|w| f(w)).copied().collect::<Vec<_>>();
    let widgets = WidgetGroup::ALL.map(|group| {
        let wares = take(&|w| w.widget().is_some_and(|kind| kind.group() == group));
        Group { title: group.label(), note: t!("Widget ngoài màn hình máy").into(), stall: false, wares }
    });
    // Món đang ở Sạp thì trang Tất cả chỉ bày một lần, ở Sạp.
    let shelf = |fits: fn(&Ware) -> bool, note: &str, whole: bool| {
        let wares = take(&|w| fits(w) && (whole || !w.sale));
        Group { title: wares.first().map_or("", Ware::kind), note: note.into(), stall: false, wares }
    };
    let dress = |whole| {
        [
            shelf(|w| matches!(w.thing, Some(Gift::Wall { .. })), t!("Nằm sau các cột của màn Tasks."), whole),
            shelf(|w| matches!(w.thing, Some(Gift::Cover { .. })), t!("Treo trên đầu trang Main."), whole),
            shelf(|w| matches!(w.thing, Some(Gift::Look(_))), t!("Áo mới cho những việc đang đếm ngày."), whole),
            shelf(|w| matches!(w.thing, Some(Gift::Icon { .. })), t!("Áo mới cho chính cái icon bạn bấm để mở app."), whole),
        ]
    };
    let isle = |whole| {
        [
            shelf(|w| w.thing.is_none(), t!("Đặt lên đảo của thú, mua mấy cái cũng được."), whole),
            shelf(|w| matches!(w.thing, Some(Gift::Wear(_))), t!("Mua một lần, con nào trên đảo cũng đeo được."), whole),
            shelf(|w| matches!(w.thing, Some(Gift::Egg(_))), t!("Hai loài này không nhặt được trứng lúc đi thám hiểm."), whole),
        ]
    };
    let list = match tab {
        "widget" => widgets.into(),
        "dress" => dress(true).into(),
        "isle" => isle(true).into(),
        "mine" => vec![Group { title: t!("Của bạn"), note: String::new(), stall: false, wares: take(&|w| w.have > 0 || w.is_mine()) }],
        _ => {
            let when = if day_start == 0 { t!("nửa đêm").to_owned() } else { t!("{day_start} giờ sáng", day_start) };
            let note = t!("Đổi lúc {when}. Lỡ món nào rồi cũng gặp lại.", when);
            let sale = Group { title: t!("Sạp hôm nay"), note, stall: true, wares: take(&|w| w.sale) };
            [sale].into_iter().chain(dress(false)).chain(isle(false)).chain(widgets).collect()
        }
    };
    list.into_iter().filter(|g| !g.wares.is_empty()).collect()
}

#[component]
pub(super) fn ShopPage() -> impl IntoView {
    let s = State::here();
    let (phone, touch) = (s.phone, Frame::here().touch);
    // Món nào máy này chưa dùng được thì không bày, kẻo người dùng tốn xu mà không thấy gì.
    let works = |w: &Ware| w.widget().is_none_or(|kind| !bridge::is_linux() && !(bridge::is_mac() && kind == WidgetKind::Music));
    let all = s.app.memo(move |d, clock| {
        let wares = s.app.local.with(|l| shop::wares(d, clock, &l.given));
        wares.into_iter().filter(works).collect::<Vec<_>>()
    });
    let purse = s.app.memo(|d, _| coins::purse(d));
    let coins = Memo::new(move |_| purse.with(Purse::left));
    let opened = s.app.memo(|d, _| d.isles.contains_key(isle::ISLE));
    let now = Memo::new(move |_| all.with(|all| all.iter().find(|w| w.good.code == s.shop_pick.get()).copied().unwrap_or(all[0])));
    let list = Memo::new(move |_| all.with(|all| groups(s.shop_tab.get(), all, s.app.clock.get().day_start)));
    let bare = calc(move || list.with(Vec::is_empty));
    let at = move || now.get_untracked();
    let use_now_it = move |_: ev::MouseEvent| {
        if let Some(gift) = at().thing {
            s.use_gift(gift, touch);
        }
    };
    let use_it = calc(move || now.get().thing.map_or("", |gift| use_now(gift, phone)).to_owned());
    let (room, pad, gap, sticky) = if phone { ("56px 0 0", "16px 14px 100px", 22, "100%") } else { ("0", "20px 34px 44px", 28, "max-content") };
    // Điện thoại: nút rộng theo chữ rồi chia nhau chỗ còn dư. Không đủ chỗ thì cả thanh cuộn ngang.
    let (grow, tab_pad, slide, least) = if phone { ("1 0 auto", 2.0, "overflow-x: auto; scrollbar-width: none; border-radius: 16px", "max-content") } else { ("none", 20.0, "", "0") };
    let tabs = move || {
        TABS.map(|(id, label)| {
            view! {
                <div style=format!("flex: {grow}; white-space: nowrap")>
                    <SegItem label=t!(label) icon="" hue="yellow" pad=tab_pad fill=phone on=calc(move || s.shop_tab.get() == id) on_press=move |_| s.shop_tab.set(id) />
                </div>
            }
        })
        .collect_view()
    };
    view! {
        <section aria-label="Shop" style=format!("position: absolute; inset: {room}; overflow: hidden; color-scheme: light; background: #17277a; font-family: Nunito, sans-serif")>
            <div data-scroll style="position: absolute; inset: 0; overflow: auto">
                <ShopStall phone=phone touch=touch now=now coins=coins opened=opened mood=s.mood on_zet=move |_| s.react("wave")
                    on_buy=move |_| s.buy(at()) on_back=move |_| s.give_back(at()) on_keep=move |_| s.keep_good(at())
                    use_text=use_it on_use=use_now_it on_isle=move |_| s.open_isle(touch) />
                <div style=format!("position: relative; padding: {pad}; box-sizing: border-box; background: linear-gradient(#17277a, #1b2f94 460px)")>
                    <div style=format!("position: sticky; top: 10px; z-index: 5; width: {sticky}; margin-bottom: {gap}px; {slide}")>
                        <div style=format!("min-width: {least}")>
                            <Segmented label=t!("Loại món") raised=true fill=phone>
                                {tabs()}
                            </Segmented>
                        </div>
                    </div>
                    <Each list=list key=|_, g| g.title let:g>
                        <Shelf g=g coins=coins />
                    </Each>
                    <Show when=yes!(bare)>
                        <div style="padding: 34px 20px; display: flex; flex-direction: column; align-items: center; gap: 12px; color: #dfe8fd; font-size: 18px; line-height: 1.4; font-weight: 700; text-align: center">
                            <Zet size=104.0 mood="idle" />
                            {t!("Mua món nào thì món đó về đây.")}
                        </div>
                    </Show>
                    <Sources purse=purse />
                </div>
            </div>
            {move || s.shop_got.get().map(|code| view! { <Got code=code /> })}
        </section>
    }
}

#[component]
fn Shelf(g: Signal<Group>, coins: Memo<i64>) -> impl IntoView {
    let s = State::here();
    let phone = s.phone;
    let (stall, title) = g.with_untracked(|g| (g.stall, g.title));
    let (gap, head, under, rows, cols) = if phone { (22, 24, 10, 18, 13) } else { (28, 28, 12, 24, 20) };
    let (frame, ink) = match (stall, phone) {
        (false, _) => ("", "#c9d8ff"),
        (_, true) => ("padding: 14px 14px 18px; border: 3px solid #ffd21f; border-radius: 28px; background: #2560f0", "#dfe8fd"),
        (_, false) => ("padding: 18px 24px 26px; border: 3px solid #ffd21f; border-radius: 28px; background: #2560f0", "#dfe8fd"),
    };
    let grid = match (stall, phone) {
        // Kéo ngang được, và chừa chỗ cho miếng dán bớt giá thò ra ngoài thẻ.
        (true, true) => "margin: -14px -14px -8px; padding: 14px 14px 8px; display: grid; grid-auto-flow: column; grid-auto-columns: 150px; justify-content: start; overflow-x: auto; scrollbar-width: none",
        (true, false) => "display: grid; grid-template-columns: repeat(3, minmax(0, 1fr))",
        (false, true) => "display: grid; grid-template-columns: repeat(2, minmax(0, 1fr))",
        (false, false) => "display: grid; grid-template-columns: repeat(4, minmax(0, 1fr))",
    };
    view! {
        <section aria-label=title style=format!("margin-bottom: {gap}px; {frame}")>
            <div style=format!("min-height: 44px; margin-bottom: {under}px; display: flex; flex-wrap: wrap; align-items: baseline; gap: 2px 14px")>
                <h2 style=format!("margin: 0; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; font-size: {head}px; line-height: 1.2; color: #ffffff")>
                    {title}
                </h2>
                <span style=format!("font-size: 16px; line-height: 1.4; font-weight: 700; color: {ink}")>{txt!(g.note)}</span>
            </div>
            <div data-scroll=(stall && phone).then_some("") style=format!("{grid}; gap: {rows}px {cols}px")>
                <Each list=sig!(g.wares) key=|_, w| w.good.code let:w>
                    {
                        let code = w.with_untracked(|w| w.good.code);
                        let rich = calc(move || coins.get() >= w.with(|w| w.price));
                        view! { <ShopCard w=w rich=rich phone=phone on=calc(move || s.shop_pick.get() == code) on_press=move |_| s.show_good(code) /> }
                    }
                </Each>
            </div>
        </section>
    }
}

/// Xu đến từ đâu, và mỗi nơi đã cho bao nhiêu. Nằm cuối trang, để ai mới vào cũng biết làm gì thì có xu.
#[component]
fn Sources(purse: Memo<Purse>) -> impl IntoView {
    let trip = |len| rules::trip_rule(len).coins;
    let rows = [
        (t!("Làm việc"), t!("Cứ {} XP thì được 1 xu, nên việc nào xong cũng có xu.", rules::XP_PER_COIN), sig!(purse.work)),
        (t!("Mỗi ngày có làm"), t!("Việc hay habit đầu tiên của ngày được thêm {} xu.", rules::DAY_COINS), sig!(purse.days)),
        (t!("Lên Level"), t!("Hộp xu của Level 2 có {} xu, và cứ lên là to thêm.", rules::level_box(2)), sig!(purse.levels)),
        (t!("Đi thám hiểm"), t!("Đội thú mang về {} tới {} xu mỗi chuyến.", trip(TripLen::Short), trip(TripLen::Long)), sig!(purse.trips)),
    ];
    let row = |(name, how, got): (&'static str, String, Signal<i64>)| {
        let sum = calc(move || format!("+{}", got.get()));
        let say = calc(move || t!("Đã có {} xu", got.get()));
        view! {
            <li style="min-width: 0; box-sizing: border-box; padding: 14px 16px; border: 2px solid #3f6ff0; border-radius: 20px; background: rgba(16, 26, 85, .4); display: flex; align-items: center; gap: 12px">
                <Coin size=34.0 />
                <span style="flex: 1; min-width: 0">
                    <span style="display: block; font: 800 18px/1.3 Nunito, sans-serif; color: #ffffff">{name}</span>
                    <span style="display: block; margin-top: 2px; font-size: 16px; line-height: 1.4; font-weight: 700; color: #c9d8ff; text-wrap: pretty">{how}</span>
                </span>
                <span role="img" aria-label=at!(say) style="flex: none; font: 800 18px/1 Nunito, sans-serif; color: #ffe270; font-variant-numeric: tabular-nums">{txt!(sum)}</span>
            </li>
        }
    };
    view! {
        <section aria-label=t!("Xu đến từ đâu?") style="margin-top: 12px">
            <h2 style="margin: 0; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; font-size: 26px; line-height: 1.2; color: #ffffff">
                {t!("Xu đến từ đâu?")}
            </h2>
            <p style="margin: 2px 0 12px; font-size: 16px; line-height: 1.4; font-weight: 700; color: #c9d8ff">
                {t!("Xu chỉ có được nhờ làm việc, không bán bằng tiền thật.")}
            </p>
            <ul style="margin: 0; padding: 0; list-style: none; display: grid; grid-template-columns: repeat(auto-fit, minmax(min(100%, 300px), 1fr)); gap: 12px">
                {rows.map(row).collect_view()}
            </ul>
        </section>
    }
}

impl State {
    /// Đưa một món lên bục. Đang cuộn xa thì đưa bục về lại tầm mắt.
    fn show_good(self, code: &'static str) {
        self.shop_pick.set(code);
        if let Some(b) = self.scroller() {
            let to = web_sys::ScrollToOptions::new();
            to.set_top(0.0);
            to.set_behavior(web_sys::ScrollBehavior::Smooth);
            b.scroll_to_with_scroll_to_options(&to);
        }
    }
}

/// Chữ của nút dùng món vừa có. Điện thoại không có màn hình ngoài để bật widget, nên widget ở đó không có nút này.
fn use_now(gift: Gift, phone: bool) -> &'static str {
    if phone && matches!(gift, Gift::Widget(_)) { "" } else { use_text(gift, true, phone) }
}

/// Màn mừng vừa mua xong.
#[component]
fn Got(code: &'static str) -> impl IntoView {
    let s = State::here();
    let (phone, touch) = (s.phone, Frame::here().touch);
    let (thing, name) = s.app.peek(|d| shop::ware(d, &s.app.now(), code)).map(|w| (w.thing, t!(w.good.name))).unwrap_or_default();
    let text = match thing {
        Some(Gift::Widget(_)) if phone => t!("Bật trong Cài đặt trên máy tính là widget hiện ngoài màn hình."),
        Some(Gift::Widget(_)) => t!("Bật trong Cài đặt là widget hiện ngoài màn hình."),
        Some(Gift::Wall { .. }) => t!("Treo lên là cả màn Tasks đổi cảnh."),
        Some(Gift::Cover { .. }) => t!("Nằm sẵn trong bảng Ảnh bìa ở trang Main."),
        Some(Gift::Look(_)) => t!("Mở một đếm ngày rồi vào Kiểu thẻ là thấy."),
        Some(Gift::Icon { .. }) => t!("Đổi luôn bây giờ, hoặc vào Cài đặt lúc nào cũng được."),
        Some(Gift::Wear(_)) => t!("Nằm sẵn trong Tủ đồ, con nào cũng đeo được."),
        Some(Gift::Egg(_)) => t!("Lần tới mở đảo, quả trứng này đợi sẵn để vào ổ."),
        Some(Gift::Coins(_)) | None => t!("Lần tới mở đảo, món này đợi sẵn ở bến."),
    };
    let use_text = thing.map_or(t!("Mở đảo"), |gift| use_now(gift, phone));
    if phone {
        back_closes(move |()| s.shop_got.set(None));
    }
    let on_use = move |_: ev::MouseEvent| match thing {
        Some(gift) => s.use_gift(gift, touch),
        None => s.open_isle(touch),
    };
    view! {
        <div style="position: absolute; inset: 0; z-index: 9; animation: bz-fade .16s ease">
            <ShopGot art=code title=name text=text use_text=use_text phone=phone on_done=move |_| s.shop_got.set(None)
                on_use={on_use} {..} style="height: 100%" />
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ware(widget: Option<WidgetKind>, sale: bool, have: usize) -> Ware {
        Ware { good: isle::GOODS[0], thing: widget.map(Gift::Widget), hue: Hue::Sky, price: 30, sale, kept: false, have, given: false, gift: None, gifted: false, nested: false }
    }

    #[test]
    fn a_good_on_the_stall_is_not_listed_twice_and_empty_groups_are_gone() {
        let all = [ware(Some(WidgetKind::Dice), false, 1), ware(None, true, 0), ware(None, false, 0)];
        let count = |tab| groups(tab, &all, 4).iter().map(|g| (g.stall, g.wares.len())).collect::<Vec<_>>();
        assert_eq!(count("all"), [(true, 1), (false, 1), (false, 1)]);
        assert_eq!(count("isle"), [(false, 2)]);
        assert_eq!(count("mine"), [(false, 1)]);
        assert!(groups("mine", &all[1..], 4).is_empty());
    }

    #[test]
    fn every_widget_for_sale_has_a_place_and_no_group_is_bare() {
        let all: Vec<_> = shop::WIDGETS.iter().map(|w| ware(Some(w.0), false, 0)).collect();
        let shown = groups("widget", &all, 4);
        assert_eq!(shown.iter().map(|g| g.wares.len()).sum::<usize>(), shop::WIDGETS.len());
        assert!(shown.iter().all(|g| !g.wares.is_empty() && !g.title.is_empty()));
    }
}
