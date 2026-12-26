//! Thêm một Project: chọn thư mục có sẵn trên máy. Cũng là chỗ đổi tên, đổi màu và chọn lại thư mục của Project.
use crate::prelude::*;
use blitz_core::{Project, or_folder};
use blitz_core::wire::{DirInfo, Oops, Root};

/// Phần nền chỉ đọc được thư mục đã nối, nên thư mục đang xem thử được nối tạm dưới tên này. Rời đi là gỡ.
pub const TRY: &str = "xem-truoc";
/// Số ô xem trước. Nhiều file hơn thì ô cuối nói còn bao nhiêu.
const TILES: usize = 8;

impl State {
    pub fn start_adding(self) {
        self.go(self.view.get_untracked(), None);
        self.adding.set(Some(Adding { hue: Hue::Mint, ..Adding::default() }));
        self.load_roots(self.last_dir());
    }

    /// Đổi tên, màu và thư mục của một Project đang có.
    pub fn edit_project(self, id: &str) {
        let Some(p) = self.app.peek(|d| d.projects.get(id).cloned()) else { return };
        let path = self.app.paths.with_untracked(|p| p.get(id).cloned()).unwrap_or_default();
        self.go(self.view.get_untracked(), None);
        self.adding.set(Some(Adding { pick: path.clone(), icon: p.icon().to_owned(), title: p.name, hue: p.hue, edit: Some(p.id), ..Adding::default() }));
        if !path.is_empty() {
            self.try_folder(path.clone());
        }
        self.load_roots(if path.is_empty() { self.last_dir() } else { out_of(&path) });
    }

    /// Thư mục chứa Project thêm gần nhất: Project mới thường nằm cạnh đó.
    fn last_dir(self) -> String {
        let last = self.app.peek(|d| {
            let paths = self.app.paths.get_untracked();
            d.projects.values().filter(|p| p.trashed.is_none()).filter_map(|p| Some((p.created, paths.get(&p.id)?.clone()))).max().map(|(_, path)| path)
        });
        last.map(|p| out_of(&p)).unwrap_or_default()
    }

    /// Hỏi máy có những chỗ nào, rồi mở `at`, hoặc chỗ đầu tiên khi `at` trống.
    pub fn load_roots(self, at: String) {
        spawn_local(async move {
            let got = api::roots().await;
            if self.adding.try_with_untracked(Option::is_none) != Some(false) {
                return;
            }
            match got {
                Ok(roots) => {
                    let known = roots.iter().any(|r| under(&at, &r.path));
                    let start = if known { at } else { roots.first().map(|r| r.path.clone()).unwrap_or_default() };
                    self.roots.set(Some(roots));
                    if !start.is_empty() {
                        self.open_dir(start, true);
                    }
                }
                Err(e) => {
                    self.roots.set(Some(vec![]));
                    self.dirs.set(Some(Err(e.0)));
                }
            }
        });
    }

    /// Vào một thư mục. `keep` giữ thư mục đang chọn.
    fn open_dir(self, at: String, keep: bool) {
        let turn = self.turn.get_value() + 1;
        self.turn.set_value(turn);
        self.dirs.set(None);
        self.adding.update(|a| {
            if let Some(a) = a {
                a.at = at.clone();
                if !keep && a.edit.is_none() {
                    a.pick.clear();
                }
            }
        });
        spawn_local(async move {
            let got = api::dirs(&at).await.map_err(|e| e.0);
            // Bấm nhanh qua nhiều thư mục: chỉ lần sau cùng được hiện.
            if self.turn.try_get_value() == Some(turn) {
                self.dirs.set(Some(got));
            }
        });
    }

    fn pick_dir(self, path: String) {
        self.adding.update(|a| {
            if let Some(a) = a {
                if a.edit.is_none() {
                    a.title = last_of(&path).to_owned();
                }
                a.pick = path.clone();
            }
        });
        self.try_folder(path);
    }

    /// Đọc thử thư mục để cho xem bên trong có gì.
    pub fn try_folder(self, path: String) {
        self.trees.update(|t| {
            t.insert(TRY.into(), Shelf::Loading);
        });
        spawn_local(async move {
            let got = async {
                api::link(TRY, Some(&path)).await?;
                api::tree(TRY).await
            };
            let got = got.await.map_or_else(|e: Oops| Shelf::Failed(e.0), |t| Shelf::Ready(t.into()));
            let still = self.adding.try_with_untracked(|a| a.as_ref().is_some_and(|a| a.pick == path));
            if still == Some(true) {
                self.trees.update(|t| {
                    t.insert(TRY.into(), got);
                });
            }
        });
    }

