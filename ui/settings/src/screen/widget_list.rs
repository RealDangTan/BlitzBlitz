//! Danh sách widget của trang Widget: ô tìm, khu "Có sẵn" với hàng chip lọc, rồi khu "Trong Shop". Máy tính và điện thoại
//! dùng chung.
//!
//! Thẻ nằm ở khu nào và có những chip nào đều tính từ `WidgetKind` và `core/src/shop.rs`, nên thêm một widget thì không phải
//! sửa gì ở đây.

use super::ui::Ui;
use super::widgets::Tile;
use crate::prelude::*;
use ::parts::Coin;
use blitz_core::coins;
use blitz_core::fmt::fold;
use blitz_core::wire::WidgetGroup;

impl WidgetPick {
    fn label(self) -> &'static str {
        match self {
            WidgetPick::All => t!("Tất cả"),
            WidgetPick::On => t!("Đang bật" @ "widget"),
            WidgetPick::Group(group) => group.label(),
        }
    }

    fn takes(self, kind: WidgetKind, on: bool) -> bool {
        match self {
            WidgetPick::All => true,
            WidgetPick::On => on,
            WidgetPick::Group(group) => kind.group() == group,
        }
    }
}

/// Các chip cho những widget này. Nhóm không có widget nào thì không có chip.
fn picks_for(kinds: &[WidgetKind]) -> Vec<WidgetPick> {
    let groups = WidgetGroup::ALL.into_iter().filter(|group| kinds.iter().any(|kind| kind.group() == *group));
    [WidgetPick::All, WidgetPick::On].into_iter().chain(groups.map(WidgetPick::Group)).collect()
}

/// Widget có khớp chữ đang tìm không. Khỏi cần gõ dấu; gõ nhiều từ thì từ nào cũng phải có, thứ tự không quan trọng.
fn fits(title: &str, text: &str, q: &str) -> bool {
    let here = fold(&format!("{title} {text}"));
    fold(q).split_whitespace().all(|word| here.contains(word))
}

