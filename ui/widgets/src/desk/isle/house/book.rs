//! Trang của con thú (tính nết, khẩu vị, trò nó biết, tủ đồ) và cuốn sổ gom mọi thứ đã gặp.

use super::games::SheetHead;
use super::*;
use blitz_core::isle::{Book, FOODS, GAMES, MOMENTS, SPECIES, STORIES, TRICKS, WHIMS};
use blitz_core::rules::STORY_DAYS;

const H5: &str = "margin: 14px 0 6px; font: 800 16px/1.2 'Baloo 2', Nunito, sans-serif";
const SMALL: &str = "font: 700 14px/1.4 Nunito, sans-serif; color: var(--ink-2)";
const TILE: &str = "min-width: 0; box-sizing: border-box; border: 2px solid var(--line-2); border-bottom-width: 4px; border-radius: 12px; background: var(--paper); color: var(--ink)";
const BODY: &str = "flex: 1; min-height: 0; overflow: hidden auto; padding: 0 14px 14px";
/// Hình của thứ chưa gặp chỉ là một cái bóng.
const SHADE: &str = "filter: brightness(0) invert(.55) opacity(.38)";

/// Trang của con đang ở nhà.
#[component]
pub(super) fn PetPage(den: Den) -> impl IntoView {
    let app = den.v.app;
    let who = den.who;
    let id = calc(move || den.house.with(|h| h.pet.clone()));
    let page = Memo::new(move |_| {
        app.clock.track();
        let id = id.get();
        app.with(|d| isle::page(d, &id))
    });
    let mind = calc(move || isle::mind(&id.get()));
    let title = calc(move || who.with(called));
    let form = calc(move || {
        let age = match who.with(Member::stage) {
            "baby" => t!("còn bé").to_owned(),
            "teen" => t!("đang nhỡ").to_owned(),
            _ => t!("dạng {}", who.with(|m| t!(isle::form(&m.pet.form).name))),
        };
        format!("{}, {age}", who.with(|m| kind_name(&m.pet.sp)))
    });
    let days = calc(move || t!("Bên nhau {} ngày", who.with(|m| m.days)));
    let lean = calc(move || match (den.house.with(|h| h.lean), who.with(Member::teen)) {
        ("", true) => t!("Đang lớn đều. Bạn hay làm gì với nó nhất thì nó nghiêng về phía đó.").to_owned(),
        (code, true) => t!("Đang nghiêng về dạng {}.", t!(isle::form(code).name)),
        _ => who.with(|m| if m.adult() { t!(isle::form(&m.pet.form).line).to_owned() } else { String::new() }),
    });

    let taste = move |label: &'static str, food: Signal<Option<&'static Food>>| {
        let art = calc(move || food.get().map_or(String::new(), |f| f.code.to_owned()));
        let name = calc(move || food.get().map_or(t!("Chưa biết"), |f| t!(f.name)));
        view! {
            <div style=format!("{TILE}; padding: 6px 8px; display: flex; align-items: center; gap: 8px")>
                <Show when=yes!(art) fallback=|| view! { <Unknown /> }>
                    <FoodArt art=art size=34.0 />
                </Show>
                <span style="min-width: 0">
                    <span style="display: block; font: 700 13px/1.2 Nunito, sans-serif; color: var(--ink-2)">{label}</span>
                    <span style="display: block; font: 800 14px/1.25 Nunito, sans-serif">{txt!(name)}</span>
                </span>
            </div>
        }
    };
    let itch = calc(move || page.with(|p| p.itch.map_or(t!("Chưa biết, vuốt thử xem"), |i| t!(i.name))));

    let tricks = TRICKS.iter().map(|k| {
        let known = Memo::new(move |_| who.with(|m| m.days >= k.days));
        let locked = calc(move || !known.get());
        let line = calc(move || if known.get() { t!(k.line).to_owned() } else { t!("Ngày thứ {}", k.days) });
        let press = move |_| {
            den.close();
            den.tell(t!(k.line));
            den.act_out(k.beats, k.prop, || {});
        };
        view! {
            <button type="button" disabled=at!(locked) on:click=press style=move || format!("{TILE}; padding: 7px 10px; text-align: left; opacity: {}; cursor: {}", if known.get() { 1.0 } else { 0.6 }, if known.get() { "pointer" } else { "default" })>
                <span style="display: block; font: 800 14px/1.25 Nunito, sans-serif">{t!(k.name)}</span>
                <span style="display: block; font: 700 13px/1.3 Nunito, sans-serif; color: var(--ink-2)">{txt!(line)}</span>
            </button>
        }
    });

    let book = app.memo(isle::book);
    let wears = isle::WEARS.iter().map(|w| {
        let far = Memo::new(move |_| book.with(|b| b.wears.iter().find(|x| x.0.code == w.code).map_or((0, 1), |x| (x.1, x.2))));
        let locked = calc(move || far.with(|(now, goal)| now < goal));
        let on = calc(move || who.with(|m| m.pet.wear.iter().any(|x| x == w.code)));
        let line = calc(move || match far.get() {
            // Chỉ có một nấc thì "0/1" không nói thêm được gì.
            (0, 1) => t!(w.how).to_owned(),
            (now, goal) if now < goal => t!("{}, {now}/{goal}", t!(w.how), now, goal),
            _ if on.get() => t!("Đang đeo").to_owned(),
            _ => t!("Bấm để đeo").to_owned(),
        });
        let press = move |_| {
            if !locked.get_untracked() {
                let pet = den.house.with_untracked(|h| h.pet.clone());
                den.v.play(Play::Wear { pet, item: w.code.to_owned() }, || {});
            }
        };
        let look = calc(move || {
            let (rim, bg) = if on.get() { ("var(--blue)", "var(--pick)") } else { ("var(--line-2)", "var(--paper)") };
            format!("border-color: {rim}; background: {bg}; cursor: {}", if locked.get() { "default" } else { "pointer" })
        });
        view! {
            <button type="button" aria-pressed=at!(on) aria-disabled=at!(locked) on:click=press style=move || format!("{TILE}; padding: 8px 6px 7px; display: flex; flex-direction: column; align-items: center; gap: 4px; text-align: center; {}", look.get())>
                <WearArt art=w.code.to_owned() shade=locked />
                <span style="font: 800 14px/1.2 Nunito, sans-serif">{t!(w.name)}</span>
                <span style="font: 700 12.5px/1.25 Nunito, sans-serif; color: var(--ink-2)">{txt!(line)}</span>
            </button>
        }
    });
    let two = if den.v.wide { "1fr 1fr" } else { "1fr" };
    let three = if den.v.wide { "repeat(3, 1fr)" } else { "1fr 1fr" };
    view! {
        <section aria-label=at!(title) style=SHEET>
            <SheetHead title=title on_close=move |_| den.close() />
            <div data-scroll style=BODY>
                <div style="display: flex; align-items: center; gap: 12px">
                    <span style="flex: none; border-radius: 18px; background: var(--sun)">
                        <Me den=den mood="vui" size=108.0 />
                    </span>
                    <div style="min-width: 0">
                        <p style="margin: 0; font: 800 15px/1.35 Nunito, sans-serif">{txt!(form)}</p>
                        <p style=format!("margin: 0; {SMALL}")>{txt!(days)}</p>
                        <p style="margin: 6px 0 0; font: 800 15px/1.35 Nunito, sans-serif">{move || t!(mind.get().name)}</p>
                        <p style=format!("margin: 0; {SMALL}")>{move || t!(mind.get().line)}</p>
                    </div>
                </div>
                <Show when=yes!(lean)>
                    <p style=format!("margin: 8px 0 0; {SMALL}")>{txt!(lean)}</p>
                </Show>
                <div style=format!("margin-top: 10px; display: grid; grid-template-columns: {two}; gap: 8px")>
                    {taste(t!("Món ruột"), calc(move || page.with(|p| p.love)))}
                    {taste(t!("Món chê"), calc(move || page.with(|p| p.hate)))}
                </div>
                <p style=format!("margin: 8px 0 0; {SMALL}")>
                    {t!("Chỗ thích được gãi: ")}
                    <strong style="color: var(--ink)">{txt!(itch)}</strong>
                </p>
                <h5 style=H5>{t!("Trò nó biết")}</h5>
                <div style=format!("display: grid; grid-template-columns: {two}; gap: 8px")>{tricks.collect_view()}</div>
                <h5 style=H5>{t!("Tủ đồ")}</h5>
                <div style=format!("display: grid; grid-template-columns: {three}; gap: 8px")>{wears.collect_view()}</div>
            </div>
        </section>
    }
}

