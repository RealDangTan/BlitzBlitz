//! Thanh Add task ở đáy, các bảng chọn mọc lên từ nó, và chỗ đứng của thông báo.
use super::dropped::Drop;
use super::pick::*;
use super::toast::{SaidToast, ToastSpot};
use crate::prelude::*;
use crate::views::{Added, added, chat_on, close_voice, finish_voice, hand_over, leave_voice, listen, read_pasted, spoken_so_far, undo_pasted};
use leptos::wasm_bindgen::{JsCast, closure::Closure};

/// Thêm việc đang gõ, cùng những việc khác tách ra từ câu vừa nói. Chưa có tên thì mở thanh ra để gõ; đếm ngày thì không cần
/// tên.
pub fn send(s: State) {
    // Đang nói dở thì bản nháp còn chưa đủ.
    if s.voice.with_untracked(Option::is_some) {
        return;
    }
    let (draft, more) = (s.draft.get_untracked(), s.more.get_untracked());
    let ready = draft.is_ready();
    if !ready && more.is_empty() {
        s.bar.set(true);
        s.focus_bar();
        return;
    }
    // Ảnh vừa chọn còn đang cất: đợi nó, kẻo việc vào bảng mà thiếu ảnh. `take` gọi lại hàm này.
    if s.taking.try_update_value(|(count, send)| {
        *send = *count > 0;
        *send
    }) == Some(true)
    {
        s.app.say(t!("Đang thêm file, xong là task vào bảng luôn"));
        return;
    }
    let home = s.home_draft();
    let all = ready.then(|| draft.clone()).into_iter().chain(more.clone()).map(|d| s.housed(d, &home)).collect();
    // Zét còn đang đọc câu này thì cứ để đọc nốt, rồi điền tiếp vào chính việc vừa thêm.
    let (early, seat) = (hand_over(s), s.seat.get_untracked());
    s.add_all(all, move |tasks| {
        let mut tasks = tasks.into_iter();
        let Some(task) = tasks.next() else { return };
        let id = task.id.clone();
        if let Some(spoken) = early {
            added(s, Added { spoken, draft, seat, home, task, more: more.into_iter().zip(tasks).collect() });
        }
        // Thanh thu lại rồi mới biết việc mới có bị che không.
        s.later("show", 320, move || s.reveal(&id));
    });
    batch(|| {
        s.draft.set(Draft::default());
        s.more.set(vec![]);
        s.pop.set(Pop::Shut);
        s.big.set(false);
        s.deep.set(false);
        s.sent.set(true);
    });
    s.focus_bar();
}

/// Mở hoặc đóng một bảng chọn của thanh.
fn flip(s: State, to: Pop) {
    batch(|| {
        let was_open = s.bar.get_untracked();
        s.pop.update(|p| *p = if *p == to { Pop::Shut } else { to });
        s.big.update(|b| *b = was_open && *b);
        s.bar.set(true);
        s.zet.set(false);
    });
    s.stay();
}

/// Cất các file rồi gắn vào việc đang soạn. Bảng đính kèm khép lại ngay, vì câu báo chỉ hiện khi không bị bảng nào che.
fn take(s: State, files: Vec<web_sys::File>, put: impl Fn(Attach) + 'static) {
    s.pop.set(Pop::Shut);
    s.stay();
    s.taking.update_value(|t| t.0 += 1);
    spawn_local(async move {
        let kept = keep_files(s.app, files).await;
        kept.all.into_iter().for_each(put);
        let due = s.taking.try_update_value(|(count, send)| {
            *count -= 1;
            *count == 0 && std::mem::take(send)
        });
        if due == Some(true) && s.draft.with_untracked(Draft::is_ready) {
            send(s);
        }
        if let Some(why) = kept.trouble {
            s.app.say(why);
        }
    });
}

fn attach(s: State, a: Attach) {
    s.draft.update(|d| d.note = with_lines(&d.note, &[a]));
    s.pop.set(Pop::Shut);
    s.deep.set(true);
    s.stay();
    s.later("bottom", 320, move || {
        let note = s.bar_box.get_untracked().and_then(|b| b.query_selector("[data-note]").ok().flatten());
        if let Some(note) = note {
            super::pointer::scroll_by(&note, 0.0, note.scroll_height() as f64);
        }
    });
}

