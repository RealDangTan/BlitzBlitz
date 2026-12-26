//! Trang đảo: hòn đảo, và phần nằm dưới nó đổi theo thứ đang chọn.

use super::*;
use blitz_core::isle::{Course, FOODS};
use blitz_core::rules::{MEALS_TO_GROW, NEST_ENERGY, NEST_MINUTES, PLOTS_FREE};
use std::collections::HashMap;
use std::time::Duration;

/// Những chỗ thú đứng chơi, chừa cửa căn nhà nhỏ. Mỗi con một chỗ, lâu lâu lại rủ nhau đổi chỗ.
const SPOTS: [(f64, f64); 14] =
    [(66.0, 68.0), (34.0, 70.0), (55.0, 86.0), (22.0, 80.0), (77.0, 80.0), (44.0, 79.0), (32.0, 90.0), (16.0, 68.0), (67.0, 90.0), (86.0, 70.0), (56.0, 74.0), (45.0, 67.0), (78.0, 90.0), (24.0, 70.0)];
/// Cứ bấy nhiêu mili giây thì có một con đi sang chỗ khác, và đi mất bao lâu.
const STROLL: u64 = 6500;
const WALK: u64 = 2500;

/// Một con đang đứng ở chỗ thứ mấy, quay mặt về bên trái không, có đang đi không.
#[derive(Clone, Copy, Default, PartialEq)]
struct Stand {
    spot: usize,
    left: bool,
    walk: bool,
}

type Stands = RwSignal<HashMap<Id, Stand>>;

/// Chỗ của từng con. Con chưa có chỗ thì lấy chỗ trống đầu tiên, hết chỗ thì đứng chung.
fn seats(ids: &[Id], stands: &HashMap<Id, Stand>) -> Vec<Stand> {
    let mut taken: Vec<usize> = ids.iter().filter_map(|id| stands.get(id)).map(|s| s.spot).collect();
    let find = |(i, id): (usize, &Id)| {
        stands.get(id).copied().unwrap_or_else(|| {
            let spot = (0..SPOTS.len()).find(|n| !taken.contains(n)).unwrap_or(i % SPOTS.len());
            taken.push(spot);
            Stand { spot, left: i % 2 == 1, walk: false }
        })
    };
    ids.iter().enumerate().map(find).collect()
}

const KIND: &str = "font: 700 15px/1.2 Nunito, sans-serif; color: var(--ink-2)";
const LINE: &str = "margin: 3px 0 0; font: 700 14px/1.35 Nunito, sans-serif; color: var(--ink-2)";
const HINT: &str = "font: 700 15px/1.35 Nunito, sans-serif; color: var(--ink-2)";

/// Con này đang ở trong căn nhà nhỏ. Con chưa có tên thì còn đứng ngoài đợi được đặt tên.
fn indoors(s: &Scene, m: &Member) -> bool {
    !m.pet.name.is_empty() && s.house.as_ref().is_some_and(|h| h.pet == m.pet.id)
}

fn crew_of(s: &Scene) -> &[Id] {
    s.trip.as_ref().map_or(&[], |t| &t.crew)
}

/// Những con đang đi chơi quanh đảo, không kể đội thám hiểm và con ở nhà.
fn free(s: &Scene) -> Vec<Id> {
    s.pets.iter().filter(|m| !indoors(s, m) && !crew_of(s).contains(&m.pet.id)).map(|m| m.pet.id.clone()).collect()
}