/// Dấu hỏi thay cho hình chưa biết.
#[component]
fn Unknown() -> impl IntoView {
    view! { <span aria-hidden="true" style="flex: none; width: 34px; height: 34px; box-sizing: border-box; border: 2px dashed var(--line-2); border-radius: 10px; display: flex; align-items: center; justify-content: center; font: 800 17px/1 'Baloo 2', Nunito, sans-serif; color: var(--ink-2)">"?"</span> }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Part {
    Moments,
    Foods,
    Whims,
    Stories,
    Best,
}

const PARTS: [(Part, &str); 5] = [(Part::Moments, vi!("Khoảnh khắc")), (Part::Foods, vi!("Món ăn")), (Part::Whims, vi!("Trò nũng")), (Part::Stories, vi!("Chuyện")), (Part::Best, vi!("Kỷ lục"))];

/// Cảnh hiếm chưa thấy thì gợi ý lúc nào có thể gặp.
fn hint_of(act: CareAct) -> &'static str {
    match act {
        CareAct::Eat => t!("Có thể gặp lúc cho ăn"),
        CareAct::Play => t!("Có thể gặp lúc chơi"),
        CareAct::Wash => t!("Có thể gặp lúc tắm"),
        CareAct::Sleep | CareAct::Nap => t!("Có thể gặp lúc ru ngủ"),
        CareAct::Stroke => t!("Có thể gặp lúc vuốt ve"),
        _ => t!("Có thể gặp bất cứ lúc nào"),
    }
}