/// Bấm ra ngoài thanh thì nó thu lại, trừ khi đang gõ dở hay đang nói.
pub fn press_outside(s: State, e: &ev::PointerEvent) {
    if !s.bar.get_untracked() || s.pop.get_untracked() != Pop::Shut || s.voice.with_untracked(Option::is_some) {
        return;
    }
    let inside = e.target().and_then(|t| t.dyn_into::<web_sys::Node>().ok()).is_some_and(|t| s.bar_box.get_untracked().is_some_and(|b| b.contains(Some(&t))));
    if !inside && s.draft.with_untracked(|d| d.title.is_empty() && d.note.is_empty()) {
        s.bar.set(false);
        s.deep.set(false);
    }
}

fn enter(e: &ev::KeyboardEvent) -> bool {
    e.key() == "Enter" && !e.is_composing()
}

/// Chữ đang được dán vào cuối ô tên: những gì đứng trước nó, và chính nó. Dán vào giữa câu hay vào mô tả thì `None`.
fn pasted_at_end(s: State, e: &ev::ClipboardEvent) -> Option<(String, String)> {
    let at = e.target()?.dyn_into::<web_sys::HtmlInputElement>().ok()?;
    if s.bar_in.get_untracked()? != at {
        return None;
    }
    let before = before_end(&at.value(), at.selection_start().ok()??, at.selection_end().ok()??)?;
    Some((before, e.clipboard_data()?.get_data("text/plain").ok()?))
}

/// Phần chữ đứng trước chỗ đang chọn, nếu chỗ đó chạy tới hết ô. Trình duyệt đếm theo UTF-16.
fn before_end(text: &str, from: u32, to: u32) -> Option<String> {
    let all: Vec<u16> = text.encode_utf16().collect();
    let before = all.get(..from as usize)?;
    (to as usize == all.len()).then(|| String::from_utf16_lossy(before))
}

/// Cửa sổ thấp thì bảng chọn không đủ chỗ ở trên thanh: hạ nó xuống, đè lên ô chữ, chừa lại hàng nút.
fn make_room(s: State, pops: NodeRef<html::Div>, gap: Signal<i32>) -> RwSignal<f64> {
    const BUTTONS: f64 = 70.0;
    let sink = RwSignal::new(0.0);
    Effect::new(move |_| {
        let (Some(pops), Some(bar), Some(board)) = (pops.get(), s.bar_box.get(), s.board.get()) else { return };
        let (a, b) = (pops.clone(), bar.clone());
        let read = Closure::<dyn Fn()>::new(move || {
            let (Some(gap), Some(now)) = (gap.try_get_untracked(), sink.try_get_untracked()) else { return };
            let above = (b.get_bounding_client_rect().top() - board.get_bounding_client_rect().top()) / s.scale();
            let room = above - gap as f64 - 8.0;
            let low = (a.offset_height() as f64 - room).min(b.offset_height() as f64 - BUTTONS).max(0.0).ceil();
            if low != now {
                sink.set(low);
            }
        });
        let Ok(watch) = web_sys::ResizeObserver::new(read.as_ref().unchecked_ref()) else { return };
        watch.observe(&pops);
        watch.observe(&bar);
        read.forget();
        on_cleanup(move || watch.disconnect());
    });
    sink
}

/// Hai bên thanh chừa lại bấy nhiêu cho góc Zét, cỡ đầy đủ và cỡ nhỏ.
const BESIDE_ZET: f64 = 284.0;
const BESIDE_SMALL_ZET: f64 = 154.0;