#[component]
pub fn WidgetList(u: Ui) -> impl IntoView {
    let (st, phone) = (u.st, u.phone);
    let tiles = Memo::new(move |_| u.tiles());
    let q = Memo::new(move |_| st.widget_q.with(|q| q.trim().to_owned()));
    let idle = calc(move || q.with(String::is_empty));
    let picks = Memo::new(move |_| tiles.with(|all| picks_for(&all.iter().filter(|w| !w.sold).map(|w| w.kind).collect::<Vec<_>>())));
    // Bản điện thoại có ít nhóm hơn. Chip đã chọn mà ở đây không có thì coi như chưa chọn.
    let pick = Memo::new(move |_| {
        let pick = st.widget_pick.get();
        if picks.with(|all| all.contains(&pick)) { pick } else { WidgetPick::All }
    });
    // Đang tìm thì tìm trong mọi widget, chip lọc đợi ở ngoài.
    let list = move |sold: bool| {
        Memo::new(move |_| {
            let (q, pick) = (q.get(), pick.get());
            let keep = |w: &&Tile| match q.is_empty() {
                true => w.sold == sold && (sold || pick.takes(w.kind, w.on)),
                false => w.sold == sold && fits(w.title, w.text, &q),
            };
            let mut out: Vec<Tile> = tiles.with(|all| all.iter().filter(keep).cloned().collect());
            out.sort_by_key(|w| WidgetGroup::ALL.iter().position(|group| *group == w.kind.group()));
            out
        })
    };
    let (free, shop) = (list(false), list(true));
    let has_shop = calc(move || !shop.with(Vec::is_empty));
    let has_free = calc(move || idle.get() || !free.with(Vec::is_empty));
    let none = calc(move || !has_free.get() && !has_shop.get());
    // Chỉ chip "Đang bật" mới có lúc trống.
    let bare = calc(move || idle.get() && free.with(Vec::is_empty));
    let missed = calc(move || t!("Không có widget nào khớp “{}”", q.get()));
    let purse = u.app.memo(|d, _| coins::purse(d).left());
    let purse_said = calc(move || t!("Bạn có {} xu", purse.get()));
    let head = move |title: &'static str, list: Memo<Vec<Tile>>| {
        view! {
            <div style="display: flex; align-items: center; gap: 10px">
                <h3 style="margin: 0; font-size: 20px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.15">{title}</h3>
                <CountBadge n=calc(move || list.with(Vec::len).to_string()) />
            </div>
        }
    };
    let grid = move |list: Memo<Vec<Tile>>| {
        view! {
            <div style="display: grid; grid-template-columns: repeat(auto-fill, minmax(min(300px, 100%), 1fr)); gap: 14px">
                <Each list=list key=|_, w| w.kind let:w>
                    <WidgetCard phone=phone title=calc(move || w.with(|w| w.title.to_owned())) text=calc(move || w.with(|w| w.text.to_owned())) art=sig!(w.kind) on=sig!(w.on) places=sig!(w.places) can_tune=sig!(w.can_tune) price=sig!(w.price) gift=sig!(w.gift) on_shop=sig!(w.shop) on_toggle=sig!(w.toggle) on_tune=sig!(w.tune) />
                </Each>
            </div>
        }
    };
    view! {
        <SearchField hint=t!("Tìm widget") value=st.widget_q on_text=move |s: String| st.widget_q.set(s) />
        <Show when=yes!(none)>
            <div role="status" style="padding: 40px 12px; display: flex; flex-direction: column; align-items: center; gap: 14px; text-align: center">
                <p style="margin: 0; font: 800 17px/1.4 Nunito, sans-serif; overflow-wrap: anywhere">{txt!(missed)}</p>
                <Button label=t!("Xóa chữ tìm") icon="x" kind="soft" on_press=On::from(move |_| st.widget_q.set(String::new())) />
            </div>
        </Show>
        <Show when=yes!(has_free)>
            <section style="display: flex; flex-direction: column; gap: 12px">
                {head(t!("Có sẵn"), free)}
                <Show when=yes!(idle)>
                    <div role="group" aria-label=t!("Lọc widget") style="display: flex; flex-wrap: wrap; gap: 8px">
                        <Each list=picks key=|i, _| i let:p>
                            <Chip label=calc(move || p.get().label().to_owned()) icon="" on=calc(move || p.get() == pick.get()) on_press=On::from(move |_| st.widget_pick.set(p.get_untracked())) />
                        </Each>
                    </div>
                </Show>
                <Show when=yes!(bare)>
                    <p style="margin: 0; padding: 18px 4px; font: 700 15px/1.4 Nunito, sans-serif; color: var(--ink-mid)">
                        {t!("Chưa có widget nào đang bật. Bấm “Tất cả” rồi chọn một cái bạn thích.")}
                    </p>
                </Show>
                {grid(free)}
            </section>
        </Show>
        <Show when=yes!(has_shop)>
            <section style="display: flex; flex-direction: column; gap: 12px">
                <div>
                    <div style="display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 6px 14px">
                        {head(t!("Trong Shop"), shop)}
                        <span style="display: flex; align-items: center; gap: 7px; font: 800 15px/1.3 Nunito, sans-serif">
                            <Coin size=22.0 />
                            <span>{txt!(purse_said)}</span>
                        </span>
                    </div>
                    <p style="margin: 4px 0 0; font: 700 15px/1.4 Nunito, sans-serif; color: var(--ink-mid)">
                        {t!("Đồ cho vui, mua bằng xu. Xong việc là bạn có thêm xu.")}
                    </p>
                </div>
                {grid(shop)}
            </section>
        </Show>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use blitz_core::shop;

    #[test]
    fn a_widget_is_found_by_name_or_words_without_marks() {
        let found = |q| fits("Lịch tháng", "Lịch tháng nhỏ, bấm một ngày để xem việc hôm đó.", q);
        assert!(["", "  ", "lịch", "LICH THANG", "thang lich", "viec hom do", "ngày"].into_iter().all(found));
        assert!(!["lich tuan", "xu", "lichthang"].into_iter().any(found));
    }

    #[test]
    fn chips_follow_the_widgets_they_filter() {
        assert_eq!(picks_for(&[]), [WidgetPick::All, WidgetPick::On]);
        let few = picks_for(&[WidgetKind::Jar, WidgetKind::Now, WidgetKind::Three]);
        assert_eq!(few[2..], [WidgetPick::Group(WidgetGroup::Focus), WidgetPick::Group(WidgetGroup::Proud)]);
        // Bốn widget của nhóm này đều bán trong Shop, nên khu "Có sẵn" không có chip của nó.
        let free: Vec<_> = WidgetKind::ALL.into_iter().filter(|kind| shop::good(*kind).is_none()).collect();
        assert!(!picks_for(&free).contains(&WidgetPick::Group(WidgetGroup::Calm)));
    }

    #[test]
    fn each_widget_is_under_one_group_chip() {
        for kind in WidgetKind::ALL {
            let chips = picks_for(&[kind]);
            assert_eq!(chips.iter().filter(|p| matches!(p, WidgetPick::Group(_)) && p.takes(kind, false)).count(), 1, "{kind:?}");
            assert!(WidgetPick::All.takes(kind, false) && WidgetPick::On.takes(kind, true) && !WidgetPick::On.takes(kind, false));
        }
    }
}