/// Những con đang ở đảo. Đội vừa về thì đứng cạnh cổng và còn đeo túi.
fn folk(v: Visit, stands: Stands) -> Vec<Folk> {
    let picked = v.who().map(|m| m.pet.id);
    let step = if v.wide { 15.0 } else { 22.0 };
    v.see(|s| {
        let ids = free(s);
        let places = stands.with(|all| seats(&ids, all));
        let one = |m: &Member| {
            let seat = crew_of(s).iter().position(|id| *id == m.pet.id);
            let stand = ids.iter().position(|id| *id == m.pet.id).map(|i| places[i]);
            let at = match (seat, stand) {
                (Some(n), _) if s.back => (14.0 + n as f64 * step, 63.0 + n as f64 * 5.0),
                (None, Some(stand)) => SPOTS[stand.spot],
                _ => return None,
            };
            Some(Folk {
                id: m.pet.id.clone(),
                name: called(m),
                sp: m.pet.sp.clone(),
                stage: m.stage(),
                form: m.pet.form.clone(),
                wear: m.pet.wear.clone(),
                at,
                flip: stand.is_some_and(|s| s.left),
                walk: stand.is_some_and(|s| s.walk),
                bag: seat.is_some(),
                picked: picked.as_ref() == Some(&m.pet.id),
                fresh: m.pet.name.is_empty(),
            })
        };
        s.pets.iter().filter_map(one).collect()
    })
}

/// Lâu lâu một con đi sang chỗ trống khác. Con đang được chọn thì đứng yên.
fn stroll(v: Visit, stands: Stands) {
    if calm_motion() || v.edit.get_untracked() {
        return;
    }
    let picked = untrack(|| v.who()).map(|m| m.pet.id);
    let ids = v.peek(free);
    let now = stands.with_untracked(|all| seats(&ids, all));
    let any = |n: usize| ((js_sys::Math::random() * n as f64) as usize).min(n.saturating_sub(1));
    let open: Vec<usize> = (0..SPOTS.len()).filter(|n| now.iter().all(|s| s.spot != *n)).collect();
    let who = any(ids.len());
    let (Some(id), Some(to)) = (ids.get(who).filter(|id| picked.as_ref() != Some(*id)).cloned(), open.get(any(open.len())).copied()) else { return };
    let left = SPOTS[to].0 < SPOTS[now[who].spot].0;
    stands.update(|all| {
        all.retain(|id, _| ids.contains(id));
        // Ghi luôn chỗ của các con khác, để con này rời đi thì không ai bị xếp lại.
        ids.iter().zip(&now).for_each(|(id, s)| _ = all.insert(id.clone(), Stand { walk: false, ..*s }));
        all.insert(id.clone(), Stand { spot: to, left, walk: true });
    });
    let stop = move || {
        stands.try_update(|all| all.values_mut().for_each(|s| s.walk = false));
    };
    set_timeout(stop, Duration::from_millis(WALK));
}

fn hut(v: Visit) -> Option<Hut> {
    v.see(|s| {
        let (m, h) = (s.resident().filter(|m| indoors(s, m))?, s.house.as_ref()?);
        Some(Hut {
            name: called(m),
            sp: m.pet.sp.clone(),
            stage: m.stage(),
            form: m.pet.form.clone(),
            wear: m.pet.wear.clone(),
            mood: if h.asleep { "ngu" } else { h.mood() },
            away: h.away,
        })
    })
}

/// Những món đang đứng trên đảo. Món đang được dời thì đứng ở chỗ tay đang giữ.
fn items(v: Visit) -> Vec<Placed> {
    let drag = v.drag.get();
    let one = |d: &Decor| {
        let kept = d.at?;
        let at = drag.as_ref().filter(|(id, _)| *id == d.id).map_or(kept, |(_, at)| *at);
        Some(Placed { id: d.id.clone(), item: d.item.clone(), at })
    };
    v.see(|s| s.decor.iter().filter_map(one).collect())
}

/// Zét nói gì. Chỉ nói khi dưới đảo không có gì để bấm.
fn zet_says(v: Visit, under: Under) -> &'static str {
    match under {
        Under::First => t!("Chào bạn."),
        Under::Nothing if !v.say.get().is_empty() => v.say.get(),
        Under::Nothing => v.see(|s| {
            if s.calm() {
                t!("Đảo ổn rồi.")
            } else if s.back {
                t!("Đội về rồi kìa.")
            } else if s.pets.iter().any(|m| m.pet.name.is_empty()) {
                t!("Có con vừa nở kìa.")
            } else {
                ""
            }
        }),
        _ => "",
    }
}