#[component]
pub fn AddBar() -> impl IntoView {
    let s = State::here();
    let phone = s.phone;
    let x = Sketch::bar(s);
    let narrow = calc(move || super::fit::narrow(s));
    let packed = calc(move || super::fit::top_fit(s) == super::fit::Fit::Tools);
    let room = calc(move || (!phone && narrow.get()).then(|| s.w.get() - BESIDE_SMALL_ZET));
    let shut = calc(move || !s.bar.get());
    let pop = calc(move || !phone && s.pop.get() != Pop::Shut);
    let is = move |p: Pop| calc(move || !phone && s.pop.get() == p);
    let (date, matrix, place, clip) = (is(Pop::Date), is(Pop::Matrix), is(Pop::Place), is(Pop::Clip));
    let noted = Memo::new(move |_| s.draft.with(|d| !d.note.is_empty()));
    let titled = Memo::new(move |_| s.draft.with(|d| !d.title.is_empty()));
    let said = calc(move || s.app.said.with(Option::is_some));
    let grown = calc(move || s.big.get() && (s.pop.get() == Pop::Shut || phone));
    let note_size = calc(move || match () {
        _ if pop.get() => {
            if narrow.get() {
                "slim"
            } else if noted.get() {
                "peek"
            } else {
                "small"
            }
        }
        _ if s.deep.get() || noted.get() => "tall",
        _ => "small",
    });
    let tall = calc(move || {
        let (big, deep, written) = (s.big.get(), s.deep.get(), noted.get());
        if phone {
            return match () {
                _ if shut.get() || !(big || deep || written) => "auto".into(),
                _ if big => "calc(100cqh - 10px)".into(),
                _ => "min(calc(100cqh - 10px), 400px)".to_owned(),
            };
        }
        let most = format!("calc(100cqh - {}px)", if said.get() { 96 } else { 34 });
        match () {
            _ if shut.get() || s.pop.get() != Pop::Shut => "auto".into(),
            _ if s.sent.get() && !big && !deep && !titled.get() && !written => "auto".into(),
            _ if big => most,
            _ if deep || written => format!("min({most}, max(440px, 72cqh))"),
            // Tablet: bàn phím che mất nửa màn thì ô này co theo, kẻo dòng tên việc khuất lên trên.
            _ if s.touch => format!("min({most}, max(340px, 46cqh))"),
            _ => "max(340px, 46cqh)".into(),
        }
    });
    let spot = move || {
        let (left, low, wide) = match (phone, shut.get()) {
            (true, true) => (10, 10, "calc(100% - 102px)".to_owned()),
            (true, false) => (0, 0, "100%".into()),
            // Bảng hẹp nhất: mở ra thì thanh chạy hết bề ngang, phủ lên góc Zét, để đủ chỗ cho hàng nút.
            (false, false) if packed.get() => (22, 18, "calc(100% - 44px)".into()),
            (false, _) => (22, 18, format!("calc(100% - {}px)", if narrow.get() { BESIDE_SMALL_ZET } else { BESIDE_ZET })),
        };
        format!("position: absolute; left: {left}px; bottom: {low}px; z-index: 6; width: {wide}; max-width: 860px")
    };
    let gap = calc(move || if !phone || s.bar.get() { 10 } else { 16 });
    let place_tall = calc(move || {
        // Đo lại mỗi lần mở bảng. Trang chưa xếp hình xong thì chiều cao là 0, khi đó coi như đủ chỗ.
        s.pop.track();
        let tall = s.board.get().map(|b| b.offset_height() as f64).filter(|h| *h > 0.0).unwrap_or(900.0);
        if narrow.get() || tall < 800.0 { (tall - 296.0).clamp(330.0, 560.0) } else { 560.0 }
    });
    let in_add = calc(move || if s.touch || s.bar.get() { String::new() } else { s.app.local.with(|l| l.keys.inadd.clone()) });
    let pops = NodeRef::<html::Div>::new();
    let sink = make_room(s, pops, gap);
    let above = move || {
        let (up, over) = (gap.get() as f64 - sink.get(), if sink.get() > 0.0 { "; z-index: 1" } else { "" });
        format!("position: absolute; left: 0; right: 0; bottom: calc(100% + {up}px); pointer-events: none{over}")
    };
    let veil = calc(move || phone && s.bar.get() && s.pop.get() == Pop::Shut);
    let toast = calc(move || {
        let covered = phone && (s.sel.with(Option::is_some) || chat_on(s));
        said.get() && s.pop.get() == Pop::Shut && !covered
    });
    let shut_pop = On::from(move |()| {
        s.pop.set(Pop::Shut);
        s.resume();
    });
    let rise = "pointer-events: auto; filter: drop-shadow(0 8px 14px rgba(35, 40, 74, .13)); animation: bz-rise .22s ease";
    let cover = "position: absolute; inset: 0; z-index: 5; width: 100%; padding: 0; border: 0; background: transparent; cursor: default";
    let (chosen_day, chosen_level) = (
        calc(move || x.counts() || s.draft.with(|d| d.plan.is_some())),
        calc(move || !x.counts() && s.draft.with(|d| d.priority != Priority::None || d.known_effort().is_some())),
    );
    let doc = StoredValue::new(None::<DocHandle>);
    let write = move || {
        s.deep.set(true);
        s.pop.set(Pop::Shut);
        s.later("write", 40, move || {
            if let Some(doc) = doc.try_get_value().flatten() {
                doc.first.call(());
            }
        });
    };
    let on_focus = move |_| {
        if !s.bar.get_untracked() {
            batch(|| {
                s.bar.set(true);
                s.big.set(false);
                s.sent.set(false);
                s.deep.set(false);
                s.zet.set(false);
            });
        }
    };
    // Thanh thu lại, hay sang màn khác, thì micro cũng phải tắt. Câu đã nói vẫn được đọc nốt.
    Effect::new(move |_| {
        if !s.bar.get() && s.voice.with_untracked(Option::is_some) {
            leave_voice(s);
        }
    });
    on_cleanup(move || {
        if s.voice.try_with_untracked(Option::is_some) == Some(true) {
            leave_voice(s);
        }
    });
    let hearing = calc(move || match s.voice.with(|v| v.as_ref().map(|v| v.step)) {
        None => "",
        Some(VoiceStep::Open) => "open",
        Some(VoiceStep::Listen) => "listen",
        Some(VoiceStep::Think) => "think",
    });
    let hint = calc(move || match hearing.get() {
        "open" => t!("Đang mở micro…"),
        "listen" => t!("Bạn nói đi…"),
        "think" => t!("Đang đổi giọng nói thành chữ…"),
        _ => "Add task",
    }.to_owned());
    let thought = calc(move || {
        let reading = hearing.get().is_empty() && s.spoken.with(|x| x.as_ref().is_some_and(|x| x.busy));
        if reading { t!("Zét đang đọc lại…").to_owned() } else { String::new() }
    });
    let send_say = calc(move || match s.more.with(Vec::len) + 1 {
        1 => t!("Thêm").to_owned(),
        n => t!("Thêm {n} task", n),
    });
    let on_key = move |e: ev::KeyboardEvent| {
        if s.voice.with_untracked(Option::is_some) {
            if enter(&e) {
                e.prevent_default();
                finish_voice(s);
            }
            return;
        }
        let undo = (e.ctrl_key() || e.meta_key()) && !e.shift_key() && !e.alt_key() && e.key().eq_ignore_ascii_case("z");
        if undo && undo_pasted(s) {
            e.prevent_default();
        } else if enter(&e) && !e.shift_key() {
            e.prevent_default();
            send(s);
        } else if e.key() == "ArrowDown" || enter(&e) {
            e.prevent_default();
            write();
        }
    };
    let on_note_key = move |e: ev::KeyboardEvent| {
        let own = e.target() == e.current_target();
        if enter(&e) && (e.ctrl_key() || e.meta_key()) {
            e.prevent_default();
            // Rời mô tả trước để chữ vừa gõ kịp vào bản nháp.
            s.focus_bar();
            send(s);
        } else if enter(&e) && own {
            e.prevent_default();
            write();
        }
    };
    // Bấm nút phóng to mà con trỏ vẫn ở chỗ đang gõ.
    let on_keep = move |e: ev::MouseEvent| {
        let Some(at) = document().active_element() else { return };
        let button = e.current_target().and_then(|t| t.dyn_into::<web_sys::Node>().ok());
        let typing = s.bar_box.get_untracked().is_some_and(|b| b.contains(Some(&at)));
        if typing && !button.is_some_and(|b| b.contains(Some(&at))) {
            e.prevent_default();
        }
    };
    let from_note = move |files: Vec<web_sys::File>| {
        // Đọc file lâu thì thanh có thể đã đóng; khi đó file vào thẳng bản nháp.
        take(s, files, move |a| match doc.try_get_value().flatten() {
            Some(doc) => doc.insert.call(a.line()),
            None => attach(s, a),
        });
    };
    // Dán ảnh vào ô tên thì nó vào mô tả, dán chữ thì đọc như câu nói. Trang mô tả tự lo phần dán của nó.
    let on_paste = move |e: ev::ClipboardEvent| {
        if e.default_prevented() {
            return;
        }
        let files = pasted(&e);
        if files.is_empty() {
            // Đang nói thì ô này khóa, chữ dán không vào được.
            if s.voice.with_untracked(Option::is_none)
                && let Some((before, said)) = pasted_at_end(s, &e)
            {
                read_pasted(s, before, said);
            }
            return;
        }
        e.prevent_default();
        take(s, files, move |a| attach(s, a));
    };
    view! {
        <Show when=yes!(pop)>
            <button type="button" data-cover tabindex="-1" aria-label=t!("Đóng bảng chọn") on:click=move |_| shut_pop.call(()) style=cover />
        </Show>
        <Show when=yes!(veil)>
            <button type="button" data-cover tabindex="-1" aria-label=t!("Thu gọn thanh Add") on:click=move |_| {
                // Đang nói mà lỡ chạm ra ngoài thì không được mất câu nói. Muốn thôi thì có nút Bỏ.
                if s.voice.with_untracked(Option::is_some) {
                    return;
                }
                s.bar.set(false);
                s.big.set(false);
                s.blur_bar();
            } style=cover />
        </Show>
        <div style=spot>
            <div node_ref=pops style=above>
                <Show when=yes!(date)>
                    <div style=format!("width: min(620px, 100cqw - 44px); margin-left: max(0px, calc(100% - 620px)); {rise}")>
                        <PickDate x=x tall="calc(100cqh - 104px)" />
                    </div>
                </Show>
                <Show when=yes!(matrix)>
                    <div style=format!("width: min(412px, 100cqw - 44px); margin-left: max(0px, calc(100% - 412px)); {rise}")>
                        <PickLevel x=x done=shut_pop />
                    </div>
                </Show>
                <Show when=yes!(place)>
                    <div style=format!("width: min(320px, 100cqw - 44px); {rise}")>
                        <PickPlace x=x tall=place_tall done=shut_pop />
                    </div>
                </Show>
                <Show when=yes!(clip)>
                    <div style=format!("width: min(360px, 100cqw - 44px); {rise}")>
                        <PickFile give=move |a| attach(s, a) take=move |files| take(s, files, move |a| attach(s, a)) />
                    </div>
                </Show>
                <Show when=yes!(toast)>
                    <SaidToast at=ToastSpot::Bar />
                </Show>
            </div>
            <div node_ref=s.bar_box data-keys=at!(in_add) style="--keys-top: -10px" on:paste=on_paste>
                <AddTaskBar phone=phone room=room open=s.bar note_size=note_size tall=tall big=grown
                    hint=hint
                    value=calc(move || spoken_so_far(s).unwrap_or_else(|| s.draft.with(|d| d.title.clone())))
                    note_value=calc(move || s.draft.with(|d| d.note.clone()))
                    input_ref=s.bar_in
                    hearing=hearing
                    thought=thought
                    send_say=send_say
                    date_on=calc(move || s.pop.get() == Pop::Date || (shut.get() && chosen_day.get()))
                    matrix_on=calc(move || s.pop.get() == Pop::Matrix || (shut.get() && chosen_level.get()))
                    clip_on=calc(move || s.pop.get() == Pop::Clip)
                    plain=calc(move || x.counts())
                    on_big=move |_| {
                        s.big.set(!grown.get_untracked());
                        s.pop.set(Pop::Shut);
                        s.stay();
                    }
                    on_keep=on_keep
                    on_text=move |t: String| s.draft.update(|d| d.title = t)
                    on_focus=on_focus
                    on_key=on_key
                    on_note=move |t: String| s.draft.update(|d| d.note = t)
                    on_note_press=move |_| s.pop.set(Pop::Shut)
                    on_note_focus=move |_| if !s.deep.get_untracked() { s.deep.set(true) }
                    on_note_key=on_note_key
                    on_note_escape=move |e: ev::KeyboardEvent| super::keys(s, e)
                    on_note_ready=move |d| doc.set_value(Some(d))
                    on_note_files=from_note
                    on_mic=move |_| listen(s)
                    on_hush=move |_| close_voice(s)
                    on_heard=move |_| finish_voice(s)
                    on_date=move |_| flip(s, Pop::Date)
                    on_matrix=move |_| flip(s, Pop::Matrix)
                    on_clip=move |_| {
                        if phone && !s.bar.get_untracked() {
                            s.pop.set(Pop::Add);
                            s.zet.set(false);
                        } else {
                            flip(s, Pop::Clip);
                        }
                    }
                    on_send=move |_| send(s)>
                    <PickChips x=x open=On::from(move |p| flip(s, p)) />
                    <MoreTasks />
                </AddTaskBar>
            </div>
        </div>
    }
}

