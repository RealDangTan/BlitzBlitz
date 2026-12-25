//! Từ BlockForm.dc.html của bản vẽ. Ô sửa một khối. Mỗi kiểu khối có ô nhập riêng, nên không ai phải viết Markdown.
use crate::prelude::*;
use blitz_core::act::Tile;
use blitz_core::{Block, BlockKind, Pair, Stop};

/// Khối đang viết dở.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BlockDraft {
    /// `id` trống là khối mới. Phần đầu trang thì mượn `title` cho tên, `text` cho lời giới thiệu, `pairs` cho liên hệ.
    pub block: Block,
    pub tiles: Vec<Tile>,
    /// Khối mới chưa chọn kiểu.
    pub picking: bool,
    /// Đang sửa phần đầu trang chứ không phải một khối.
    pub hero: bool,
}

impl BlockDraft {
    /// Một khối mới, có sẵn một dòng trống để gõ.
    pub fn new(title: &str, kind: BlockKind) -> BlockDraft {
        let mut d = BlockDraft { block: Block { title: title.into(), kind, ..Block::default() }, ..BlockDraft::default() };
        d.add_row();
        d
    }

    fn add_row(&mut self) {
        match self.block.kind {
            BlockKind::Text => {}
            // Mốc mới nhất đứng trên cùng.
            BlockKind::Stops => self.block.stops.insert(0, Stop::default()),
            BlockKind::Tiles => self.tiles.push(Tile::default()),
            BlockKind::Chips | BlockKind::Pairs => self.block.pairs.push(Pair::default()),
        }
    }
}

/// Kiểu, tên, ví dụ, icon và màu.
const KINDS: [(BlockKind, &str, &str, &str, &str); 5] = [
    (BlockKind::Stops, vi!("Mốc thời gian"), vi!("Việc đã làm, trường đã học"), "briefcase", "sky"),
    (BlockKind::Chips, vi!("Nhóm thẻ"), vi!("Design: Figma, Icon"), "tags", "grape"),
    (BlockKind::Tiles, vi!("Ô nhỏ"), vi!("Sở thích, nối được với habit"), "heart", "pink"),
    (BlockKind::Pairs, vi!("Hai cột"), vi!("Tiếng Anh: đọc và viết tốt"), "list", "mint"),
    (BlockKind::Text, vi!("Đoạn chữ"), vi!("Vài câu về bạn"), "text-align-start", "coral"),
];

const FIELD: &str = "width: 100%; height: 46px; box-sizing: border-box; padding: 0 14px; border: 2px solid var(--line); border-bottom-width: 5px; border-radius: 14px; outline-color: var(--blue); background: var(--paper); color: var(--ink)";
const AREA: &str = "display: block; width: 100%; field-sizing: content; resize: none; box-sizing: border-box; padding: 11px 14px; border: 2px solid var(--line); border-bottom-width: 5px; border-radius: 14px; outline-color: var(--blue); background: var(--paper); color: var(--ink); font: 700 16px/1.5 Nunito, sans-serif";
const NAME: &str = "display: block; margin-bottom: 5px; font-weight: 800; color: var(--ink-2)";

