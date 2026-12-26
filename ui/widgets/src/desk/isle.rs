//! Đảo nhỏ: trò nuôi thú, gọn trong một widget. Luật ở docs/game-nuoi-thu.md, phép tính ở `blitz_core::isle`.
//!
//! Mở widget ra là vào nhà của thú (`isle/house.rs`), có nút ra đảo. File này giữ khung và trạng thái, từng trang nằm
//! trong `isle/`.

mod home;
mod house;
mod mini;
mod shop;
mod trip;

pub use mini::HouseMini;

use crate::prelude::*;
use blitz_core::Decor;
use blitz_core::act::Play;
use blitz_core::isle::{self, Member, Scene};
use blitz_core::model::TripLen;
use blitz_core::rules::CREW_MOST;
use blitz_core::time::MINUTE_MS;

/// Phần bên trong rộng bao nhiêu khi ghim ra desktop, khi nằm trong thanh, và cao bao nhiêu.
const WIDE: f64 = 530.0;
const SLIM: f64 = 282.0;
const TALL: f64 = 396.0;
/// Cả widget khi ghim, tính cả đầu đề, hàng nút dưới đáy và viền.
pub const OUTER: (f64, f64) = (560.0, 525.0);

const TITLE: &str = "margin: 0; font: 800 19px/1.2 'Baloo 2', Nunito, sans-serif";
const PANEL: &str = "flex: 1; padding: 0 4px; display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 8px 14px; animation: pg-in .24s ease both";

/// Đang xem trang nào.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Where {
    /// Nhà của con đang ở với bạn.
    #[default]
    House,
    Isle,
    Trip,
    Bag,
    Shop,
}

/// Thứ đang được chọn trên đảo.
#[derive(Clone, Debug, Default, PartialEq)]
enum Pick {
    #[default]
    Nothing,
    Nest,
    Pet(Id),
}

/// Phần nằm dưới hòn đảo.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Under {
    Nothing,
    /// Chọn quả trứng đầu tiên.
    First,
    Name,
    Baby,
    Adult,
    Nest,
    Edit,
}

impl Under {
    /// Cao bao nhiêu. Hòn đảo nhường đúng chừng đó.
    fn tall(self, wide: bool) -> f64 {
        match (self, wide) {
            (Under::Nothing, _) => 0.0,
            (Under::First, true) => 162.0,
            (Under::First, false) => 196.0,
            (Under::Name, _) => 96.0,
            (Under::Baby | Under::Nest, true) => 80.0,
            (Under::Baby | Under::Nest, false) => 128.0,
            (Under::Adult, true) => 66.0,
            (Under::Adult, false) => 128.0,
            (Under::Edit, _) => 122.0,
        }
    }
}

/// Một lần ghé đảo: đang ở trang nào, chọn con nào, cầm món nào. Gỡ widget là quên hết; thứ phải nhớ nằm trong dữ liệu.
#[derive(Clone, Copy)]
struct Visit {
    app: App,
    wide: bool,
    /// `None` là chưa mở đảo lần nào.
    scene: Memo<Option<Scene>>,
    page: RwSignal<Where>,
    pick: RwSignal<Pick>,
    /// Tên đang gõ cho con vừa nở.
    name: RwSignal<String>,
    /// Đang sắp đồ, và món đang cầm.
    edit: RwSignal<bool>,
    held: RwSignal<Option<Id>>,
    /// Món đang được dời và chỗ của nó, trước khi được lưu.
    drag: RwSignal<Option<(Id, (f64, f64))>>,
    len: RwSignal<TripLen>,
    /// Những con người dùng đã chọn cho chuyến tới.
    crew: RwSignal<Option<Vec<Id>>>,
    good: RwSignal<&'static str>,
    /// Câu Zét vừa nói.
    say: RwSignal<&'static str>,
}