/// Điện thoại: các bảng chọn là một tấm kéo lên từ đáy.
#[component]
pub fn PopSheet() -> impl IntoView {
    let s = State::here();
    let x = Sketch::bar(s);
    let on = Memo::new(move |_| Some(s.pop.get()).filter(|p| s.phone && *p != Pop::Shut));
    let shut = On::from(move |()| {
        s.pop.set(Pop::Shut);
        s.resume();
    });
    let body = move |p: Pop| match p {
        Pop::Date => view! { <PickDate x=x phone=true /> }.into_any(),
        Pop::Matrix => view! { <PickLevel x=x phone=true done=shut /> }.into_any(),
        Pop::Place => view! { <PickPlace x=x phone=true done=shut /> }.into_any(),
        Pop::Clip => view! { <PickFile phone=true give=move |a| attach(s, a) take=move |files| take(s, files, move |a| attach(s, a)) /> }.into_any(),
        Pop::Add => view! { <NewTiles /> }.into_any(),
        Pop::Shut => ().into_any(),
    };
    move || {
        on.get().map(|p| {
            let title = match p {
                Pop::Date => t!("Ngày"),
                Pop::Matrix => t!("Mức quan trọng và effort"),
                Pop::Place => t!("Để vào đâu"),
                Pop::Clip => t!("Đính kèm"),
                _ => t!("Thêm"),
            };
            view! { <Sheet title=title z=54.0 on_close=move |_| shut.call(())>{body(p)}</Sheet> }
        })
    }
}

