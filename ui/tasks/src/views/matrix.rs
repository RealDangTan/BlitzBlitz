//! Priority matrix: mỗi việc một chấm, đứng ở đâu cũng được. Từ `mapVals` của bản vẽ.
use crate::prelude::*;
use crate::screen::board::SCROLLER;
use blitz_core::list::Place;
use blitz_core::{INBOX, fmt};
use std::collections::HashSet;

/// Màu của chấm là Section. Danh sách gom nhiều nơi thì màu là nơi để.
#[derive(Clone, Default, PartialEq)]
struct Map {
    dots: Vec<MapDot>,
    groups: Vec<MapGroup>,
}

fn map(d: &Data, today: Day, place: &Place, lanes: &[blitz_core::list::Lane], hold: &[Id]) -> Map {
    let one = place.has_sections();
    let mut seen = HashSet::new();
    let mut groups: Vec<MapGroup> = if one {
        let all = d.sections_of(place.folder());
        all.into_iter().map(|s| MapGroup { id: s.id.clone(), title: s.name.clone(), hue: s.hue.as_str() }).collect()
    } else {
        let inbox = MapGroup { id: INBOX.into(), title: "Inbox".into(), hue: "sky" };
        std::iter::once(inbox).chain(d.live_folders().into_iter().map(|f| MapGroup { id: f.id.clone(), title: f.name.clone(), hue: f.hue.as_str() })).collect()
    };
    let dots: Vec<MapDot> = lanes
        .iter()
        .flat_map(|l| &l.tasks)
        .filter(|t| t.is_todo() && (t.done_at.is_none() || hold.contains(&t.id)) && seen.insert(t.id.clone()))
        .map(|t| {
            let group = if one { d.section_of(t).unwrap_or_default() } else { d.folder_of(t).unwrap_or(INBOX) };
            let due = t.deadline.map(|day| t!("hạn {}", fmt::date(day, today)));
            MapDot {
                id: t.id.clone(),
                title: t.title.clone(),
                spot: t.spot,
                priority: t.priority,
                effort: t.effort,
                group: group.to_owned(),
                hue: groups.iter().find(|g| g.id == group).map_or("gray", |g| g.hue),
                done: t.done_at.is_some(),
                selected: false,
                lifted: false,
                date: std::iter::once(fmt::when(t, today)).filter(|s| !s.is_empty()).chain(due).collect::<Vec<_>>().join(", "),
                place: d.place_name(t),
                tags: t.tags.iter().filter_map(|id| d.tags.get(id)).cloned().collect(),
            }
        })
        .collect();
    if dots.iter().any(|t| t.group.is_empty()) {
        groups.push(MapGroup { id: String::new(), title: t!("Chưa có section").into(), hue: "gray" });
    }
    Map { dots, groups }
}

#[component]
pub fn MatrixView() -> impl IntoView {
    let s = State::here();
    let on = calc(move || s.shown() == Some(Look::Matrix));
    view! {
        <Show when=yes!(on)>
            <Board />
        </Show>
    }
}

#[component]
fn Board() -> impl IntoView {
    let s = State::here();
    let phone = s.phone;
    let base = s.app.memo(move |d, clock| s.place.with(|p| s.lanes.with(|l| s.hold.with(|h| map(d, clock.today(), p, l, h)))));
    let tasks = calc(move || {
        let (sel, flash) = (s.sel.get(), s.flash.get());
        let lifted = s.drag.with(|d| d.as_ref().map(|d| d.id.clone()));
        let mut dots = base.with(|m| m.dots.clone());
        for t in &mut dots {
            let me = Some(&t.id);
            t.selected = sel.as_ref() == me || flash.as_ref() == me;
            t.lifted = lifted.as_ref() == me;
        }
        dots
    });
    let groups = calc(move || base.with(|m| m.groups.clone()));
    let by = calc(move || if s.place.with(Place::has_sections) { "section" } else { t!("nơi để") }.to_owned());
    let scope = calc(move || s.place.with(|p| format!("{p:?}")));
    let dragging = calc(move || s.drag.with(Option::is_some));
    let slim = calc(move || crate::screen::fit::narrow(s));
    let room = calc(move || match (s.bare.get(), slim.get()) {
        (true, _) => 18,
        _ if phone => 96,
        (_, true) => 124,
        _ => 104,
    });
    let (least, pad) = if phone { (0, "10px 12px") } else { (600, "12px 22px") };
    view! {
        <div data-scroll style=SCROLLER>
            <div style=move || format!("height: 100%; min-height: {least}px; box-sizing: border-box; padding: {pad} {}px", room.get())>
                <PriorityMap phone=phone tasks=tasks groups=groups by=by scope=scope over=s.over dragging=dragging slim=slim
                    on_aim=move |spot: Spot| s.aim.set_value(Some(spot))
                    on_open=move |id: Id| s.open(id)
                    on_grab=move |(id, e): (Id, ev::PointerEvent)| s.grab_task(&id, e)
                    {..} style="height: 100%" />
            </div>
        </div>
    }
}