#[component]
pub(super) fn Home(v: Visit) -> impl IntoView {
    let under = Memo::new(move |_| v.under());
    let is = move |what: Under| move || under.get() == what;
    let open = Memo::new(move |_| under.get() != Under::First);
    let edit = v.edit;
    let h = calc(move || match under.get() {
        Under::Nothing => TALL,
        some => TALL - some.tall(v.wide) - 8.0,
    });

    let gate_say = calc(move || match v.see(|s| (s.trip.is_some(), s.back)) {
        (_, true) => t!("Đội về rồi, mở túi").to_owned(),
        (true, _) => t!("Đội đang đi").to_owned(),
        _ => t!("Cổng đi thám hiểm").to_owned(),
    });
    let gate_tag = calc(move || match v.trip_left() {
        Some(left) if !edit.get() => t!("Về sau {}", rough(left)),
        _ => String::new(),
    });
    let eggs = Memo::new(move |_| v.see(|s| s.eggs.len()));
    let nest_tag = calc(move || match (v.nest_left(), under.get()) {
        (_, Under::Edit | Under::Name) => String::new(),
        (Some(left), _) => t!("Nở sau {}", rough(left)),
        (None, Under::Nothing) if eggs.get() > 0 => t!("Có {} trứng", eggs.get()),
        _ => String::new(),
    });
    let mood = calc(move || if !open.get() || v.see(|s| s.back) { "wave" } else { "idle" });
    let zet = calc(move || matches!(under.get(), Under::First | Under::Nothing | Under::Edit));
    let say = Memo::new(move |_| zet_says(v, under.get()).to_owned());

    let stands: Stands = RwSignal::default();
    if let Ok(run) = set_interval_with_handle(move || stroll(v, stands), Duration::from_millis(STROLL)) {
        on_cleanup(move || run.clear());
    }

    let on_pet = move |id: Id| {
        let m = v.peek(|s| s.member(&id).cloned());
        let packed = v.peek(|s| s.back && s.trip.as_ref().is_some_and(|t| t.crew.contains(&id)));
        let again = v.pick.with_untracked(|p| *p == Pick::Pet(id));
        match m {
            _ if packed => v.go(Where::Bag),
            Some(m) if !again || m.pet.name.is_empty() => v.pick_pet(&m),
            _ => v.go(Where::Isle),
        }
    };
    let on_item = move |id: Id| {
        if edit.get_untracked() {
            v.held.set(Some(id));
        }
    };
    // Đang sắp đồ thì cổng và ổ không bấm được, để bấm hụt một món không bị đưa sang trang khác.
    let on_gate = move |_| {
        if edit.get_untracked() {
            return;
        }
        match v.peek(|s| (s.back, s.can_go())) {
            (true, _) => v.go(Where::Bag),
            (_, true) => v.go(Where::Trip),
            _ => {
                v.go(Where::Isle);
                v.say.set(t!("Đợi nó cao thêm chút rồi đi."));
            }
        }
    };
    let on_nest = move |_| {
        if !edit.get_untracked() && v.peek(|s| s.nest.is_none() && !s.eggs.is_empty()) {
            v.go(Where::Isle);
            v.pick.set(Pick::Nest);
        }
    };
    let on_zet = move |_| v.say.update(|s| *s = if s.is_empty() { t!("Chào bạn.") } else { "" });

    let tags = calc(move || open.get() && !matches!(under.get(), Under::Edit | Under::Name));
    let energy = Memo::new(move |_| v.see(|s| s.energy));
    let has_coins = calc(move || open.get() && !edit.get() && v.see(|s| s.sent));
    let coins = Memo::new(move |_| v.see(|s| s.coins).to_string());
    let can_edit = calc(move || under.get() == Under::Nothing && v.see(|s| !s.decor.is_empty()));
    view! {
        <PetIsle w=v.w() h=h folk=Memo::new(move |_| folk(v, stands)) items=Memo::new(move |_| items(v))
            hut=Memo::new(move |_| hut(v)) blooms=calc(move || v.see(|s| s.blooms)) on_hut=move |_| v.go(Where::House)
            plots=calc(move || v.scene.with(|s| s.as_ref().map_or(PLOTS_FREE, |s| s.plots))) edit=edit held=v.held open=open
            gate_say=gate_say gate_tag=gate_tag nest_tag=nest_tag
            egg=calc(move || v.see(|s| s.nest.as_ref().map(|p| p.sp.clone()).unwrap_or_default()))
            zet=zet zet_mood=mood say=say
            on_pet=on_pet on_item=on_item on_move=move |to: (Id, (f64, f64))| v.drag.set(Some(to)) on_drop=move |()| v.drop_item()
            on_gate=on_gate on_nest=on_nest on_zet=on_zet>
            <Show when=yes!(tags)>
                <span style="position: absolute; left: 10px; top: 10px; z-index: 112">
                    <EnergyTag n=energy />
                </span>
            </Show>
            <Show when=yes!(has_coins)>
                <span style="position: absolute; right: 10px; top: 10px; z-index: 112">
                    <CoinTag text=coins />
                </span>
            </Show>
            <Show when=yes!(can_edit)>
                <span style="position: absolute; left: 10px; bottom: 10px; z-index: 112">
                    <Button label=t!("Sắp đồ") kind="soft" icon="hand" on_press=move |_| { v.go(Where::Isle); edit.set(true) } />
                </span>
            </Show>
            <Show when=yes!(edit)>
                <span style="position: absolute; right: 10px; top: 10px; z-index: 112">
                    <Button label=t!("Xong") icon="check" on_press=move |_| v.go(Where::Isle) />
                </span>
            </Show>
        </PetIsle>
        <Show when=is(Under::First)>
            <FirstEgg v=v />
        </Show>
        <Show when=is(Under::Name)>
            <Naming v=v />
        </Show>
        <Show when=is(Under::Baby)>
            <Baby v=v />
        </Show>
        <Show when=is(Under::Adult)>
            <Adult v=v />
        </Show>
        <Show when=is(Under::Nest)>
            <Nest v=v />
        </Show>
        <Show when=is(Under::Edit)>
            <Tray v=v />
        </Show>
    }
}