    pub(crate) fn stop_adding(self) {
        if self.adding.with_untracked(Option::is_none) {
            return;
        }
        self.adding.set(None);
        self.trees.update(|t| {
            t.remove(TRY);
        });
        spawn_local(async {
            // Gỡ không được thì cũng không sao: lần xem thử sau sẽ ghi đè lên nó.
            let _ = api::link(TRY, None).await;
        });
    }

    fn save_project(self) {
        let Some(a) = self.adding.get_untracked() else { return };
        let name = a.title.trim().to_owned();
        if name.is_empty() || (a.pick.is_empty() && a.edit.is_none()) {
            return;
        }
        let old = a.edit.as_ref().and_then(|id| self.app.peek(|d| d.projects.get(id).cloned()));
        let now = a.edit.as_ref().and_then(|id| self.app.paths.with_untracked(|p| p.get(id).cloned()));
        let moved = !a.pick.is_empty() && now.as_ref().is_none_or(|now| !same_path(now, &a.pick));
        if let (true, Some(Shelf::Failed(why))) = (moved, self.trees.with_untracked(|t| t.get(TRY).cloned())) {
            return self.app.say(why);
        }
        let last = self.app.peek(|d| d.live_projects().iter().map(|p| p.order).fold(0.0, f64::max));
        let base = old.clone().unwrap_or(Project { order: last + 1.0, ..Project::default() });
        let save = Action::Save(vec![Project { name: name.clone(), icon: or_folder(&a.icon).to_owned(), hue: a.hue, ..base }.into()]);
        spawn_local(async move {
            let reply = match self.app.act(save).await {
                Ok(r) => r,
                Err(e) => return self.app.say(e.0),
            };
            let Some(id) = old.map(|p| p.id).or_else(|| reply.made.first().cloned()) else { return };
            let linked = if moved { api::link(&id, Some(&a.pick)).await } else { Ok(()) };
            if linked.is_ok() && moved {
                self.app.paths.update(|p| {
                    p.insert(id.clone(), a.pick.clone());
                });
            }
            self.unfold(&id, true);
            self.go_place(Place::root(id));
            match linked {
                Err(e) => self.app.say(e.0),
                Ok(()) if a.edit.is_some() => self.app.say_undo(t!("Đã lưu {name}", name), reply.batch),
                Ok(()) => self.app.say_undo(t!("Đã thêm {name}. File vẫn nằm yên chỗ cũ", name), reply.batch),
            }
        });
    }
}

fn under(path: &str, root: &str) -> bool {
    same_path(path, root) || inside(path, root).is_some()
}

/// Nơi lớn nhất chứa thư mục đang đứng, như `D:`.
fn root_of(roots: &[Root], at: &str) -> Option<Root> {
    roots.iter().filter(|r| under(at, &r.path)).max_by_key(|r| r.path.len()).cloned()
}

#[derive(Clone, PartialEq)]
struct Spot {
    path: String,
    label: String,
    icon: String,
    on: bool,
}

#[derive(Clone, PartialEq)]
struct Line {
    dir: DirInfo,
    note: String,
    icon: String,
    hue: &'static str,
    on: bool,
    have: bool,
}

#[derive(Clone, PartialEq)]
struct Peek {
    key: String,
    title: String,
    look: Look,
}

/// Mọi thứ hai cỡ màn cùng dùng.
#[derive(Clone, Copy)]
struct Picker {
    s: State,
    places: Memo<Vec<Spot>>,
    rows: Memo<Vec<Line>>,
    tiles: Memo<(Vec<Peek>, usize)>,
}