impl Visit {
    fn new(app: App, wide: bool) -> Visit {
        Visit {
            app,
            wide,
            scene: app.memo(isle::scene),
            page: RwSignal::new(Where::House),
            pick: RwSignal::new(Pick::Nothing),
            name: RwSignal::new(String::new()),
            edit: RwSignal::new(false),
            held: RwSignal::new(None),
            drag: RwSignal::new(None),
            len: RwSignal::new(TripLen::Medium),
            crew: RwSignal::new(None),
            good: RwSignal::new(isle::GOODS[0].code),
            say: RwSignal::new(""),
        }
    }

    fn w(self) -> f64 {
        if self.wide { WIDE } else { SLIM }
    }

    /// Nhìn hòn đảo lúc này. Chưa mở đảo thì ra giá trị trống.
    fn see<T: Default>(self, f: impl FnOnce(&Scene) -> T) -> T {
        self.scene.with(|s| s.as_ref().map(f).unwrap_or_default())
    }

    /// Như [`Visit::see`], dùng khi bấm.
    fn peek<T: Default>(self, f: impl FnOnce(&Scene) -> T) -> T {
        untrack(|| self.see(f))
    }

    /// Trang đang hiện. Trang chưa mở được, hoặc vừa hết thứ để xem, thì về đảo.
    fn at(self) -> Where {
        let page = self.page.get();
        let fits = self.see(|s| match page {
            Where::House => s.resident().is_some_and(|m| !m.pet.name.is_empty()),
            Where::Isle => true,
            Where::Trip => s.can_go(),
            Where::Bag => s.back,
            Where::Shop => s.sent,
        });
        if fits { page } else { Where::Isle }
    }

    fn go(self, page: Where) {
        // Chưa có con nào lớn thì chỉ đi dạo được.
        if page == Where::Trip && self.peek(|s| !s.pets.iter().any(|m| m.can_go(self.len.get()))) {
            self.len.set(TripLen::Short);
        }
        self.page.set(page);
        self.pick.set(Pick::Nothing);
        self.edit.set(false);
        self.held.set(None);
        self.say.set("");
    }

    /// Con thú đang được chọn.
    fn who(self) -> Option<Member> {
        match self.pick.get() {
            Pick::Pet(id) => self.see(|s| s.member(&id).cloned()),
            _ => None,
        }
    }

    fn under(self) -> Under {
        if self.scene.with(Option::is_none) {
            return Under::First;
        }
        if self.at() != Where::Isle {
            return Under::Nothing;
        }
        if self.edit.get() {
            return Under::Edit;
        }
        if self.pick.with(|p| *p == Pick::Nest) {
            return if self.see(|s| s.nest.is_none() && !s.eggs.is_empty()) { Under::Nest } else { Under::Nothing };
        }
        match self.who() {
            None => Under::Nothing,
            Some(m) if m.pet.name.is_empty() => Under::Name,
            Some(m) if m.adult() => Under::Adult,
            Some(_) => Under::Baby,
        }
    }

    /// Chọn một con. Con chưa có tên thì gợi ý sẵn một tên.
    fn pick_pet(self, m: &Member) {
        if m.pet.name.is_empty() {
            self.name.set(isle::species(&m.pet.sp).map_or("", |s| s.nick).to_owned());
        }
        self.say.set("");
        self.pick.set(Pick::Pet(m.pet.id.clone()));
    }

    /// Ai đi chuyến tới: những con đã chọn mà còn đi được, chưa chọn ai thì ba con đầu tiên. Con đang ở nhà được chọn sau
    /// cùng, để nó ở lại với bạn.
    fn team(self) -> Vec<Id> {
        let len = self.len.get();
        let able: Vec<Id> = self.see(|s| {
            let home = |m: &&Member| s.house.as_ref().is_some_and(|h| h.pet == m.pet.id);
            let mut able: Vec<&Member> = s.pets.iter().filter(|m| m.can_go(len)).collect();
            able.sort_by_key(home);
            able.into_iter().map(|m| m.pet.id.clone()).collect()
        });
        let mut mine = self.crew.get().unwrap_or_default();
        mine.retain(|id| able.contains(id));
        if mine.is_empty() { able.into_iter().take(CREW_MOST).collect() } else { mine }
    }

