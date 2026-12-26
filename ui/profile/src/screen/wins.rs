//! Trang Thành tích, khối Thành tích trên Main, và hai bí mật mà chỉ giao diện mới thấy được.
use crate::prelude::*;
use blitz_core::act::Winning;
use blitz_core::wins::{self, HELLO, IN_A_ROW, MEDALS, Medal};
use blitz_core::{Data, Day, blocks, fmt};

/// Hai lần làm liền nhau thì cách nhau không quá chừng này.
const GAP_HELLO: u64 = 4_000;
const GAP_COVER: u64 = 20_000;

fn look(m: &Medal, day: Option<Day>, today: Day) -> MedalLook {
    let (kind, title, note) = match day {
        Some(day) => ("got", t!(m.name), fmt::date(day, today)),
        None if m.is_secret() => ("secret", t!("Bí mật"), t!(m.hint).to_owned()),
        None => ("wait", t!(m.name), t!(m.need).to_owned()),
    };
    MedalLook { id: m.code.into(), title, icon: m.icon, hue: m.hue.as_str(), kind, note }
}

fn told(m: &Medal, day: Option<Day>, pinned: bool, today: Day) -> WinTold {
    let got = day.is_some();
    WinTold {
        look: look(m, day, today),
        need: if m.is_secret() && !got { t!("Gợi ý: {}", t!(m.hint)) } else { t!(m.need).into() },
        day: day.map(|d| t!("Đạt ngày {}", fmt::date(d, today))).unwrap_or_default(),
        gift: match (m.is_secret(), got) {
            (true, _) => String::new(),
            (_, true) => t!("Quà: {}. Khi đảo có món này, nó tự về với bạn.", t!(m.gift)),
            _ => t!("Món mở ra còn giữ kín").into(),
        },
        pinned: got.then_some(pinned),
    }
}

impl State {
    /// Khối Thành tích trên Main đang đủ chỗ cho mấy cái. Điện thoại chỉ có một cột, nhưng cột đó đủ cho hai hàng huy hiệu.
    fn win_room(self, d: &Data) -> usize {
        let span = blocks::slots(d).iter().find(|s| s.block.id == blocks::WINS).map_or(1, |s| s.span);
        wins::room(if self.phone { 2 } else { span })
    }

    /// Những thành tích đang khoe trên Main.
    fn shelf(self) -> Memo<Vec<MedalLook>> {
        self.app.memo(move |d, clock| wins::shelf(d, self.win_room(d)).into_iter().map(|m| look(m, d.wins.get(m.code).map(|w| w.day), clock.today())).collect())
    }

    /// Mở trang Thành tích, đứng sẵn ở một cái.
    fn open_win(self, id: Id) {
        if self.skip.get_value() {
            return;
        }
        self.turn(Way::In, Area::Wins, &self.place.get_untracked(), move || {
            self.go_into(Area::Wins, None);
            self.win.set(Some(id));
        });
    }

    fn show_win(self, id: Id, on: bool, instead: Option<Id>) {
        let name = wins::find(&id).map_or("", |m| t!(m.name));
        let said = if on { t!("Đã đưa {name} lên kệ", name) } else { t!("Đã lấy {name} khỏi kệ", name) };
        self.win_swap.set(None);
        let room = self.app.peek(|d| self.win_room(d));
        self.app.send_undoable(Action::Win(Winning::Show { win: id, on, instead, room }), move |_| said);
    }

    /// Bấm "Khoe trên Main" hoặc "Thôi khoe". Kệ đủ rồi thì hỏi thay cái nào trước.
    fn pin_win(self, id: Id, pinned: bool) {
        let full = self.app.peek(|d| wins::shelf(d, self.win_room(d)).len() >= self.win_room(d));
        if self.phone {
            self.win.set(None);
        }
        if !pinned && full {
            self.win_swap.set(Some(id));
            if let Some(b) = self.scroller() {
                b.set_scroll_top(0);
            }
        } else {
            self.show_win(id, !pinned, None);
        }
    }

    /// Chào Zét. Chào nhiều lần liền thì gặp một bí mật.
    pub(super) fn greet(self) {
        if self.again("hello", GAP_HELLO) {
            self.find_secret(HELLO);
        } else {
            self.react("wave");
        }
    }