#[component]
pub fn BlockForm(
    #[prop(into)] draft: Signal<BlockDraft>,
    /// Các habit đang giữ, để nối với một ô.
    #[prop(into, optional)]
    habits: Signal<Vec<(Id, String)>>,
    #[prop(optional)] phone: bool,
    #[prop(into, optional)] on_draft: On<BlockDraft>,
    #[prop(into, optional)] on_save: On,
    #[prop(into, optional)] on_cancel: On,
    #[prop(into, optional)] on_drop: On,
) -> impl IntoView {
    let (pad, foot, kinds) = if phone { ("14px 14px 24px", "10px 14px 14px", 1) } else { ("4px 26px 22px", "14px 22px 16px", 2) };
    let picking = calc(move || draft.with(|d| d.picking));
    let writing = calc(move || !picking.get());
    let hero = Memo::new(move |_| draft.with(|d| d.hero));
    let kind = Memo::new(move |_| draft.with(|d| d.block.kind));
    let has_text = calc(move || hero.get() || kind.get() == BlockKind::Text);
    let has_stops = calc(move || !hero.get() && kind.get() == BlockKind::Stops);
    let has_tiles = calc(move || !hero.get() && kind.get() == BlockKind::Tiles);
    let has_pairs = calc(move || hero.get() || matches!(kind.get(), BlockKind::Chips | BlockKind::Pairs));
    let can_drop = calc(move || draft.with(|d| !d.hero && !d.block.id.is_empty()));
    let change = move |f: &dyn Fn(&mut BlockDraft)| {
        let mut d = draft.get_untracked();
        f(&mut d);
        on_draft.call(d);
    };
    let name_say = calc(move || if hero.get() { t!("Tên của bạn") } else { t!("Tên khối") });
    let text_say = calc(move || if hero.get() { t!("Một câu về bạn") } else { t!("Nội dung") });
    let tall = calc(move || if hero.get() { 50 } else { 132 });
    let more = calc(move || match kind.get() {
        BlockKind::Stops => t!("Thêm mốc"),
        BlockKind::Tiles => t!("Thêm ô"),
        BlockKind::Chips => t!("Thêm nhóm"),
        _ => t!("Thêm dòng"),
    });
    let can_more = calc(move || !has_text.get() || hero.get());
    let tip = calc(move || {
        if has_tiles.get() {
            return t!("Bấm vào nhãn có ngọn lửa để đổi habit được nối.");
        }
        let bold = draft.with(|d| d.block.text.contains("**") || d.block.stops.iter().any(|s| s.text.contains("**")));
        if bold { t!("Chữ nằm giữa hai cặp dấu ** thì in đậm.") } else { "" }
    });
    let title = calc(move || draft.with(|d| d.block.title.clone()));
    let text = calc(move || draft.with(|d| d.block.text.clone()));
    let pick = move || {
        KINDS
            .into_iter()
            .map(|(kind, name, eg, icon, hue)| {
                let press = move |_: ev::MouseEvent| {
                    let title = title.get_untracked();
                    on_draft.call(BlockDraft::new(&title, kind));
                };
                view! {
                    <button type="button" data-hue=hue on:click=press style="min-height: 116px; padding: 14px 16px; box-sizing: border-box; border: 2px solid var(--edge); border-bottom-width: 6px; border-radius: 18px; background: var(--tint); display: flex; flex-direction: column; align-items: flex-start; gap: 5px; color: var(--ink); font: 700 15px/1.35 Nunito, sans-serif; text-align: left; cursor: pointer">
                        <Icon icon=icon size=26.0 fill="var(--fill)" stroke="var(--ink)" w=2.0 />
                        <span style="font: 800 18px/1.2 'Baloo 2', Nunito, sans-serif">{t!(name)}</span>
                        <span style="color: var(--ink-2)">{t!(eg)}</span>
                    </button>
                }
            })
            .collect_view()
    };
    view! {
        <div>
            <div style="height: 100%; min-height: 0; width: 100%; display: flex; flex-direction: column; color: var(--ink); font: 700 16px/1.45 Nunito, sans-serif">
                <div data-scroll style=format!("flex: 1; min-height: 0; overflow: auto; box-sizing: border-box; padding: {pad}")>
                    <Show when=yes!(picking)>
                        <p style="margin: 0 0 14px; color: var(--ink-2)">
                            {t!("Khối này sẽ chứa gì?")}
                        </p>
                        <div style=format!("display: grid; grid-template-columns: repeat({kinds}, minmax(0, 1fr)); gap: 12px")>
                            {pick}
                        </div>
                    </Show>
                    <Show when=yes!(writing)>
                        <div style="display: flex; flex-direction: column; gap: 14px">
                            <label data-caption style="display: block">
                                <span style=NAME>{txt!(name_say)}</span>
                                <input prop:value=txt!(title) placeholder=move || if hero.get() { "" } else { t!("Ví dụ: Giải thưởng") } on:input=move |e| {
                                    let v = event_target_value(&e);
                                    change(&|d| d.block.title = v.clone());
                                } style=format!("{FIELD}; height: 50px; font: 800 20px 'Baloo 2', Nunito, sans-serif") />
                            </label>
                            <Show when=yes!(has_text)>
                                <label data-caption style="display: block">
                                    <span style=NAME>{txt!(text_say)}</span>
                                    <textarea rows="1" prop:value=txt!(text) on:input=move |e| {
                                        let v = event_target_value(&e);
                                        change(&|d| d.block.text = v.clone());
                                    } style=move || format!("{AREA}; min-height: {}px", tall.get()) />
                                </label>
                            </Show>
                            <Show when=yes!(has_stops)>
                                <Stops draft=draft on_draft=on_draft phone=phone />
                            </Show>
                            <Show when=yes!(has_pairs)>
                                <Pairs draft=draft on_draft=on_draft phone=phone />
                            </Show>
                            <Show when=yes!(has_tiles)>
                                <Tiles draft=draft on_draft=on_draft habits=habits phone=phone />
                            </Show>
                            <Show when=yes!(can_more)>
                                <div>
                                    <Button label=calc(move || more.get().to_owned()) icon="plus" kind="soft" on_press=move |_| change(&|d| if d.hero { d.block.pairs.push(Pair::default()) } else { d.add_row() }) />
                                </div>
                            </Show>
                            <Show when=yes!(tip)>
                                <p style="margin: 0; font-size: 15px; color: var(--ink-2)">
                                    {txt!(tip)}
                                </p>
                            </Show>
                        </div>
                    </Show>
                </div>
                <Show when=yes!(writing)>
                    <footer style=format!("flex: none; padding: {foot}; border-top: 2px solid var(--line); display: flex; align-items: center; gap: 8px")>
                        <Show when=yes!(can_drop)>
                            <Button label=t!("Xóa khối") kind="plain" on_press=on_drop />
                        </Show>
                        <span style="flex: 1" />
                        <Button label=t!("Hủy") kind="soft" on_press=on_cancel />
                        <Button label=t!("Lưu") on_press=on_save />
                    </footer>
                </Show>
            </div>
        </div>
    }
}

