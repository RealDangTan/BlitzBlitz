//! Trang đảo: hòn đảo, và phần nằm dưới nó đổi theo thứ đang chọn.

use super::*;
use blitz_core::rules::{MEALS_TO_GROW, NEST_ENERGY, NEST_MINUTES, PLOTS_FREE};

/// Chỗ đứng của từng con, theo thứ tự nở.
const SPOTS: [(f64, f64); 6] = [(43.0, 64.0), (64.0, 66.0), (33.0, 84.0), (55.0, 87.0), (74.0, 82.0), (22.0, 72.0)];

const KIND: &str = "font: 700 15px/1.2 Nunito, sans-serif; color: var(--ink-2)";
const LINE: &str = "margin: 3px 0 0; font: 700 14px/1.35 Nunito, sans-serif; color: var(--ink-2)";
const HINT: &str = "font: 700 15px/1.35 Nunito, sans-serif; color: var(--ink-2)";

/// Những con đang ở đảo. Đội vừa về thì đứng cạnh cổng và còn đeo túi.
fn folk(v: Visit) -> Vec<Folk> {
    let picked = v.who().map(|m| m.pet.id);
    let step = if v.wide { 15.0 } else { 22.0 };
    v.see(|s| {
        let crew: &[Id] = s.trip.as_ref().map_or(&[], |t| &t.crew);
        let one = |(i, m): (usize, &Member)| {
            let seat = crew.iter().position(|id| *id == m.pet.id);
            let at = match seat {
                Some(_) if !s.back => return None,
                Some(n) => (14.0 + n as f64 * step, 63.0 + n as f64 * 5.0),
                None => SPOTS[i % SPOTS.len()],
            };
            Some(Folk {
                id: m.pet.id.clone(),
                name: called(m),
                sp: m.pet.sp.clone(),
                baby: !m.adult(),
                at,
                flip: seat.is_none() && i % 2 == 1,
                bag: seat.is_some(),
                picked: picked.as_ref() == Some(&m.pet.id),
            })
        };
        s.pets.iter().enumerate().filter_map(one).collect()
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
        match v.peek(|s| (s.back, s.has_adult())) {
            (true, _) => v.go(Where::Bag),
            (_, true) => v.go(Where::Trip),
            _ => {
                v.go(Where::Isle);
                v.say.set(t!("Thú lớn mới đi xa được."));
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
        <PetIsle w=v.w() h=h folk=Memo::new(move |_| folk(v)) items=Memo::new(move |_| items(v))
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
            v.run(Action::Save(vec![blitz_core::Pet { name, ..m.pet }.into()]), || {});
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

#[component]
fn Baby(v: Visit) -> impl IntoView {
    let who = Memo::new(move |_| v.who().unwrap_or_default());
    let name = calc(move || who.with(called));
    let kind = calc(move || t!("{}, còn nhỏ", who.with(|m| kind_name(&m.pet.sp))));
    let can = Memo::new(move |_| v.see(|s| s.energy > 0));
    let line = calc(move || {
        let (n, all) = (who.with(|m| m.meals), MEALS_TO_GROW);
        if can.get() { t!("Ăn {n} trên {all} lần là lớn", n, all) } else { t!("Hết năng lượng. Khi nào có thì cho ăn tiếp.").to_owned() }
    });
    let bites = calc(move || {
        let n = who.with(|m| m.meals);
        (0..MEALS_TO_GROW).map(|i| i < n).collect::<Vec<_>>()
    });
    let feed = move |_| v.play(Play::Feed { pet: who.with_untracked(|m| m.pet.id.clone()) }, || {});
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
            <Show when=yes!(can)>
                <div style="display: flex; align-items: center; gap: 10px">
                    <Button label=t!("Cho ăn") kind="color" hue="mint" on_press=feed />
                    <EnergyTag n=1i64 bare=true />
                </div>
            </Show>
        </section>
    }
}

#[component]
fn Adult(v: Visit) -> impl IntoView {
    let who = Memo::new(move |_| v.who().unwrap_or_default());
    let name = calc(move || who.with(called));
    let kind = calc(move || who.with(|m| kind_name(&m.pet.sp)));
    let line = calc(move || who.with(|m| isle::species(&m.pet.sp).map_or("", |s| t!(s.line))));
    view! {
        <section aria-label=at!(name) style=PANEL>
            <div style="min-width: 0">
                <h4 style=TITLE>
                    <span>{txt!(name)}</span>
                    " "
                    <span style=KIND>{txt!(kind)}</span>
                </h4>
                <p style=LINE>{txt!(line)}</p>
            </div>
            <Button label=t!("Đi thám hiểm") kind="color" hue="mint" icon="compass" on_press=move |_| v.go(Where::Trip) />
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