    /// Vừa đổi ảnh bìa.
    pub(super) fn cover_changed(self) {
        if self.again("covers", GAP_COVER) {
            self.find_secret(wins::COVERS);
        }
    }

    /// Đếm một việc làm liền nhau, đủ [`IN_A_ROW`] lần thì báo một lần rồi đếm lại từ đầu.
    fn again(self, name: &'static str, gap: u64) -> bool {
        let n = self.in_a_row.with_value(|(what, n)| if *what == name { n + 1 } else { 1 });
        let full = n >= IN_A_ROW;
        self.in_a_row.set_value((name, if full { 0 } else { n }));
        self.later("again", gap, move || self.in_a_row.set_value(("", 0)));
        full
    }

    fn find_secret(self, code: &'static str) {
        if self.app.peek(|d| d.wins.contains_key(code)) {
            return self.react("wave");
        }
        self.react("jump");
        spawn_local(async move {
            match self.app.act(Action::Win(Winning::Found { code: code.into() })).await {
                Ok(reply) => {
                    if let Some(name) = reply.wins.first() {
                        self.app.say(t!("Bạn vừa tìm ra một thành tích bí mật: {name}", name));
                    }
                }
                Err(e) => self.app.say(e.0),
            }
        });
    }
}

/// Cái đang xem. Chưa bấm cái nào thì là cái mới đạt nhất.
fn seen(s: State) -> Memo<WinTold> {
    Memo::new(move |_| {
        let (id, today) = (s.win.get(), s.app.clock.get().today());
        s.app.with(|d| {
            let m = id.and_then(|id| wins::find(&id)).or_else(|| wins::got(d).first().map(|x| x.0)).unwrap_or(&MEDALS[0]);
            let on_shelf = wins::shelf(d, s.win_room(d)).iter().any(|x| x.code == m.code);
            told(m, d.wins.get(m.code).map(|w| w.day), on_shelf, today)
        })
    })
}

fn groups(s: State) -> Memo<Vec<WinGroup>> {
    s.app.memo(|d, clock| {
        let today = clock.today();
        let got: Vec<MedalLook> = wins::got(d).into_iter().map(|(m, w)| look(m, Some(w.day), today)).collect();
        let left = |secret: bool| MEDALS.iter().filter(|m| m.is_secret() == secret && !d.wins.contains_key(m.code)).map(|m| look(m, None, today)).collect();
        let all = [
            WinGroup { title: t!("Đã có"), note: t!("{} cái", got.len()), items: got },
            WinGroup { title: t!("Chưa có"), note: t!("Không có hạn, lúc nào tới cũng được").into(), items: left(false) },
            WinGroup { title: t!("Bí mật"), note: t!("Giấu trong app, dùng rồi tự gặp").into(), items: left(true) },
        ];
        all.into_iter().filter(|g| !g.items.is_empty()).collect()
    })
}

#[component]
pub(super) fn WinsPage() -> impl IntoView {
    let s = State::here();
    let phone = s.phone;
    let now = seen(s);
    let swap = calc(move || s.win_swap.with(Option::is_some));
    let on_shelf = move |id: Id| match s.win_swap.get_untracked() {
        Some(new) => s.show_win(new, true, Some(id)),
        None => s.win.set(Some(id)),
    };
    let on_open = move |id: Id| {
        s.win_swap.set(None);
        s.win.set(Some(id));
    };
    let on_pin = move |_: ev::MouseEvent| {
        let (id, pinned) = now.with_untracked(|n| (n.look.id.clone(), n.pinned));
        if let Some(pinned) = pinned {
            s.pin_win(id, pinned);
        }
    };
    let room = if phone { "56px 0 0" } else { "0" };
    let seats = s.app.memo(move |d, _| s.win_room(d));
    view! {
        <section aria-label=t!("Thành tích") style=format!("position: absolute; inset: {room}; display: flex; flex-direction: column")>
            {(!phone).then(|| view! {
                <header style="flex: none; height: 78px; box-sizing: border-box; padding: 0 28px 0 14px; border-bottom: 2px solid var(--line); background: var(--paper); display: flex; align-items: center; gap: 6px">
                    <IconButton icon="chevron-left" label=t!("Về Main") kind="plain" size=46.0 glyph=27.0 w=2.8 on_press=move |_| s.go(Area::Main, None) />
                    <h1 style="margin: 0; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; font-size: 29px; line-height: 1.2">
                        {t!("Thành tích")}
                    </h1>
                </header>
            })}
            <div data-scroll style="flex: 1; min-height: 0; overflow: auto">
                <WinsView phone=phone groups=groups(s) shelf=s.shelf() room=seats now=now swap=swap on_open=on_open on_shelf=on_shelf on_stop=move |_| s.win_swap.set(None) on_pin=on_pin />
            </div>
        </section>
    }
}

