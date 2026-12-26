//! Thám hiểm: chọn đội và độ dài, xem đội đang đi, rồi mở túi khi đội về.

use super::*;
use blitz_core::isle::{CURIOS, MEADOW_NAME};
use blitz_core::rules::trip_rule;

const LENS: [TripLen; 3] = [TripLen::Short, TripLen::Medium, TripLen::Long];
const SMALL: &str = "font: 700 14px/1.35 Nunito, sans-serif; color: var(--ink-2)";

/// "3 trên 10", rút gọn từ phần trăm.
fn odds(percent: usize) -> String {
    let by = (1..=percent).rev().find(|d| percent.is_multiple_of(*d) && 100_usize.is_multiple_of(*d)).unwrap_or(1);
    t!("{} trên {}", percent / by, 100 / by)
}

/// Viền và nền của một ô chọn được.
fn picked(on: bool) -> &'static str {
    if on { "border: 2px solid var(--blue); border-bottom-width: 5px; background: var(--pick)" } else { "border: 2px solid var(--line-2); border-bottom-width: 5px; background: var(--paper)" }
}

/// Những con của một chuyến, theo thứ tự nở.
fn crew_of(s: &Scene) -> Vec<Member> {
    let went = |m: &&Member| s.trip.as_ref().is_some_and(|t| t.crew.contains(&m.pet.id));
    s.pets.iter().filter(went).cloned().collect()
}

fn names_of(crew: &[Member]) -> String {
    all_of(&crew.iter().map(called).collect::<Vec<_>>())
}

/// Đội đứng cạnh nhau, đang vui.
#[component]
fn Crew(#[prop(into)] crew: Signal<Vec<Member>>, size: f64) -> impl IntoView {
    view! {
        <Each list=crew key=|_, m| m.pet.id.clone() let:m>
            <Buddy m=m mood="happy" size=size />
        </Each>
    }
}

/// Trang Thám hiểm: dải tranh của vùng, rồi bảng cử đội hoặc đội đang đi.
#[component]
pub(super) fn Road(v: Visit) -> impl IntoView {
    let energy = Memo::new(move |_| v.see(|s| s.energy));
    let away = Memo::new(move |_| v.see(|s| s.trip.is_some()));
    let home = calc(move || !away.get());
    let curios = CURIOS.map(|c| {
        let shade = calc(move || v.see(|s| !s.curios.contains(c.code)));
        view! { <Curio art=c.code shade=shade size=20.0 /> }
    });
    let h = if v.wide { 108.0 } else { 72.0 };
    let found = calc(move || t!("Đồ lạ: đã có {} trên {}", v.see(|s| s.curios.len()), CURIOS.len()));
    view! {
        <div style="position: relative; flex: none; color-scheme: light; color: var(--ink)">
            <PetLand h=h />
            <div style="position: absolute; left: 14px; top: 9px">
                <h4 style="margin: 0; font: 800 20px/1.15 'Baloo 2', Nunito, sans-serif">{t!(MEADOW_NAME)}</h4>
                <div role="img" aria-label=at!(found) style="margin-top: 5px; width: max-content; height: 28px; padding: 0 8px; border-radius: 10px; background: rgba(255,255,255,.88); display: flex; align-items: center; gap: 5px">
                    {curios.into_iter().collect_view()}
                </div>
            </div>
            <span style="position: absolute; right: 10px; top: 10px">
                <EnergyTag n=energy />
            </span>
        </div>
        <Show when=yes!(away)>
            <Away v=v />
        </Show>
        <Show when=yes!(home)>
            <Ready v=v />
        </Show>
    }
}

/// Đội đang ở ngoài, hoặc đã về và đợi ở cổng.
#[component]
fn Away(v: Visit) -> impl IntoView {
    let crew = Memo::new(move |_| v.see(crew_of));
    let title = calc(move || {
        let names = crew.with(|c| names_of(c));
        if v.see(|s| s.back) { t!("{names} về rồi", names) } else { t!("{names} đang đi", names) }
    });
    let line = calc(move || match v.trip_left() {
        Some(left) => t!("{}, về sau {}.", len_name(v.see(|s| s.trip.as_ref().map(|t| t.len).unwrap_or_default())), span(left)),
        None => t!("Đang đợi bạn ở cổng.").to_owned(),
    });
    view! {
        <div style="flex: 1; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 10px; text-align: center">
            <div style="display: flex; gap: 6px">
                <Crew crew=crew size=92.0 />
            </div>
            <h4 style=TITLE>{txt!(title)}</h4>
            <p style="margin: 0; font: 700 15px/1.35 Nunito, sans-serif; color: var(--ink-2)">{txt!(line)}</p>
        </div>
    }
}