/// Lần đầu mở đảo: chọn một trong hai quả trứng.
#[component]
fn FirstEgg(v: Visit) -> impl IntoView {
    let (dir, gap, side, size) = if v.wide { ("row", 8, "left", 80.0) } else { ("column", 2, "center", 92.0) };
    let look = format!("box-sizing: border-box; padding: 8px 10px; border: 2px solid var(--line-2); border-bottom-width: 5px; border-radius: 16px; background: var(--paper); display: flex; flex-direction: {dir}; align-items: center; justify-content: center; gap: {gap}px; color: var(--ink); text-align: {side}; cursor: pointer");
    let egg = move |s: &'static isle::Species| {
        view! {
            <button type="button" on:click=move |_| v.play(Play::Start { sp: s.code.to_owned() }, || {}) style=look.clone()>
                <Pet sp=s.code stage="egg" size=size />
                <span style="display: block; min-width: 0">
                    <span style="display: block; font: 800 17px/1.25 'Baloo 2', Nunito, sans-serif">{t!(s.name)}</span>
                    {v.wide.then(|| view! { <span style="display: block; margin-top: 2px; font: 700 14px/1.35 Nunito, sans-serif; color: var(--ink-2)">{t!(s.line)}</span> })}
                </span>
            </button>
        }
    };
    view! {
        <section aria-label=t!("Chọn trứng") style="flex: 1; display: flex; flex-direction: column; gap: 8px">
            <div style="padding: 0 4px">
                <h4 style=TITLE>{t!("Hai quả trứng trôi vào bờ")}</h4>
                <p style=format!("margin: 0; {HINT}")>{t!("Chọn một quả, nó nở ngay.")}</p>
            </div>
            <div style="flex: 1; display: grid; grid-template-columns: 1fr 1fr; gap: 10px">
                {isle::FIRST_EGGS.into_iter().filter_map(isle::species).map(egg).collect_view()}
            </div>
        </section>
    }
}