#[component]
pub(super) fn BookPage(den: Den) -> impl IntoView {
    let book = den.v.app.memo(isle::book);
    let part = RwSignal::new(Part::Moments);
    let wide = den.v.wide;
    let tabs = PARTS.map(|(code, name)| {
        let on = calc(move || part.get() == code);
        let look = calc(move || if on.get() { "border-color: var(--face); background: var(--tint); color: var(--tink)" } else { "border-color: transparent; background: transparent; color: var(--ink-2)" });
        view! {
            <button type="button" aria-pressed=at!(on) on:click=move |_| part.set(code) style=css!("flex: none; height: 34px; box-sizing: border-box; padding: 0 10px; border: 2px solid; border-radius: 10px; font: 800 14px/1 Nunito, sans-serif; white-space: nowrap; cursor: pointer; {}", look)>
                {t!(name)}
            </button>
        }
    });
    let far = calc(move || {
        let (n, all) = book.with(|b| match part.get() {
            Part::Moments => (b.moments.len(), MOMENTS.len()),
            Part::Foods => (b.foods.len(), FOODS.len()),
            Part::Whims => (b.whims.len(), WHIMS.len()),
            Part::Stories => (b.stories.values().sum(), STORIES.len()),
            Part::Best => (b.best.len(), GAMES.len()),
        });
        format!("{n}/{all}")
    });
    let two = if wide { "1fr 1fr" } else { "1fr" };
    let body = move || match part.get() {
        Part::Moments => view! { <Moments den=den book=book cols=two /> }.into_any(),
        Part::Foods => view! { <Foods book=book cols=if wide { "repeat(5, 1fr)" } else { "repeat(3, 1fr)" } /> }.into_any(),
        Part::Whims => view! { <Whims book=book cols=two /> }.into_any(),
        Part::Stories => view! { <Stories book=book /> }.into_any(),
        Part::Best => view! { <Best den=den book=book cols=two /> }.into_any(),
    };
    view! {
        <section aria-label=t!("Cuốn sổ") data-hue="grape" style=SHEET>
            <SheetHead title=t!("Cuốn sổ") on_close=move |_| den.close()>
                <span style="font: 800 15px/1 Nunito, sans-serif; color: var(--ink-2); font-variant-numeric: tabular-nums">{txt!(far)}</span>
            </SheetHead>
            <div data-scroll role="group" aria-label=t!("Trong sổ có") style="flex: none; padding: 0 10px 8px; display: flex; gap: 4px; overflow: auto hidden; scrollbar-width: none">{tabs.into_iter().collect_view()}</div>
            <div data-scroll style=BODY>{body}</div>
        </section>
    }
}