/// Điện thoại xem một thành tích trong tấm trượt.
#[component]
pub(super) fn WinSheet() -> impl IntoView {
    let s = State::here();
    let now = seen(s);
    let on = calc(move || s.phone && s.view.get() == Area::Wins && s.win.with(Option::is_some));
    let on_pin = move |_: ev::MouseEvent| {
        let (id, pinned) = now.with_untracked(|n| (n.look.id.clone(), n.pinned));
        if let Some(pinned) = pinned {
            s.pin_win(id, pinned);
        }
    };
    view! {
        <Show when=yes!(on)>
            <Sheet title="" label=t!("Thành tích") pad="10px 16px 34px" on_close=move |_| s.win.set(None)>
                <WinDetail x=now on_pin=on_pin />
            </Sheet>
        </Show>
    }
}

/// Ruột của khối Thành tích trên Main.
#[component]
pub(super) fn WinsBody() -> impl IntoView {
    let s = State::here();
    let shelf = s.shelf();
    // Một cái thì có chỗ để kể thêm. Từ hai cái trở lên thì dưới huy hiệu chỉ có tên.
    let one = Memo::new(move |_| shelf.with(|l| if let [x] = l.as_slice() { Some(x.clone()) } else { None }));
    let list = Memo::new(move |_| {
        let all = shelf.get();
        if all.len() < 2 { vec![] } else { all.into_iter().map(|x| MedalLook { note: String::new(), ..x }).collect::<Vec<_>>() }
    });
    let none = calc(move || shelf.with(Vec::is_empty));
    let alone = move |x: MedalLook| {
        let (id, need) = (x.id.clone(), wins::find(&x.id).map_or("", |m| t!(m.need)));
        let (title, day) = (x.title, t!("Đạt ngày {}", x.note));
        view! {
            <button type="button" on:click=move |_| s.open_win(id.clone()) style="margin: -4px 0; width: 100%; padding: 0; border: 0; border-radius: 18px; background: transparent; display: flex; align-items: center; gap: 16px; color: var(--ink); text-align: left; cursor: pointer">
                <MedalArt x=x size=92 />
                <span style="flex: 1; min-width: 0; font: 700 15px/1.4 Nunito, sans-serif; color: var(--ink-2)">
                    <span style="display: block; font: 800 21px/1.2 'Baloo 2', Nunito, sans-serif; color: var(--ink); overflow-wrap: anywhere">{title}</span>
                    <span style="display: block">{need}</span>
                    <span style="display: block">{day}</span>
                </span>
            </button>
        }
    };
    view! {
        <Show when=yes!(none)>
            <p style="margin: 0; font-size: 16px; line-height: 1.45; color: var(--ink-2); text-wrap: pretty">
                {t!("Chọn một thành tích bạn thích để khoe ở đây.")}
            </p>
        </Show>
        {move || one.get().map(alone)}
        // Hết chỗ ngang thì xuống hàng, nên cửa sổ hẹp tới đâu cũng không cái nào bị cắt.
        <div style="margin: -4px -8px -6px; display: flex; flex-wrap: wrap; justify-content: center">
            <Each list=list key=|_, x| x.id.clone() let:x>
                <WinMedal x=x size=76 on_press=move |_| s.open_win(x.with_untracked(|x| x.id.clone())) {..} style="flex: 1 1 100px; max-width: 170px; min-width: 0" />
            </Each>
        </div>
    }
}