    /// Thêm hoặc bớt một con cho chuyến tới. Đủ đội rồi thì con mới thế chỗ con chọn sớm nhất, và đội không bao giờ trống.
    fn toggle(self, id: Id) {
        let mut team = untrack(|| self.team());
        let before = team.len();
        team.retain(|x| *x != id);
        if team.len() == before {
            team.push(id);
        }
        if !team.is_empty() {
            let extra = team.len().saturating_sub(CREW_MOST);
            self.crew.set(Some(team.split_off(extra)));
        }
    }

    /// Còn mấy phút nữa đội về. `None` là không có đội nào đang đi.
    fn trip_left(self) -> Option<i64> {
        let now = self.app.clock.get().now;
        self.see(|s| s.trip.as_ref().filter(|_| !s.back).map(|t| minutes_to(t.back, now)))
    }

    /// Còn mấy phút nữa trứng nở. `None` là ổ đang trống.
    fn nest_left(self) -> Option<i64> {
        let now = self.app.clock.get().now;
        self.see(|s| s.nest.as_ref().and_then(|p| p.hatches).map(|at| minutes_to(at, now)))
    }

    // ---- Việc làm được

    /// Gửi một việc rồi đợi. `false` là không được, lý do đã báo; hoặc widget đã được gỡ trong lúc đợi.
    async fn done(self, action: Action) -> bool {
        match self.app.act(action).await {
            Ok(_) => !self.page.is_disposed(),
            Err(e) => {
                self.app.say(e.0);
                false
            }
        }
    }

    /// Làm một việc, được rồi thì `then`.
    fn run(self, action: Action, then: impl FnOnce() + 'static) {
        spawn_local(async move {
            if self.done(action).await {
                then();
            }
        });
    }

    fn play(self, play: Play, then: impl FnOnce() + 'static) {
        self.run(Action::Isle(play), then);
    }

    fn decor(self, id: &str) -> Option<Decor> {
        self.app.peek(|d| d.decors.get(id).cloned())
    }

    /// Đặt một món đang cất lên đảo, rồi cầm nó luôn để dời.
    fn place(self, id: Id) {
        let Some(old) = self.decor(&id) else { return };
        let placed = self.peek(|s| s.decor.iter().filter(|d| d.at.is_some()).count());
        // Món này bên trái thì món sau bên phải, để không chồng lên nhau.
        let x = if placed.is_multiple_of(2) { 30.0 } else { 69.0 };
        self.run(Action::Save(vec![Decor { at: Some((x, 77.0)), ..old }.into()]), move || {
            self.go(Where::Isle);
            self.edit.set(true);
            self.held.set(Some(id));
        });
    }

    fn put_away(self, id: &str) {
        let Some(old) = self.decor(id) else { return };
        self.run(Action::Save(vec![Decor { at: None, ..old }.into()]), move || self.held.set(None));
    }

    /// Thả món đang dời. Chỗ mới được giữ trên màn cho tới khi lưu xong, để nó không giật về chỗ cũ.
    fn drop_item(self) {
        let Some((id, at)) = self.drag.get_untracked() else { return };
        let moved = self.decor(&id).filter(|d| d.at != Some(at));
        spawn_local(async move {
            if let Some(old) = moved {
                self.done(Action::Save(vec![Decor { at: Some(at), ..old }.into()])).await;
            }
            // Trong lúc đợi mà đã dời tiếp thì để yên.
            self.drag.try_update(|d| {
                if d.as_ref() == Some(&(id, at)) {
                    *d = None;
                }
            });
        });
    }
}

fn kind_name(sp: &str) -> &'static str {
    isle::species(sp).map_or("", |s| t!(s.name))
}

/// Tên con thú, chưa đặt thì gọi bằng tên loài.
fn called(m: &Member) -> String {
    if m.pet.name.is_empty() { kind_name(&m.pet.sp).to_owned() } else { m.pet.name.clone() }
}