impl Picker {
    fn new(s: State) -> Picker {
        let places = Memo::new(move |_| {
            let at = s.adding.with(|a| a.as_ref().map(|a| a.at.clone()).unwrap_or_default());
            let roots = s.roots.get().unwrap_or_default();
            let top = root_of(&roots, &at).map(|r| r.path);
            roots.into_iter().map(|r| Spot { on: top.as_ref() == Some(&r.path), path: r.path, label: r.name, icon: r.icon }).collect()
        });
        let rows = Memo::new(move |_| {
            let Some(a) = s.adding.get() else { return vec![] };
            let Some(Ok(dirs)) = s.dirs.get() else { return vec![] };
            let clock = s.app.clock.get();
            let taken: Vec<(String, String, Hue)> = s.app.paths.with(|p| {
                let look = |x: &&Project| Some((p.get(&x.id)?.clone(), x.icon().to_owned(), x.hue));
                s.app.with(|d| d.live_projects().iter().filter(|x| Some(&x.id) != a.edit.as_ref()).filter_map(look).collect())
            });
            dirs.into_iter()
                .map(|dir| {
                    let on = !a.pick.is_empty() && same_path(&dir.path, &a.pick);
                    let mine = taken.iter().find(|x| same_path(&x.0, &dir.path));
                    let have = mine.is_some();
                    let (icon, hue) = match mine {
                        _ if on => (or_folder(&a.icon).to_owned(), a.hue.as_str()),
                        Some((_, icon, hue)) => (icon.clone(), hue.as_str()),
                        None => (or_folder("").to_owned(), "yellow"),
                    };
                    let note = if have { t!("Đã có trong Profile").into() } else { dir_note(&dir, clock.day_of(dir.modified), clock.today()) };
                    Line { note, icon, hue, on, have, dir }
                })
                .collect()
        });
        let tiles = Memo::new(move |_| {
            let files = with_tree(s, TRY, |t| (t.files.iter().take(TILES).map(|f| Item::disk(TRY, f)).collect::<Vec<_>>(), t.files.len()));
            let (mut some, all) = files.unwrap_or_default();
            if all > TILES {
                some.truncate(TILES - 1);
            }
            s.read_notes(some.iter());
            let left = all - some.len();
            (some.into_iter().map(|i| Peek { look: s.look(&i), key: i.key, title: i.title }).collect(), left)
        });
        Picker { s, places, rows, tiles }
    }