/// Chọn ai đi, đi bao lâu.
#[component]
fn Ready(v: Visit) -> impl IntoView {
    let wide = v.wide;
    let pets = Memo::new(move |_| v.see(|s| s.pets.clone()));
    let team = Memo::new(move |_| v.team());
    let rule = calc(move || trip_rule(v.len.get()));
    let lack = Memo::new(move |_| rule.get().energy - v.see(|s| s.energy));
    let nobody = calc(move || team.with(Vec::is_empty));
    let can = calc(move || lack.get() <= 0 && !nobody.get());
    let line = calc(move || {
        if nobody.get() {
            t!("Con đang nhỡ chỉ đi Dạo được thôi.").to_owned()
        } else if can.get() {
            t!("Cử {} con đi, về sau {}.", team.with(Vec::len), span(rule.get().minutes))
        } else {
            t!("Còn thiếu {} năng lượng. Lúc nào đi cũng được.", lack.get())
        }
    });
    let send = move |_| {
        let first = !v.peek(|s| s.sent);
        v.play(Play::Send { len: v.len.get_untracked(), crew: team.get_untracked() }, move || {
            v.go(Where::Isle);
            if first {
                v.say.set(t!("Cửa hàng mở rồi đó."));
            }
        });
    };
    let (w, h, size) = if wide { (100, 102, 72.0) } else { (66, 78, 50.0) };
    let cols = if wide { "repeat(3, minmax(0, 1fr))" } else { "1fr" };
    let lens = LENS.map(|len| view! { <LenCard v=v len=len team=team /> });
    view! {
        <div role="group" aria-label=t!("Ai đi, chọn một tới ba con") style="flex: none; display: flex; gap: 6px">
            <Each list=pets key=|_, m| m.pet.id.clone() let:m>
                {
                let able = calc(move || m.with(|m| m.can_go(v.len.get())));
                let small = calc(move || m.with(|m| !m.can_go(TripLen::Short)));
                let on = calc(move || team.with(|t| m.with(|m| t.contains(&m.pet.id))));
                let name = calc(move || if small.get() { t!("Còn nhỏ").to_owned() } else { m.with(called) });
                let say = calc(move || match (able.get(), small.get()) {
                    (true, _) => m.with(called),
                    (_, true) => t!("{}, còn nhỏ", m.with(called)),
                    _ => t!("{}, chỉ đi dạo được", m.with(called)),
                });
                let look = calc(move || format!("{}; opacity: {}", picked(on.get()), if able.get() { "1" } else { ".6" }));
                view! {
                <button type="button" aria-pressed=at!(on) aria-label=at!(say) disabled=move || !able.get() on:click=move |_| v.toggle(m.with_untracked(|m| m.pet.id.clone()))
                    style=move || format!("width: {w}px; height: {h}px; box-sizing: border-box; padding: 2px 0 4px; border-radius: 14px; {}; display: flex; flex-direction: column; align-items: center; justify-content: space-between; font: 800 13px/1.2 Nunito, sans-serif; color: var(--ink); cursor: pointer", look.get())>
                    <Buddy m=m size=size />
                    <span style="max-width: 100%; overflow: hidden; text-overflow: ellipsis; white-space: nowrap">{txt!(name)}</span>
                </button>
                }
                }
            </Each>
        </div>
        <div role="radiogroup" aria-label=t!("Đi bao lâu") style=format!("display: grid; grid-template-columns: {cols}; gap: 7px")>
            {lens.into_iter().collect_view()}
        </div>
        <div style="margin-top: auto; min-height: 44px; display: flex; align-items: center; justify-content: space-between; gap: 10px">
            <p style="margin: 0 0 0 4px; font: 700 14px/1.3 Nunito, sans-serif; color: var(--ink-2)">{txt!(line)}</p>
            <Show when=yes!(can)>
                <Button label=t!("Cử đi") icon="compass" on_press=send />
            </Show>
        </div>
    }
}

/// Một độ dài: đi bao lâu, mang về gì, tốn mấy năng lượng.
#[component]
fn LenCard(v: Visit, len: TripLen, team: Memo<Vec<Id>>) -> impl IntoView {
    let rule = trip_rule(len);
    let wide = v.wide;
    let on = calc(move || v.len.get() == len);
    let coins = Memo::new(move |_| v.see(|s| team.with(|t| s.pay(len, t))));
    let tall = if wide { 106 } else { 47 };
    let gains = if wide {
        let coins = calc(move || t!("Mang về {} xu", coins.get()));
        view! {
            <span style=SMALL>{txt!(coins)}</span>
            <span style=SMALL>{t!("Đồ lạ: {}", odds(rule.find))}</span>
            <span style="margin-top: 4px">
                <EnergyTag n=rule.energy bare=true />
            </span>
        }
        .into_any()
    } else {
        let both = calc(move || t!("{} xu, đồ lạ {}", coins.get(), odds(rule.find)));
        view! {
            <span style="font: 700 13px/1.3 Nunito, sans-serif; color: var(--ink-2)">{txt!(both)}</span>
            <span style="position: absolute; right: 12px; top: 50%; transform: translateY(-50%)">
                <EnergyTag n=rule.energy bare=true />
            </span>
        }
        .into_any()
    };
    view! {
        <button type="button" role="radio" aria-checked=at!(on) on:click=move |_| v.len.set(len)
            style=move || format!("position: relative; min-height: {tall}px; box-sizing: border-box; padding: 5px 12px; border-radius: 14px; {}; display: flex; flex-direction: column; justify-content: center; gap: 1px; text-align: left; color: var(--ink); cursor: pointer", picked(on.get()))>
            <span style="font: 800 15px/1.3 Nunito, sans-serif">
                <span>{len_name(len)}</span>
                <span style="font-weight: 700; color: var(--ink-2)">{format!(", {}", span(rule.minutes))}</span>
            </span>
            {gains}
        </button>
    }
}