/// Con vừa nở, chưa có tên.
#[component]
fn Naming(v: Visit) -> impl IntoView {
    let title = calc(move || t!("{} vừa nở!", v.who().map_or("", |m| kind_name(&m.pet.sp))));
    let save = move || {
        let name = v.name.get_untracked().trim().to_owned();
        if let Some(m) = untrack(|| v.who()).filter(|_| !name.is_empty()) {
            let id = m.pet.id.clone();
            v.run(Action::Save(vec![blitz_core::Pet { name, ..m.pet }.into()]), move || {
                // Con đang ở nhà thì vào nhà với nó luôn.
                if v.peek(|s| s.house.as_ref().is_some_and(|h| h.pet == id)) {
                    v.go(Where::House);
                }
            });
        }
    };
    let key = move |e: ev::KeyboardEvent| {
        if e.key() == "Enter" && !e.is_composing() {
            save();
        }
    };
    let name = v.name;
    view! {
        <section aria-label=t!("Đặt tên") style="padding: 0 4px; animation: pg-in .24s ease both">
            <h4 style=TITLE>{txt!(title)}</h4>
            <p aria-hidden="true" style=format!("margin: 0 0 7px; {HINT}")>{t!("Bạn gọi nó là gì?")}</p>
            <div style="display: flex; gap: 8px">
                <input aria-label=t!("Bạn gọi nó là gì?") maxlength="16" autocomplete="off" prop:value=txt!(name) on:input=move |e| name.set(event_target_value(&e)) on:keydown=key style="flex: 1; min-width: 0; height: 44px; box-sizing: border-box; padding: 0 14px; border: 2px solid var(--line-2); border-radius: 14px; background: var(--paper); font: 800 16px/1.2 Nunito, sans-serif; color: var(--ink)" />
                <Button label=t!("Đặt tên") on_press=move |_| save() />
            </div>
        </section>
    }
}

/// Mời con đang được chọn vào nhà. Con đang ở nhà thì ra đảo chơi.
#[component]
fn AskIn(v: Visit, who: Memo<Member>) -> impl IntoView {
    let ask = move |_| v.play(Play::Invite { pet: who.with_untracked(|m| m.pet.id.clone()) }, move || v.go(Where::House));
    view! { <Button label=t!("Mời vào nhà") kind="color" hue="mint" on_press=ask /> }
}