    fn get<T: Send + Sync + PartialEq + Clone + Default + 'static>(self, f: impl Fn(&Adding) -> T + Send + Sync + 'static) -> Signal<T> {
        let s = self.s;
        calc(move || s.adding.with(|a| a.as_ref().map(&f).unwrap_or_default()))
    }

    /// Đường dẫn đang đứng. Ở ngay một chỗ lớn thì gọi bằng tên của nó.
    fn path(self) -> Signal<String> {
        let s = self.s;
        calc(move || {
            let at = s.adding.with(|a| a.as_ref().map(|a| a.at.clone()).unwrap_or_default());
            let top = s.roots.with(|r| r.as_ref().and_then(|r| root_of(r, &at)));
            top.filter(|r| same_path(&r.path, &at)).map_or(at, |r| r.name)
        })
    }

    fn can_go_up(self) -> Signal<bool> {
        let s = self.s;
        calc(move || {
            let at = s.adding.with(|a| a.as_ref().map(|a| a.at.clone()).unwrap_or_default());
            s.roots.with(|r| r.as_ref().and_then(|r| root_of(r, &at))).is_some_and(|r| !same_path(&r.path, &at))
        })
    }

    fn up(self) {
        let at = self.s.adding.with_untracked(|a| a.as_ref().map(|a| out_of(&a.at)).unwrap_or_default());
        self.s.open_dir(at, false);
    }

    fn press(self, x: &Line) {
        // Thư mục chỉ chứa thư mục khác thì bấm là đi vào, vì chọn nó cũng chưa có gì để xem.
        if x.dir.deep && x.dir.files == 0 {
            return self.s.open_dir(x.dir.path.clone(), false);
        }
        if x.have {
            return self.s.app.say(t!("{} đã có trong Profile", x.dir.name));
        }
        self.s.pick_dir(x.dir.path.clone());
    }

    /// Đã chọn thư mục, hoặc đang sửa một Project có sẵn.
    fn has(self) -> Signal<bool> {
        self.get(|a| !a.pick.is_empty() || a.edit.is_some())
    }

    fn picked(self) -> Signal<bool> {
        self.get(|a| !a.pick.is_empty())
    }

    fn full(self) -> Signal<String> {
        self.get(|a| a.pick.clone())
    }

    fn title(self) -> Signal<String> {
        self.get(|a| a.title.clone())
    }

    fn icon(self) -> Signal<String> {
        self.get(|a| or_folder(&a.icon).to_owned())
    }

    fn icons(self) -> Signal<bool> {
        self.get(|a| a.icons)
    }

    fn set_icon(self, icon: String) {
        self.s.adding.update(|a| if let Some(a) = a { a.icon = icon });
    }

    fn flip_icons(self) {
        self.s.adding.update(|a| if let Some(a) = a { a.icons = !a.icons });
    }

    fn hue(self) -> Signal<&'static str> {
        self.get(|a| a.hue.as_str())
    }

    fn set_title(self, t: String) {
        self.s.adding.update(|a| if let Some(a) = a { a.title = t });
    }

    fn set_hue(self, h: &str) {
        self.s.adding.update(|a| if let Some(a) = a { a.hue = Hue::parse(h).unwrap_or(a.hue) });
    }

    fn sum(self) -> Signal<String> {
        let (s, picked) = (self.s, self.picked());
        calc(move || {
            if !picked.get() {
                return t!("Project này chưa có thư mục trên máy này").into();
            }
            s.trees.with(|t| match t.get(TRY) {
                Some(Shelf::Ready(t)) => summary(&t.files),
                Some(Shelf::Failed(why)) => why.clone(),
                _ => t!("Đang đọc thư mục").into(),
            })
        })
    }

    /// Những thư mục app bỏ qua khi đọc.
    fn skip(self) -> Signal<String> {
        let s = self.s;
        calc(move || with_tree(s, TRY, |t| skipped(&t.skipped)).unwrap_or_default())
    }

    fn more(self) -> Signal<String> {
        let tiles = self.tiles;
        calc(move || tiles.with(|t| if t.1 > 0 { format!("+{}", t.1) } else { String::new() }))
    }

    /// Vì sao danh sách bên trái đang trống.
    fn nothing(self) -> Signal<String> {
        let s = self.s;
        calc(move || match (s.dirs.get(), s.roots.with(|r| r.as_ref().map(Vec::len))) {
            (Some(Err(why)), _) => why,
            (_, Some(0)) => t!("Thư mục được chọn ở app trên máy tính. Project ở đó sẽ hiện ra đây.").into(),
            (Some(Ok(d)), _) if d.is_empty() => t!("Trong này không có thư mục nào").into(),
            _ => String::new(),
        })
    }

    fn cancel(self) {
        self.s.go(self.s.view.get_untracked(), None);
    }

    fn save_label(self) -> Signal<String> {
        self.get(|a| if a.edit.is_some() { t!("Lưu") } else { t!("Thêm vào Profile") }.to_owned())
    }

    fn save_icon(self) -> Signal<String> {
        self.get(|a| if a.edit.is_some() { "check" } else { "plus" }.to_owned())
    }

    fn heading(self) -> Signal<String> {
        self.get(|a| if a.edit.is_some() { t!("Sửa project") } else { t!("Thêm project từ máy") }.to_owned())
    }
}

#[component]
fn Places(w: Picker) -> impl IntoView {
    view! {
        <Each list=w.places key=|_, p| p.path.clone() let:p>
            <Chip label=sig!(p.label) icon=sig!(p.icon) on=sig!(p.on) on_press=move |_| w.s.open_dir(p.with_untracked(|p| p.path.clone()), false) />
        </Each>
    }
}

#[component]
fn OneDir(w: Picker, r: Signal<Line>) -> impl IntoView {
    view! {
        <FolderPick title=calc(move || r.with(|r| r.dir.name.clone())) note=sig!(r.note) icon=sig!(r.icon) hue=sig!(r.hue) on=sig!(r.on) deep=calc(move || r.with(|r| r.dir.deep))
            on_press=move |_| w.press(&r.get_untracked())
            on_enter=move |_| w.s.open_dir(r.with_untracked(|r| r.dir.path.clone()), false) />
    }
}

/// Danh sách bên trái trống thì nói vì sao.
#[component]
fn Nothing(w: Picker) -> impl IntoView {
    let why = w.nothing();
    view! {
        <Show when=yes!(why)>
            <div style="padding: 14px 10px; color: var(--ink-2); font-size: 15px; line-height: 1.45; overflow-wrap: anywhere">{txt!(why)}</div>
        </Show>
    }
}