/// Mỗi mốc một thẻ: vị trí, nơi làm, thời gian và những gì đã làm được.
#[component]
fn Stops(draft: Signal<BlockDraft>, on_draft: On<BlockDraft>, phone: bool) -> impl IntoView {
    let (cols, wide) = if phone { ("minmax(0, 1fr) auto", "grid-column: 1 / -1") } else { ("repeat(2, minmax(0, 1fr))", "") };
    let rows = calc(move || draft.with(|d| d.block.stops.iter().cloned().enumerate().collect::<Vec<_>>()));
    let change = move |f: &dyn Fn(&mut Vec<Stop>)| {
        let mut d = draft.get_untracked();
        f(&mut d.block.stops);
        on_draft.call(d);
    };
    view! {
        <div style="display: flex; flex-direction: column; gap: 14px">
            <Each list=rows key=|i, _| i let:x>
                {
                    let i = x.with_untracked(|x| x.0);
                    let set = move |f: &dyn Fn(&mut Stop)| change(&|all| if let Some(s) = all.get_mut(i) { f(s) });
                    let get = move |f: fn(&Stop) -> &String| move || x.with(|x| f(&x.1).clone());
                    let say = move || x.with(|x| if x.1.title.is_empty() { t!("Mốc mới").to_owned() } else { x.1.title.clone() });
                    let drop_say = calc(move || x.with(|x| if x.1.title.is_empty() { t!("Xóa mốc này").to_owned() } else { t!("Xóa {}", x.1.title) }));
                    view! {
                        <section aria-label=say style=format!("position: relative; padding: 14px; border: 2px solid var(--line); border-radius: 18px; background: var(--page); display: grid; grid-template-columns: {cols}; gap: 10px")>
                            <input aria-label=t!("Vị trí") placeholder=t!("Vị trí, ví dụ Product Designer") prop:value=get(|s| &s.title) on:input=move |e| {
                                let v = event_target_value(&e);
                                set(&|s| s.title = v.clone());
                            } style=format!("{FIELD}; {wide}; font: 800 16px Nunito, sans-serif") />
                            <input aria-label=t!("Nơi làm") placeholder=t!("Nơi làm") prop:value=get(|s| &s.place) on:input=move |e| {
                                let v = event_target_value(&e);
                                set(&|s| s.place = v.clone());
                            } style=format!("{FIELD}; {wide}; font: 700 16px Nunito, sans-serif") />
                            <input aria-label=t!("Từ khi nào") placeholder=t!("6/2026 tới nay") prop:value=get(|s| &s.when) on:input=move |e| {
                                let v = event_target_value(&e);
                                set(&|s| s.when = v.clone());
                            } style=format!("{FIELD}; font: 700 16px Nunito, sans-serif") />
                            <div style="display: flex; justify-content: flex-end; gap: 2px">
                                {(i > 0).then(|| view! { <IconButton icon="arrow-up" label=t!("Đưa lên trên") kind="plain" size=44.0 glyph=21.0 w=2.6 on_press=move |_| change(&|all| if i < all.len() { all.swap(i - 1, i) }) /> })}
                                <IconButton icon="trash-2" label=drop_say kind="plain" size=44.0 glyph=21.0 on_press=move |_| change(&|all| if i < all.len() { drop(all.remove(i)) }) />
                            </div>
                            <textarea aria-label=t!("Đã làm được gì, mỗi dòng một ý") placeholder=t!("Đã làm được gì, mỗi dòng một ý") rows="2" prop:value=get(|s| &s.text) on:input=move |e| {
                                let v = event_target_value(&e);
                                set(&|s| s.text = v.clone());
                            } style=format!("{AREA}; grid-column: 1 / -1; min-height: 76px") />
                        </section>
                    }
                }
            </Each>
        </div>
    }
}