/// Một dòng của sổ: hình, tên, câu kể.
fn row(art: AnyView, name: String, line: String, known: bool) -> impl IntoView {
    view! {
        <span style=format!("flex: none; width: 42px; {}", if known { "" } else { SHADE })>{art}</span>
        <span style="min-width: 0">
            <span style="display: block; font: 800 15px/1.25 'Baloo 2', Nunito, sans-serif">{name}</span>
            <span style="display: block; font: 700 13px/1.35 Nunito, sans-serif; color: var(--ink-2)">{line}</span>
        </span>
    }
}

const ROW: &str = "padding: 7px 10px 7px 8px; display: flex; align-items: center; gap: 10px; text-align: left";

fn star() -> AnyView {
    view! { <Icon icon="sparkles" size=34.0 fill="var(--face)" stroke="var(--tink)" w=1.8 /> }.into_any()
}

fn thing(code: &'static str) -> AnyView {
    if code.is_empty() { star() } else { view! { <ThingArt art=code size=42.0 /> }.into_any() }
}

/// Đã thấy thì bấm để xem nó diễn lại.
#[component]
fn Moments(den: Den, book: Memo<Book>, cols: &'static str) -> impl IntoView {
    // Cảnh đã thấy đứng trước.
    let list = move || {
        let seen = book.with(|b| b.moments.clone());
        let mut all: Vec<_> = MOMENTS.iter().map(|m| (m, seen.contains(m.code))).collect();
        all.sort_by_key(|(_, known)| !known);
        let one = |(m, known): (&'static Moment, bool)| {
            let (name, line) = if known { (t!(m.name), t!(m.line)) } else { ("???", hint_of(m.act)) };
            let press = move |_| {
                den.close();
                den.moment(m);
            };
            view! {
                <button type="button" disabled=!known on:click=press style=format!("{TILE}; {ROW}; cursor: {}", if known { "pointer" } else { "default" })>
                    {row(thing(m.prop), name.to_owned(), line.to_owned(), known)}
                </button>
            }
        };
        all.into_iter().map(one).collect_view()
    };
    view! { <div style=format!("display: grid; grid-template-columns: {cols}; gap: 8px")>{list}</div> }
}

#[component]
fn Foods(book: Memo<Book>, cols: &'static str) -> impl IntoView {
    let list = move || {
        let ate = book.with(|b| b.foods.clone());
        let one = |f: &'static Food| {
            let known = ate.contains(f.code);
            let line = if known { t!(f.line) } else { t!("Chưa nếm") };
            view! {
                <div title=line style=format!("{TILE}; padding: 6px 4px; display: flex; flex-direction: column; align-items: center; gap: 3px; text-align: center; font: 800 13px/1.2 Nunito, sans-serif")>
                    <span style=if known { "" } else { SHADE }>
                        <FoodArt art=f.code.to_owned() size=46.0 />
                    </span>
                    {if known { t!(f.name) } else { "???" }}
                </div>
            }
        };
        FOODS.iter().map(one).collect_view()
    };
    view! { <div style=format!("display: grid; grid-template-columns: {cols}; gap: 8px")>{list}</div> }
}