#[component]
fn NewTiles() -> impl IntoView {
    let s = State::here();
    let tile = move |label: &'static str, icon: &'static str, hue: &'static str, run: fn(State)| {
        view! {
            <button type="button" data-hue=hue on:click=move |_| { s.pop.set(Pop::Shut); run(s) } style="box-sizing: border-box; height: 92px; padding: 0; background: var(--paper); border: 2px solid var(--line); border-bottom: 5px solid var(--line); border-radius: 16px; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 7px; color: var(--ink); font: 800 15px/1.2 Nunito, sans-serif; cursor: pointer">
                <Icon icon=icon size=30.0 fill="var(--fill)" stroke="var(--tink)" w=2.0 />
                <span>{label}</span>
            </button>
        }
    };
    view! {
        <div style="display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 10px">
            {tile("Task", "square-check", "mint", |s| s.focus_bar())}
            {tile(t!("Ghi chú"), "sticky-note", "grape", |s| s.new_note(Drop::Home))}
            {tile("Media", "image", "coral", |s| s.add_media(Drop::Home))}
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_text_pasted_at_the_end_is_read() {
        assert_eq!(before_end("", 0, 0).as_deref(), Some(""));
        assert_eq!(before_end("Gọi ", 4, 4).as_deref(), Some("Gọi "));
        // chọn hết rồi dán đè
        assert_eq!(before_end("Gọi", 0, 3).as_deref(), Some(""));
        assert_eq!(before_end("Gọi khách", 3, 3), None);
        // biểu tượng này là hai đơn vị trong UTF-16
        assert_eq!(before_end("😀 a", 4, 4).as_deref(), Some("😀 a"));
    }
}