/// "File vẫn nằm yên chỗ cũ"
#[component]
fn Promise(w: Picker) -> impl IntoView {
    let phone = w.s.phone;
    let (boxed, zet, head, text) = if phone {
        ("padding: 10px 14px 10px 8px; border-radius: 18px; background: var(--sun); display: flex; align-items: center; gap: 10px", 56.0, 18, "font-size: 14px; line-height: 1.4; color: var(--sun-ink); overflow-wrap: anywhere")
    } else {
        ("padding: 12px 18px 12px 12px; border-radius: 18px; background: var(--sun); display: flex; align-items: center; gap: 14px", 62.0, 19, "font-size: 15px; line-height: 1.45; color: var(--sun-ink)")
    };
    let (full, skip) = (w.full(), w.skip());
    view! {
        <div style=boxed>
            <Zet size=zet hands=true mood="idle" />
            <div style="flex: 1; min-width: 0">
                <div style=format!("font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; font-size: {head}px; line-height: 1.25")>
                    {t!("File vẫn nằm yên chỗ cũ")}
                </div>
                <div style=text>
                    {t!("App đọc ngay tại ")}
                    <span>{txt!(full)}</span>
                    {t!(", không chép và không dời gì cả.")}
                    <Show when=yes!(skip)>
                        <span>
                            " "
                            <span>{txt!(skip)}</span>
                        </span>
                    </Show>
                </div>
            </div>
        </div>
    }
}

const NAME: &str = "width: 100%; height: 54px; box-sizing: border-box; padding: 0 16px; border: 2px solid var(--line); border-bottom-width: 5px; border-radius: 16px; outline-color: var(--blue); background: var(--paper); color: var(--ink); font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; font-size: 23px";

#[component]
fn NameInput(w: Picker) -> impl IntoView {
    let title = w.title();
    let look = NAME.replace("width: 100%;", "flex: 1; min-width: 0;");
    let on_key = move |e: ev::KeyboardEvent| {
        if e.key() == "Enter" && !crate::dom::typing(&e) {
            w.s.save_project();
        }
    };
    view! {
        <div style=format!("flex: {}; min-width: 0; display: flex; gap: 8px", if w.s.phone { "none" } else { "1 1 300px" })>
            <IconFold icon=w.icon() hue=w.hue() open=w.icons() tall=54.0 on_press=move |_| w.flip_icons() />
            <input aria-label=t!("Tên hiện trong Profile") prop:value=txt!(title) on:input:target=move |e| w.set_title(e.target().value()) on:keydown=on_key style=look />
        </div>
    }
}

/// Bảng icon, mở ra ngay dưới ô tên và đứng thay chỗ của các ô xem trước.
#[component]
fn Icons(w: Picker) -> impl IntoView {
    let on = w.icons();
    let phone = w.s.phone;
    view! {
        <Show when=yes!(on)>
            <IconPick icon=w.icon() hue=w.hue() phone=phone on_pick=move |i| w.set_icon(i) />
        </Show>
    }
}

#[component]
fn Buttons(w: Picker) -> impl IntoView {
    view! {
        <div style="display: flex; justify-content: flex-end; gap: 8px">
            <Button label=t!("Hủy") kind="plain" on_press=move |_| w.cancel() />
            <Button label=w.save_label() icon=w.save_icon() on_press=move |_| w.s.save_project() />
        </div>
    }
}