/// Đội đã về: mở túi ra xem.
#[component]
pub(super) fn Bag(v: Visit) -> impl IntoView {
    let trip = Memo::new(move |_| v.see(|s| s.trip.clone()).unwrap_or_default());
    let crew = Memo::new(move |_| v.see(crew_of));
    let title = calc(move || {
        let names = crew.with(|c| names_of(c));
        t!("{names} đã về", names)
    });
    let line = calc(move || t!("{} ở {}", len_name(trip.with(|t| t.len)), t!(MEADOW_NAME)));
    let code = calc(move || trip.with(|t| t.curio.clone().unwrap_or_default()));
    let found = move || trip.with(|t| t.curio.as_deref().and_then(isle::curio));
    let name = calc(move || found().map_or(t!("Một túi xu"), |c| t!(c.name)));
    let story = calc(move || match (found(), trip.with(|t| t.extra)) {
        (Some(c), _) => t!(c.line).to_owned(),
        (None, 0) => t!("Lần này chưa gặp đồ lạ.").to_owned(),
        (None, extra) => t!("Đồ lạ ở đây bạn có đủ rồi, nên túi thêm {} xu.", extra),
    });
    let coins = calc(move || trip.with(|t| format!("+{}", t.coins + t.extra)));
    // Nhặt được trứng thì quả trứng đứng cạnh đội, và trong thẻ có thêm một dòng.
    let egg = calc(move || trip.with(|t| t.egg.clone().unwrap_or_default()));
    let egg_line = calc(move || t!("Kèm một quả trứng {}!", egg.with(|sp| kind_name(sp))));
    let take = move |_| v.play(Play::Open { trip: trip.with_untracked(|t| t.id.clone()) }, move || v.go(Where::Isle));
    let (size, art) = if v.wide { (104.0, 92.0) } else { (80.0, 78.0) };
    view! {
        <section aria-label=t!("Mở túi") style="flex: 1; box-sizing: border-box; padding: 14px 14px 12px; border-radius: 16px; background: var(--sun); display: flex; flex-direction: column; align-items: center; gap: 8px; text-align: center">
            <div>
                <h4 style="margin: 0; font: 800 21px/1.15 'Baloo 2', Nunito, sans-serif">{txt!(title)}</h4>
                <p style=format!("margin: 2px 0 0; {SMALL}")>{txt!(line)}</p>
            </div>
            <div style="flex: 1; min-height: 0; display: flex; align-items: flex-end; justify-content: center; gap: 4px">
                <Crew crew=crew size=size />
                <Show when=yes!(egg)>
                    <span style="flex: none; animation: pg-pop .34s ease .2s both"><Pet sp=egg stage="egg" size=60.0 /></span>
                </Show>
            </div>
            <div data-hue="yellow" style="width: 100%; box-sizing: border-box; padding: 10px 14px 12px; border: 2px solid var(--edge); border-bottom-width: 6px; border-radius: 18px; background: var(--paper); display: flex; align-items: center; gap: 14px; text-align: left; animation: pg-pop .34s ease both">
                <Show when=yes!(code)>
                    <Curio art=code size=art />
                </Show>
                <div style="flex: 1; min-width: 0">
                    <p style="margin: 0; font: 800 17px/1.25 'Baloo 2', Nunito, sans-serif">{txt!(name)}</p>
                    <p style=format!("margin: 1px 0 8px; {SMALL}")>{txt!(story)}</p>
                    <Show when=yes!(egg)>
                        <p style="margin: 0 0 8px; font: 800 14px/1.35 Nunito, sans-serif">{txt!(egg_line)}</p>
                    </Show>
                    <CoinTag text=coins />
                </div>
            </div>
            <Button label=t!("Cất vào đảo") on_press=take />
        </section>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn odds_are_said_with_the_smallest_numbers() {
        assert_eq!(LENS.map(|l| odds(trip_rule(l).find)), ["1 trên 10", "3 trên 10", "1 trên 2"]);
    }
}