/// Mỗi dòng một tên và một nội dung: nhóm thẻ, hai cột, hoặc liên hệ ở đầu trang.
#[component]
fn Pairs(draft: Signal<BlockDraft>, on_draft: On<BlockDraft>, phone: bool) -> impl IntoView {
    let wide = if phone { "0 0 34%" } else { "0 0 190px" };
    let rows = calc(move || draft.with(|d| d.block.pairs.iter().cloned().enumerate().collect::<Vec<_>>()));
    let hero = calc(move || draft.with(|d| d.hero));
    let chips = calc(move || draft.with(|d| !d.hero && d.block.kind == BlockKind::Chips));
    let name_say = calc(move || if hero.get() { t!("Email, Web, Nơi ở") } else if chips.get() { t!("Tên nhóm") } else { t!("Tên") });
    let text_say = calc(move || if chips.get() { t!("Các thẻ, cách nhau bằng dấu phẩy") } else { t!("Nội dung") });
    let change = move |f: &dyn Fn(&mut Vec<Pair>)| {
        let mut d = draft.get_untracked();
        f(&mut d.block.pairs);
        on_draft.call(d);
    };
    view! {
        <div style="display: flex; flex-direction: column; gap: 10px">
            <Show when=yes!(hero)>
                <span style="margin-bottom: -5px; font-weight: 800; color: var(--ink-2)">{t!("Liên hệ")}</span>
            </Show>
            <Each list=rows key=|i, _| i let:x>
                {
                    let i = x.with_untracked(|x| x.0);
                    let name = move || x.with(|x| x.1.name.clone());
                    let text = move || x.with(|x| x.1.text.clone());
                    view! {
                        <div style="display: flex; align-items: center; gap: 8px">
                            <input aria-label=at!(name_say) placeholder=at!(name_say) prop:value=name on:input=move |e| {
                                let v = event_target_value(&e);
                                change(&|all| if let Some(p) = all.get_mut(i) { p.name = v.clone() });
                            } style=format!("{FIELD}; flex: {wide}; min-width: 0; font: 800 16px Nunito, sans-serif") />
                            <input aria-label=at!(text_say) placeholder=at!(text_say) prop:value=text on:input=move |e| {
                                let v = event_target_value(&e);
                                change(&|all| if let Some(p) = all.get_mut(i) { p.text = v.clone() });
                            } style=format!("{FIELD}; flex: 1; min-width: 0; font: 700 16px Nunito, sans-serif") />
                            <IconButton icon="trash-2" label=drop_label(name) kind="plain" size=44.0 glyph=21.0 on_press=move |_| change(&|all| if i < all.len() { drop(all.remove(i)) }) />
                        </div>
                    }
                }
            </Each>
        </div>
    }
}