#[component]
pub fn AddDesk() -> impl IntoView {
    let s = State::here();
    let w = Picker::new(s);
    let on = calc(move || s.adding.with(Option::is_some));
    let (up, path, has, picked, more, sum, heading) = (w.can_go_up(), w.path(), w.has(), w.picked(), w.more(), w.sum(), w.heading());
    let none = calc(move || !has.get());
    let tiles = calc(move || w.tiles.with(|t| t.0.clone()));
    let icons = w.icons();
    let grid = calc(move || if icons.get() { "none" } else { "grid" });
    // Cửa sổ hẹp thì chữ xuống dòng nhiều hơn: cho khung cao thêm và cuộn, để ảnh xem thử không bị bẹp.
    let tall = calc(move || if s.w.get() < 800.0 { 720 } else { 560 });
    let here = calc(move || if up.get() { t!("Chọn “{}”", last_of(&path.get())) } else { String::new() });
    let pick_here = move |_: ev::MouseEvent| {
        let at = s.adding.with_untracked(|a| a.as_ref().map(|a| a.at.clone()).unwrap_or_default());
        s.pick_dir(at);
    };
    view! {
        <Show when=yes!(on)>
            <section aria-label=at!(heading) style="position: absolute; inset: 0; box-sizing: border-box; padding: 26px 30px 26px; display: flex; flex-direction: column; gap: 18px; overflow: auto; background: var(--page); animation: bz-rise .2s ease">
                <h2 style="margin: 0; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; font-size: 32px; line-height: 1.15">
                    {txt!(heading)}
                </h2>
                <div style=css!("flex: 1; min-height: {}px; display: flex; gap: 20px", tall)>
                    <div style="flex: 0 0 clamp(270px, 34%, 370px); min-width: 0; box-sizing: border-box; background: var(--paper); border: 2px solid var(--line); border-bottom-width: 7px; border-radius: 24px; padding: 16px; display: flex; flex-direction: column; gap: 14px">
                        <div style="display: flex; flex-wrap: wrap; gap: 6px">
                            <Places w=w />
                        </div>
                        <div style="min-height: 44px; display: flex; align-items: center; gap: 4px; border-top: 2px solid var(--line); padding-top: 8px">
                            <Show when=yes!(up)>
                                <IconButton icon="chevron-left" label=t!("Ra ngoài một bậc") kind="plain" size=40.0 glyph=19.0 w=3.2 on_press=move |_| w.up() />
                            </Show>
                            <span style="flex: 1; min-width: 0; padding-left: 4px; font-size: 16px; font-weight: 800; color: var(--ink-2); overflow: hidden; text-overflow: ellipsis; white-space: nowrap">
                                <span>{txt!(path)}</span>
                            </span>
                        </div>
                        <div data-scroll style="flex: 1; min-height: 0; overflow: auto; display: flex; flex-direction: column; gap: 4px">
                            <Each list=w.rows key=|_, r| r.dir.path.clone() let:r>
                                <OneDir w=w r=r />
                            </Each>
                            <Nothing w=w />
                        </div>
                    </div>
                    <div style="flex: 1 1 0; min-width: 0; box-sizing: border-box; background: var(--paper); border: 2px solid var(--line); border-bottom-width: 7px; border-radius: 24px; padding: 22px 24px 20px; display: flex; flex-direction: column; gap: 16px">
                        <Show when=yes!(none)>
                            <div style="flex: 1; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 12px; text-align: center; color: var(--ink-2); font-size: 17px">
                                <Zet size=110.0 mood="idle" />
                                {t!("Chọn một thư mục để xem bên trong có gì")}
                                <Show when=yes!(here)>
                                    <Button label=here kind="soft" icon="folder" on_press=pick_here />
                                </Show>
                            </div>
                        </Show>
                        <Show when=yes!(has)>
                            <div style="flex: 1; min-height: 0; display: flex; flex-direction: column; gap: 14px">
                                <div style="display: flex; flex-wrap: wrap; align-items: center; gap: 12px 16px">
                                    <NameInput w=w />
                                    <ColorPick hue=w.hue() on_pick=move |h| w.set_hue(h) />
                                </div>
                                <Icons w=w />
                                <div style="font-size: 16px; font-weight: 800; color: var(--ink-2)">
                                    <span>{txt!(sum)}</span>
                                </div>
                                <div style=css!("flex: 1; min-height: 0; display: {}; grid-template-columns: repeat(4, minmax(0, 1fr)); grid-template-rows: repeat(2, minmax(0, 1fr)); gap: 12px", grid)>
                                    <Each list=tiles key=|_, f| f.key.clone() let:f>
                                        <div style="min-width: 0; min-height: 0; display: flex; flex-direction: column; gap: 6px">
                                            <div style="flex: 1; min-height: 0; border-radius: 16px; overflow: hidden">
                                                <FileThumb f=sig!(f.look) mark=40.0 {..} style="height: 100%" />
                                            </div>
                                            <div style="font-size: 14px; line-height: 1.25; color: var(--ink-2); overflow: hidden; text-overflow: ellipsis; white-space: nowrap">
                                                <span>{txt!(f.title)}</span>
                                            </div>
                                        </div>
                                    </Each>
                                    <Show when=yes!(more)>
                                        <div style="min-width: 0; min-height: 0; display: flex; flex-direction: column; gap: 6px">
                                            <div style="flex: 1; min-height: 0; border-radius: 16px; background: var(--soft); display: flex; align-items: center; justify-content: center; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; font-size: 27px; color: var(--ink-2)">
                                                <span>{txt!(more)}</span>
                                            </div>
                                            <div style="font-size: 14px; line-height: 1.25; color: var(--ink-2)">
                                                {t!("file nữa")}
                                            </div>
                                        </div>
                                    </Show>
                                </div>
                            </div>
                            <Show when=yes!(picked)>
                                <Promise w=w />
                            </Show>
                            <Buttons w=w />
                        </Show>
                    </div>
                </div>
            </section>
        </Show>
    }
}