fn len_name(len: TripLen) -> &'static str {
    match len {
        TripLen::Short => t!("Dạo"),
        TripLen::Medium => t!("Đi chơi"),
        TripLen::Long => t!("Đi xa"),
    }
}

/// "Mận, Bông và Cam".
fn all_of(names: &[String]) -> String {
    match names {
        [] => String::new(),
        [one] => one.clone(),
        [rest @ .., last] => t!("{} và {}", rest.join(", "), last),
    }
}

/// Còn mấy phút nữa mới tới `at`, ít nhất là một.
fn minutes_to(at: Millis, now: Millis) -> i64 {
    ((at - now + MINUTE_MS - 1) / MINUTE_MS).max(1)
}

/// "45 phút", "3 giờ", "3 giờ 20 phút".
fn span(minutes: i64) -> String {
    match (minutes / 60, minutes % 60) {
        (0, m) => t!("{m} phút", m),
        (h, 0) => t!("{h} giờ", h),
        (h, m) => t!("{h} giờ {m} phút", h, m),
    }
}

/// Như [`span`] cho tấm bảng nhỏ trên đảo: từ một giờ trở lên thì chỉ nói chẵn giờ.
fn rough(minutes: i64) -> String {
    span(if minutes < 60 { minutes } else { (minutes + 30) / 60 * 60 })
}

/// Một con thú, đủ tuổi, dạng và đồ đang đeo.
#[component]
fn Buddy(#[prop(into)] m: Signal<Member>, #[prop(into, default = "idle".into())] mood: Signal<&'static str>, #[prop(into)] size: Signal<f64>, #[prop(into, optional)] flip: Signal<bool>) -> impl IntoView {
    view! { <Pet sp=sig!(m.pet.sp) stage=calc(move || m.with(Member::stage)) form=sig!(m.pet.form) wear=sig!(m.pet.wear) mood=mood size=size flip=flip /> }
}