/// Mỗi dòng một sở thích, kèm habit được nối. Bấm nhãn ngọn lửa thì sang habit kế tiếp.
#[component]
fn Tiles(draft: Signal<BlockDraft>, on_draft: On<BlockDraft>, habits: Signal<Vec<(Id, String)>>, phone: bool) -> impl IntoView {
    let wide = if phone { 128 } else { 176 };
    let rows = calc(move || draft.with(|d| d.tiles.iter().cloned().enumerate().collect::<Vec<_>>()));
    let change = move |f: &dyn Fn(&mut Vec<Tile>)| {
        let mut d = draft.get_untracked();
        f(&mut d.tiles);
        on_draft.call(d);
    };
    view! {
        <div style="display: flex; flex-direction: column; gap: 10px">
            <Each list=rows key=|i, _| i let:x>
                {
                    let i = x.with_untracked(|x| x.0);
                    let name = move || x.with(|x| x.1.name.clone());
                    let tied = calc(move || x.with(|x| habits.with(|all| all.iter().find(|h| Some(&h.0) == x.1.habit.as_ref()).cloned())));
                    let label = calc(move || tied.get().map_or_else(|| t!("Nối habit").to_owned(), |h| h.1));
                    let next = move |_: ev::MouseEvent| {
                        let now = tied.get_untracked().map(|h| h.0);
                        let to = habits.with_untracked(|all| match all.iter().position(|h| Some(&h.0) == now.as_ref()) {
                            Some(at) => all.get(at + 1).map(|h| h.0.clone()),
                            None => all.first().map(|h| h.0.clone()),
                        });
                        change(&|all| if let Some(t) = all.get_mut(i) { t.habit = to.clone() });
                    };
                    view! {
                        <div style="display: flex; align-items: center; gap: 8px">
                            <input aria-label=t!("Sở thích") placeholder=t!("Sở thích") prop:value=name on:input=move |e| {
                                let v = event_target_value(&e);
                                change(&|all| if let Some(t) = all.get_mut(i) { t.name = v.clone() });
                            } style=format!("{FIELD}; flex: 1; min-width: 0; font: 800 16px Nunito, sans-serif") />
                            <div style=format!("flex: none; width: {wide}px; display: flex")>
                                <Chip label=label icon="flame" hue="coral" on=calc(move || tied.with(Option::is_some)) on_press=next />
                            </div>
                            <IconButton icon="trash-2" label=drop_label(name) kind="plain" size=44.0 glyph=21.0 on_press=move |_| change(&|all| if i < all.len() { drop(all.remove(i)) }) />
                        </div>
                    }
                }
            </Each>
        </div>
    }
}

fn drop_label(name: impl Fn() -> String + Send + Sync + 'static) -> Signal<String> {
    calc(move || match name() {
        n if n.is_empty() => t!("Xóa dòng này").to_owned(),
        n => t!("Xóa {n}", n),
    })
}