/// Con chưa lớn đang ở ngoài đảo. Cho ăn món ngon ở đây cũng lớn, thành dạng Gốc.
#[component]
fn Baby(v: Visit) -> impl IntoView {
    let who = Memo::new(move |_| v.who().unwrap_or_default());
    let name = calc(move || who.with(called));
    let kind = calc(move || t!("{}, còn nhỏ", who.with(|m| kind_name(&m.pet.sp))));
    let left = calc(move || who.with(Member::treats_left));
    let can = Memo::new(move |_| v.see(|s| s.energy > 0) && left.get() > 0);
    let line = calc(move || {
        let (n, all) = (who.with(|m| m.meals), MEALS_TO_GROW);
        match () {
            () if left.get() == 0 => t!("Hôm nay ăn đủ món ngon rồi.").to_owned(),
            () if can.get() => t!("Ăn {n} trên {all} lần là lớn", n, all),
            () => t!("Hết năng lượng. Khi nào có thì cho ăn tiếp.").to_owned(),
        }
    });
    let bites = calc(move || {
        let n = who.with(|m| m.meals);
        (0..MEALS_TO_GROW).map(|i| i < n).collect::<Vec<_>>()
    });
    // Mỗi lần một món ngon khác, theo số món nó đã ăn.
    let feed = move |_| {
        let (pet, n) = who.with_untracked(|m| (m.pet.id.clone(), m.meals));
        let treats: Vec<_> = FOODS.iter().filter(|f| f.course == Course::Treat).collect();
        v.play(Play::Feed { pet, food: treats[n % treats.len()].code.to_owned() }, || {});
    };
    view! {
        <section aria-label=at!(name) style=PANEL>
            <div style="min-width: 0">
                <h4 style=TITLE>
                    <span>{txt!(name)}</span>
                    " "
                    <span style=KIND>{txt!(kind)}</span>
                </h4>
                <div aria-hidden="true" data-hue="mint" style="margin-top: 7px; display: flex; gap: 5px">
                    <Each list=bites key=|i, _| i let:ate>
                        {
                        let look = calc(move || if ate.get() { "border: 2px solid var(--edge); background: var(--fill)" } else { "border: 2px solid var(--line-2); background: var(--paper)" });
                        view! { <span style=css!("width: 20px; height: 20px; box-sizing: border-box; border-radius: 50%; {}", look) /> }
                        }
                    </Each>
                </div>
                <p role="status" style="margin: 5px 0 0; font: 700 14px/1.3 Nunito, sans-serif; color: var(--ink-2)">{txt!(line)}</p>
            </div>
            <div style="display: flex; align-items: center; gap: 8px">
                <AskIn v=v who=who />
                <Show when=yes!(can)>
                    <Button label=t!("Cho ăn") kind="soft" on_press=feed />
                    <EnergyTag n=1i64 bare=true />
                </Show>
            </div>
        </section>
    }
}

#[component]
fn Adult(v: Visit) -> impl IntoView {
    let who = Memo::new(move |_| v.who().unwrap_or_default());
    let name = calc(move || who.with(called));
    let kind = calc(move || t!("{}, dạng {}", who.with(|m| kind_name(&m.pet.sp)), who.with(|m| t!(isle::form(&m.pet.form).name))));
    let line = calc(move || who.with(|m| isle::species(&m.pet.sp).map_or("", |s| t!(s.line))));
    view! {
        <section aria-label=at!(name) style=PANEL>
            <div style="min-width: 0">
                <h4 style=TITLE>
                    <span>{txt!(name)}</span>
                    " "
                    <span style=KIND>{txt!(kind)}</span>
                </h4>
                {v.wide.then(|| view! { <p style=LINE>{txt!(line)}</p> })}
            </div>
            <div style="display: flex; align-items: center; gap: 8px">
                <AskIn v=v who=who />
                <Button label=t!("Thám hiểm") kind="soft" on_press=move |_| v.go(Where::Trip) />
            </div>
        </section>
    }
}

/// Đặt quả trứng đang đợi vào ổ.
#[component]
fn Nest(v: Visit) -> impl IntoView {
    let egg = Memo::new(move |_| v.see(|s| s.eggs.first().cloned()).unwrap_or_default());
    let title = calc(move || {
        let name = egg.with(|p| kind_name(&p.sp));
        t!("Trứng {name}", name)
    });
    let can = Memo::new(move |_| v.see(|s| s.energy >= NEST_ENERGY));
    let line = calc(move || {
        if can.get() { t!("Nằm trong ổ {} thì nở.", span(NEST_MINUTES)) } else { t!("Cần {} năng lượng để ấp. Trứng đợi bao lâu cũng được.", NEST_ENERGY) }
    });
    let put = move |_| v.play(Play::Nest { pet: egg.with_untracked(|p| p.id.clone()) }, move || v.pick.set(Pick::Nothing));
    view! {
        <section aria-label=t!("Ổ ấp") style=PANEL>
            <div style="min-width: 0">
                <h4 style=TITLE>{txt!(title)}</h4>
                <p style=LINE>{txt!(line)}</p>
            </div>
            <Show when=yes!(can)>
                <div style="display: flex; align-items: center; gap: 10px">
                    <Button label=t!("Đặt vào ổ") kind="color" hue="mint" on_press=put />
                    <EnergyTag n=NEST_ENERGY bare=true />
                </div>
            </Show>
        </section>
    }
}