#[component]
fn Whims(book: Memo<Book>, cols: &'static str) -> impl IntoView {
    let list = move || {
        let seen = book.with(|b| b.whims.clone());
        let mut all: Vec<_> = WHIMS.iter().map(|w| (w, seen.contains(w.code))).collect();
        all.sort_by_key(|(_, known)| !known);
        let one = |(w, known): (&'static isle::Whim, bool)| {
            let (name, line) = if known { (t!(w.line), t!(w.done)) } else { ("???", t!("Bấm vào nó lúc nó giở trò")) };
            view! { <div style=format!("{TILE}; {ROW}")>{row(thing(w.prop), name.to_owned(), line.to_owned(), known)}</div> }
        };
        all.into_iter().map(one).collect_view()
    };
    view! { <div style=format!("display: grid; grid-template-columns: {cols}; gap: 8px")>{list}</div> }
}

/// Mỗi loài ba chuyện, ở bên nhau đủ ngày thì nghe được.
#[component]
fn Stories(book: Memo<Book>) -> impl IntoView {
    let list = move || {
        let heard = book.with(|b| b.stories.clone());
        let one = |s: &'static isle::Species| {
            let met = heard.contains_key(s.code);
            let n = heard.get(s.code).copied().unwrap_or_default();
            let tales = STORIES.iter().filter(|t| t.sp == s.code).enumerate().map(|(i, tale)| {
                if i < n {
                    view! {
                        <details style="padding: 4px 0">
                            <summary style="font: 800 15px/1.35 Nunito, sans-serif; cursor: pointer">{t!(tale.name)}</summary>
                            <p style="margin: 4px 0 6px; font: 700 15px/1.5 Nunito, sans-serif; color: var(--ink-2)">{t!(tale.text)}</p>
                        </details>
                    }
                    .into_any()
                } else {
                    view! { <p style=format!("margin: 0; padding: 4px 0; {SMALL}")>{t!("Bên nhau {} ngày thì nghe được", STORY_DAYS[i])}</p> }.into_any()
                }
            });
            view! {
                <div style=format!("{TILE}; margin-bottom: 8px; padding: 8px 12px 8px 6px; display: flex; gap: 8px")>
                    <span style=format!("flex: none; {}", if met { "" } else { SHADE })>
                        <Pet sp=s.code size=64.0 />
                    </span>
                    <div style="flex: 1; min-width: 0">
                        <strong style="font: 800 16px/1.3 'Baloo 2', Nunito, sans-serif">{if met { t!(s.name) } else { "???" }}</strong>
                        {tales.collect_view()}
                    </div>
                </div>
            }
        };
        SPECIES.iter().map(one).collect_view()
    };
    view! { <div>{list}</div> }
}

#[component]
fn Best(den: Den, book: Memo<Book>, cols: &'static str) -> impl IntoView {
    let list = move || {
        let one = |g: &'static isle::Game| {
            let best = book.with(|b| b.best.get(g.code).cloned());
            let line = match &best {
                Some((n, pet)) => t!("{} {}, của {}", n, t!(g.unit), den.v.see(|s| s.member(pet).map(called).unwrap_or_default())),
                None => t!("Chưa chơi lần nào").to_owned(),
            };
            let icon = view! { <Icon icon="trophy" size=34.0 fill="var(--face)" stroke="var(--tink)" w=1.8 /> }.into_any();
            view! { <div data-hue="yellow" style=format!("{TILE}; {ROW}")>{row(icon, t!(g.name).to_owned(), line, best.is_some())}</div> }
        };
        GAMES.iter().map(one).collect_view()
    };
    view! { <div style=format!("display: grid; grid-template-columns: {cols}; gap: 8px")>{list}</div> }
}