#[component]
pub fn PetGame(
    /// Cỡ ghim ra desktop. Không thì là cỡ nằm trong thanh.
    #[prop(optional)]
    wide: bool,
    #[prop(into, optional)] pinned: Signal<bool>,
    #[prop(into, optional)] on_pin: On,
    #[prop(into, optional)] on_fold: On,
    #[prop(into, optional)] on_grab: On<ev::PointerEvent>,
) -> impl IntoView {
    let v = Visit::new(App::here(), wide);
    // Vừa mở đảo thì con đầu tiên nở ngay, nên hỏi tên nó luôn.
    Effect::new(move |was: Option<bool>| {
        let open = v.scene.with(Option::is_some);
        if open
            && was == Some(false)
            && let Some(m) = v.peek(|s| s.pets.first().cloned())
        {
            v.pick_pet(&m);
        }
        open
    });
    let at = Memo::new(move |_| v.at());
    let on = move |page: Where| move || at.get() == page;
    let tabs = Memo::new(move |_| {
        let naming = v.under() == Under::Name;
        let all = [
            (Where::House, t!("Nhà"), "house", v.see(|s| s.resident().is_some_and(|m| !m.pet.name.is_empty()))),
            (Where::Isle, t!("Đảo"), "tree-palm", true),
            (Where::Trip, t!("Thám hiểm"), "compass", !naming && v.see(Scene::can_go)),
            (Where::Shop, t!("Cửa hàng"), "store", v.see(|s| s.sent)),
        ];
        all.into_iter().filter(|t| t.3).collect::<Vec<_>>()
    });
    let inside = calc(move || at.get() == Where::House);
    let outside = calc(move || at.get() != Where::House);
    let has_tabs = calc(move || outside.get() && tabs.with(|t| t.len() > 1));
    let title = calc(move || if inside.get() { t!("Nhà của {}", v.see(|s| s.resident().map(called).unwrap_or_default())) } else { t!("Đảo nhỏ").to_owned() });
    let icon = calc(move || if inside.get() { "house" } else { "tree-palm" }.to_owned());
    let (dir, gap, font) = if wide { ("row", 7, 15.0) } else { ("column", 2, 12.5) };
    let w = v.w();
    view! {
        <WidgetBox title=title icon=icon hue="mint" float=wide pinned=pinned can_pin=on_pin.is_set() on_pin=on_pin on_fold=on_fold on_grab=on_grab>
            <div style=format!("width: {w}px; color: var(--ink); font: 700 15px/1.35 Nunito, 'Segoe UI', sans-serif")>
                <Show when=yes!(inside)>
                    <house::Inside v=v />
                </Show>
                <Show when=yes!(outside)>
                <div style=format!("position: relative; width: {w}px; height: {TALL}px; display: flex; flex-direction: column; gap: 8px")>
                    <Show when=on(Where::Isle)>
                        <home::Home v=v />
                    </Show>
                    <Show when=on(Where::Trip)>
                        <trip::Road v=v />
                    </Show>
                    <Show when=on(Where::Bag)>
                        <trip::Bag v=v />
                    </Show>
                    <Show when=on(Where::Shop)>
                        <shop::Shop v=v />
                    </Show>
                </div>
                </Show>
                <Show when=yes!(has_tabs)>
                    <nav aria-label=t!("Trong đảo") data-hue="mint" style="margin-top: 8px; display: flex; gap: 4px">
                        <Each list=tabs key=|_, t| t.1 let:t>
                            {
                            // Túi của đội mở ra từ đảo, nên lúc đó nút Đảo vẫn sáng.
                            let on = calc(move || t.with(|t| at.get() == t.0 || (t.0 == Where::Isle && at.get() == Where::Bag)));
                            let ink = calc(move || if on.get() { "var(--tink)" } else { "var(--ink-2)" });
                            let fill = calc(move || if on.get() { "var(--fill)" } else { "none" });
                            let look = calc(move || {
                                let (rim, bg) = if on.get() { ("var(--fill)", "var(--tint)") } else { ("transparent", "transparent") };
                                format!("flex: 1 1 auto; min-width: 0; height: 50px; box-sizing: border-box; padding: 4px 2px 3px; border: 2px solid {rim}; border-radius: 14px; background: {bg}; display: flex; flex-direction: {dir}; align-items: center; justify-content: center; gap: {gap}px; font: 800 {font}px/1.1 Nunito, sans-serif; color: {}; white-space: nowrap; cursor: pointer", ink.get())
                            });
                            view! {
                            <button type="button" aria-current=move || on.get().then_some("page") on:click=move |_| v.go(t.with_untracked(|t| t.0)) style=css!("{}", look)>
                                <Icon icon=calc(move || t.with(|t| t.2.to_owned())) size=21.0 fill=fill stroke=ink w=2.2 />
                                <span>{move || t.with(|t| t.1)}</span>
                            </button>
                            }
                            }
                        </Each>
                    </nav>
                </Show>
            </div>
        </WidgetBox>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn time_left_is_short_on_the_isle_and_exact_on_the_page() {
        assert_eq!((span(45), span(180), span(200)), ("45 phút".into(), "3 giờ".into(), "3 giờ 20 phút".into()));
        assert_eq!((rough(59), rough(60), rough(89), rough(90), rough(719)), ("59 phút".into(), "1 giờ".into(), "1 giờ".into(), "2 giờ".into(), "12 giờ".into()));
        // Còn vài giây vẫn là một phút, không bao giờ nói "0 phút".
        assert_eq!((minutes_to(61_000, 0), minutes_to(60_000, 0), minutes_to(5, 0), minutes_to(0, 5)), (2, 1, 1, 1));
    }

    #[test]
    fn names_read_like_a_sentence() {
        let names = ["Mận", "Bông", "Cam"].map(String::from);
        assert_eq!((all_of(&names[..1]), all_of(&names[..2]), all_of(&names)), ("Mận".into(), "Mận và Bông".into(), "Mận, Bông và Cam".into()));
    }
}