/// Sắp đồ: món đang cất, ô đất kế tiếp, và việc làm được với món đang cầm.
#[component]
fn Tray(v: Visit) -> impl IntoView {
    let kept = Memo::new(move |_| v.see(|s| s.decor.iter().filter(|d| d.at.is_none()).cloned().collect::<Vec<_>>()));
    let land = Memo::new(move |_| v.see(Scene::next_plot));
    let price = calc(move || land.get().unwrap_or_default().to_string());
    let land_say = calc(move || t!("Thêm một ô đất, {} xu", price.get()));
    let buy_land = move |_| v.app.send_undoable(Action::Isle(Play::Plot), |_| t!("Đã thêm một ô đất").to_owned());
    let held = Memo::new(move |_| {
        let id = v.held.get()?;
        v.see(|s| s.decor.iter().find(|d| d.id == id && d.at.is_some()).cloned())
    });
    let free = calc(move || held.with(Option::is_none));
    let back = calc(move || t!("Trả lại, nhận {} xu", held.with(|d| d.as_ref().map_or(0, |d| d.paid))));
    let hint = calc(move || {
        if kept.with(|k| !k.is_empty()) {
            t!("Bấm một món để đặt lên đảo.")
        } else if v.see(|s| !s.decor.is_empty()) {
            t!("Kéo món đồ tới chỗ bạn thích.")
        } else {
            t!("Chưa có món nào. Ghé cửa hàng xem thử.")
        }
    });
    let put_away = move |_| {
        if let Some(d) = held.get_untracked() {
            v.put_away(&d.id);
        }
    };
    let give_back = move |_| {
        if let Some(d) = held.get_untracked() {
            v.play(Play::GiveBack { decor: d.id }, move || v.held.set(None));
        }
    };
    view! {
        <section aria-label=t!("Đồ của bạn") style="flex: 1; display: flex; flex-direction: column; gap: 8px">
            <div data-scroll style="display: flex; gap: 8px; overflow: auto hidden; scrollbar-width: none">
                <Each list=kept key=|_, d| d.id.clone() let:d>
                    {
                    let say = calc(move || t!("Đặt {} lên đảo", d.with(|d| isle::good(&d.item).map_or("", |g| t!(g.name)))));
                    view! {
                    <button type="button" on:click=move |_| v.place(d.with_untracked(|d| d.id.clone())) aria-label=at!(say) title=at!(say) style="flex: none; width: 66px; height: 66px; box-sizing: border-box; padding: 0; border: 2px solid var(--line-2); border-bottom-width: 5px; border-radius: 14px; background: var(--paper); display: flex; align-items: center; justify-content: center; cursor: pointer">
                        <ShopArt art=sig!(d.item) size=46.0 />
                    </button>
                    }
                    }
                </Each>
                <Show when=yes!(land)>
                    <button type="button" data-hue="mint" on:click=buy_land aria-label=at!(land_say) style="flex: none; height: 66px; box-sizing: border-box; padding: 0 10px; border: 2px dashed var(--edge); border-radius: 14px; background: var(--tint); display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 3px; font: 800 14px/1.1 Nunito, sans-serif; color: var(--tink); cursor: pointer">
                        <span>{t!("Thêm đất")}</span>
                        <CoinTag text=price />
                    </button>
                </Show>
            </div>
            <div style="min-height: 44px; display: flex; align-items: center; gap: 8px">
                <Show when=yes!(held)>
                    <Button label=t!("Cất đi") kind="soft" on_press=put_away />
                    <Button label=back kind="plain" on_press=give_back />
                </Show>
                <Show when=yes!(free)>
                    <p style=format!("margin: 0 4px; {HINT}")>{txt!(hint)}</p>
                </Show>
            </div>
        </section>
    }
}