#[component]
pub fn AddPage() -> impl IntoView {
    let s = State::here();
    let w = Picker::new(s);
    let on = calc(move || s.adding.with(Option::is_some));
    let (up, path, has, picked, more, sum) = (w.can_go_up(), w.path(), w.has(), w.picked(), w.more(), w.sum());
    let tiles = calc(move || w.tiles.with(|t| t.0.clone()));
    let icons = w.icons();
    let grid = calc(move || if icons.get() { "none" } else { "grid" });
    // Đóng tấm này lại để chọn thư mục khác. Đang sửa một Project thì đóng là thôi sửa.
    let drop = move |_: ev::MouseEvent| {
        if s.adding.with_untracked(|a| a.as_ref().is_some_and(|a| a.edit.is_some())) {
            w.cancel();
        } else {
            s.adding.update(|a| if let Some(a) = a { a.pick.clear() });
        }
    };
    view! {
        <Show when=yes!(on)>
            <Page title=w.heading() on_back=move |_| w.cancel()>
                <div style="flex: none; padding: 14px 12px 0; display: flex; flex-wrap: wrap; gap: 6px">
                    <Places w=w />
                </div>
                <div style="flex: none; min-height: 48px; margin: 8px 12px 0; border-bottom: 2px solid var(--line); display: flex; align-items: center; gap: 4px">
                    <Show when=yes!(up)>
                        <IconButton icon="chevron-left" label=t!("Ra ngoài một bậc") kind="plain" size=44.0 glyph=20.0 w=3.2 on_press=move |_| w.up() />
                    </Show>
                    <span style="flex: 1; min-width: 0; padding-left: 4px; font-size: 16px; font-weight: 800; color: var(--ink-2); overflow: hidden; text-overflow: ellipsis; white-space: nowrap">
                        <span>{txt!(path)}</span>
                    </span>
                </div>
                <div data-scroll style="flex: 1; min-height: 0; overflow: auto; box-sizing: border-box; padding: 10px 12px 30px; display: flex; flex-direction: column; gap: 4px">
                    <Each list=w.rows key=|_, r| r.dir.path.clone() let:r>
                        <div style="flex: none">
                            <OneDir w=w r=r />
                        </div>
                    </Each>
                    <Nothing w=w />
                </div>
            </Page>
            <Show when=yes!(has)>
                <Sheet title="" label=w.title() on_close=drop>
                    <div style="display: flex; flex-direction: column; gap: 14px">
                        <NameInput w=w />
                        <Icons w=w />
                        <ColorPick phone=true hue=w.hue() on_pick=move |h| w.set_hue(h) />
                        <div style="font-size: 15px; font-weight: 800; color: var(--ink-2)">
                            <span>{txt!(sum)}</span>
                        </div>
                        <div style=css!("display: {}; grid-template-columns: repeat(4, minmax(0, 1fr)); gap: 12px 10px", grid)>
                            <Each list=tiles key=|_, f| f.key.clone() let:f>
                                <div style="min-width: 0">
                                    <div style="height: 88px; border-radius: 16px; overflow: hidden">
                                        <FileThumb f=sig!(f.look) mark=36.0 {..} style="height: 100%" />
                                    </div>
                                    <div style="margin-top: 5px; font-size: 13px; line-height: 1.25; color: var(--ink-2); overflow: hidden; text-overflow: ellipsis; white-space: nowrap">
                                        <span>{txt!(f.title)}</span>
                                    </div>
                                </div>
                            </Each>
                            <Show when=yes!(more)>
                                <div style="min-width: 0">
                                    <div style="height: 88px; border-radius: 16px; background: var(--soft); display: flex; align-items: center; justify-content: center; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; font-size: 24px; color: var(--ink-2)">
                                        <span>{txt!(more)}</span>
                                    </div>
                                    <div style="margin-top: 5px; font-size: 13px; line-height: 1.25; color: var(--ink-2)">
                                        {t!("file nữa")}
                                    </div>
                                </div>
                            </Show>
                        </div>
                        <Show when=yes!(picked)>
                            <Promise w=w />
                        </Show>
                        <Buttons w=w />
                    </div>
                </Sheet>
            </Show>
        </Show>
    }
}
