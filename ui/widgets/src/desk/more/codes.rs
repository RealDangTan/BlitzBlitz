//! Mã xác thực hai lớp, như app Google Authenticator: mỗi tài khoản một dòng, mã che sẵn. Bấm vào dòng thì mã hiện ra và
//! được chép luôn, hết hạn thì tự che lại.
//!
//! Khóa nằm ở phần nền (`shell/src/codes.rs`), ở đây chỉ nhận mã đang đúng. Riêng mã QR để chép sang app khác có khóa bên
//! trong, nên phần nền hỏi Windows Hello trước rồi mới đưa ra.

use super::{Brief, Pinned, State, WidgetKind, is_enter};
use crate::prelude::*;
use ::parts::{QrSheet, browse, files_in};
use blitz_core::wire::{CodeAccount, CodeNow, CodesAdded, Oops};
use web_sys::File;

const KIND: WidgetKind = WidgetKind::Codes;
const FIELD: &str = "display: block; width: 100%; height: 42px; box-sizing: border-box; margin-top: 4px; padding: 0 12px; border: 2px solid var(--line); border-radius: 13px; outline: 0; background: var(--paper); color: var(--ink); font: 700 15px Nunito, sans-serif";
const WORDS: &str = "font: 700 14px/20px Nunito, sans-serif; color: var(--ink-2); text-wrap: pretty";
/// Mã QR có khóa bên trong thì không để mở quên trên màn hình.
const QR_OPEN: u64 = 60_000;

/// Phần đang mở dưới một dòng.
#[derive(Clone, PartialEq)]
enum Under {
    Menu,
    /// Hỏi lại trước khi xóa.
    Sure,
    /// Đang đợi Windows Hello.
    Asking,
    Qr(String),
}

type Opened = RwSignal<Option<(Id, Under)>>;
type Shown = RwSignal<Option<(Id, CodeNow)>>;

/// Mã chia làm hai nhóm cho dễ đọc: "123 456".
fn halves(code: &str) -> String {
    let (a, b) = code.split_at_checked(code.len().div_ceil(2)).unwrap_or((code, ""));
    format!("{a} {b}")
}

fn masked(digits: u32) -> String {
    let first = digits.div_ceil(2) as usize;
    format!("{} {}", "•".repeat(first), "•".repeat(digits as usize - first))
}

/// Kể lại một lần thêm, mỗi ý một câu.
fn report(done: &CodesAdded) -> Vec<String> {
    let mut out = vec![];
    match done.names.as_slice() {
        [] => {}
        [name] => out.push(t!("Đã thêm {}", name)),
        many => out.push(t!("Đã thêm {} tài khoản", many.len())),
    }
    match done.had {
        0 => {}
        1 if done.names.is_empty() => out.push(t!("Tài khoản này đã có sẵn rồi").into()),
        n => out.push(t!("{} tài khoản đã có sẵn", n)),
    }
    if done.skipped > 0 {
        out.push(t!("{} tài khoản dùng loại mã mà app chưa tính được. Bạn giữ chúng ở app cũ nhé.", done.skipped));
    }
    if done.parts > 1 {
        out.push(t!("Gói này được chia thành {} mã QR. Bạn thêm đủ từng mã nhé.", done.parts));
    }
    out
}

#[component]
pub fn CodesPin() -> impl IntoView {
    let s = State::here();
    let head = s.head(KIND);
    let rows = Memo::new(move |_| {
        let mut all = s.app.local.with(|l| l.codes.clone());
        all.sort_by_cached_key(|c| c.title().0.to_lowercase());
        all
    });
    let adding = RwSignal::new(false);
    let shown: Shown = RwSignal::new(None);
    let open: Opened = RwSignal::new(None);
    let empty = calc(move || !adding.get() && rows.with(Vec::is_empty));
    let listed = calc(move || !adding.get() && rows.with(|r| !r.is_empty()));
    let toggle = move |_: ev::MouseEvent| {
        open.set(None);
        adding.update(|on| *on = !*on);
    };
    let brief = calc(move || match rows.with(Vec::len) {
        0 => Brief { text: t!("Chưa có tài khoản nào").into(), ..Brief::of(KIND) },
        n => Brief { value: t!("{} tài khoản", n), ..Brief::of(KIND) },
    });
    view! {
        <Pinned kind=KIND brief=brief>
            <WidgetBox title=KIND.label() icon="shield-check" hue="sky" float=head.float pinned=head.pinned add_label=t!("Thêm tài khoản") on_add=toggle on_pin=head.off on_fold=head.fold on_grab=head.grab>
                <Show when=yes!(empty)>
                    <div style="padding: 6px 0 4px; display: flex; flex-direction: column; align-items: center; gap: 11px; text-align: center; font: 800 15px/21px Nunito, sans-serif; color: var(--ink-2); text-wrap: pretty">
                        <span>{t!("Trang web nào bật xác thực hai lớp thì thêm vào đây. Lúc đăng nhập, bấm một cái là chép được mã.")}</span>
                        <Button label=t!("Thêm tài khoản") icon="plus" on_press=toggle />
                    </div>
                </Show>
                <Show when=yes!(listed)>
                    <div role="group" aria-label=KIND.label() style="margin: 0 -6px; max-height: 420px; overflow: hidden auto; scrollbar-width: thin">
                        <Each list=rows key=|_, c| c.id.clone() let:c>
                            <Row account=c shown=shown open=open />
                        </Each>
                    </div>
                </Show>
                <Show when=yes!(adding)>
                    <Adder adding=adding />
                </Show>
            </WidgetBox>
        </Pinned>
    }
}

/// Một tài khoản: tên bên trái, mã bên phải.
#[component]
fn Row(account: Signal<CodeAccount>, shown: Shown, open: Opened) -> impl IntoView {
    let s = State::here();
    let head = s.head(KIND);
    let me = StoredValue::new(account.with_untracked(|c| c.id.clone()));
    let is_me = move |id: &Id| me.with_value(|me| me == id);

    // ---- Hiện và chép mã
    // Nhiều nhất một mã. Mã mới thì vòng đếm được dựng lại từ đầu.
    let live = Memo::new(move |_| shown.with(|x| x.iter().filter(|(id, _)| is_me(id)).map(|(_, now)| now.clone()).collect::<Vec<_>>()));
    let is_live = calc(move || live.with(|l| !l.is_empty()));
    let press = move |_: ev::MouseEvent| {
        let id = me.get_value();
        spawn_local(async move {
            match api::otp_code(&id).await {
                Ok(now) => {
                    let left = (now.until - s.app.now().now).max(0) as u64;
                    s.later(head.timer("codes-pin", "codes-bar"), left, move || {
                        shown.try_set(None);
                    });
                    shown.try_set(Some((id, now)));
                }
                Err(e) => s.app.say(e.0),
            }
        });
    };
    let title = calc(move || account.with(|c| c.title().0.to_owned()));
    let sub = calc(move || match live.with(|l| l.first().map(|now| now.copied)) {
        Some(true) => t!("Đã chép").to_owned(),
        Some(false) => t!("Chưa chép được, bạn gõ tay nhé").to_owned(),
        None => account.with(|c| c.title().1.unwrap_or_default().to_owned()),
    });
    let code = calc(move || live.with(|l| l.first().map(|now| halves(&now.code))).unwrap_or_else(|| account.with(|c| masked(c.digits))));
    let say = calc(move || match is_live.get() {
        true => format!("{}: {}. {}", title.get(), code.get(), sub.get()),
        false => t!("Hiện và chép mã của {}", title.get()),
    });
    let ink = calc(move || if is_live.get() { "var(--ink)" } else { "var(--ink-3)" });

    // ---- Phần mở ra dưới dòng
    let under = Memo::new(move |_| open.with(|o| o.as_ref().filter(|(id, _)| is_me(id)).map(|(_, under)| under.clone())));
    let on = move |want: Under| calc(move || under.with(|u| u.as_ref() == Some(&want)));
    let (menu, sure, asking) = (on(Under::Menu), on(Under::Sure), on(Under::Asking));
    let svg = calc(move || under.with(|u| if let Some(Under::Qr(svg)) = u { svg.clone() } else { String::new() }));
    let to = move |next: Under| move |_: ev::MouseEvent| open.set(Some((me.get_value(), next.clone())));
    let shut = move |_: ev::MouseEvent| open.set(None);
    let more = move |_: ev::MouseEvent| open.set(under.with_untracked(Option::is_none).then(|| (me.get_value(), Under::Menu)));
    let export = move |_: ev::MouseEvent| {
        let id = me.get_value();
        open.set(Some((id.clone(), Under::Asking)));
        s.wake();
        spawn_local(async move {
            let got = api::otp_export(&id).await;
            // Trong lúc đợi, người dùng có thể đã đóng phần này hoặc mở của tài khoản khác.
            if open.try_with_untracked(|o| *o == Some((id.clone(), Under::Asking))) != Some(true) {
                return;
            }
            match got {
                Ok(svg) => {
                    let qr = Some((id, Under::Qr(svg)));
                    open.set(qr.clone());
                    s.later(head.timer("codes-qr-pin", "codes-qr-bar"), QR_OPEN, move || {
                        open.try_update(|o| {
                            if *o == qr {
                                *o = None;
                            }
                        });
                    });
                }
                Err(e) => {
                    open.set(None);
                    s.app.say(e.0);
                }
            }
        });
    };
    let remove = move |_: ev::MouseEvent| {
        let (id, name) = (me.get_value(), title.get_untracked());
        open.set(None);
        spawn_local(async move {
            match api::otp_remove(&id).await {
                Ok(()) => s.app.say(t!("Đã xóa {}", name)),
                Err(e) => s.app.say(e.0),
            }
        });
    };
    let ring = move |now: Signal<CodeNow>| {
        let now = now.get_untracked();
        let left = (now.until - s.app.now().now).clamp(0, now.whole);
        let gone = 100.0 - 100.0 * left as f64 / now.whole.max(1) as f64;
        view! {
            <svg aria-hidden="true" width="22" height="22" viewBox="0 0 22 22" style="flex: none; display: block; transform: rotate(-90deg)">
                <circle cx="11" cy="11" r="8.5" fill="none" stroke="var(--line)" stroke-width="4" />
                <circle cx="11" cy="11" r="8.5" pathLength="100" fill="none" stroke="var(--edge)" stroke-width="4" stroke-dasharray="100 100" style=format!("--gone: {gone:.1}; stroke-dashoffset: {gone:.1}; animation: code-out {left}ms linear forwards") />
            </svg>
        }
    };
    view! {
        <div>
            <div style="display: flex; align-items: center">
                <button type="button" on:click=press aria-label=at!(say) style="flex: 1; min-width: 0; min-height: 50px; box-sizing: border-box; padding: 4px 4px 4px 8px; border: 0; border-radius: 14px; background: transparent; display: flex; align-items: center; gap: 9px; text-align: left; color: var(--ink); cursor: pointer">
                    <span style="flex: 1; min-width: 0">
                        <span style="display: block; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; font: 800 16px/21px Nunito, sans-serif">
                            {txt!(title)}
                        </span>
                        <Show when=yes!(sub)>
                            <span style="display: block; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; font: 700 13px/17px Nunito, sans-serif; color: var(--ink-3)">
                                {txt!(sub)}
                            </span>
                        </Show>
                    </span>
                    <Each list=live key=|_, now| now.until let:now>
                        {ring(now)}
                    </Each>
                    <span style=css!("flex: none; font: 800 21px/1 'Baloo 2', Nunito, sans-serif; font-variant-numeric: tabular-nums; color: {}", ink)>
                        {txt!(code)}
                    </span>
                </button>
                <IconButton icon="ellipsis" label=calc(move || t!("Tùy chọn của {}", title.get())) kind="plain" size=34.0 glyph=17.0 w=2.8 on_press=more />
            </div>
            <Show when=yes!(menu)>
                <div style="padding: 2px 6px 10px; display: flex; flex-wrap: wrap; gap: 8px; animation: bz-rise .2s ease">
                    <Button label=t!("Chép sang điện thoại") icon="smartphone" kind="soft" on_press=export />
                    <Button label=t!("Xóa") icon="trash-2" kind="soft" on_press=to(Under::Sure) />
                </div>
            </Show>
            <Show when=yes!(sure)>
                <div role="group" aria-label=t!("Xóa tài khoản") style="padding: 2px 8px 10px; animation: bz-rise .2s ease">
                    <div style=WORDS>
                        <span>{t!("Xóa rồi thì app không tạo được mã cho tài khoản này nữa. Bạn nhớ tắt xác thực hai lớp ở trang web, hoặc có sẵn mã khôi phục, kẻo không đăng nhập được.")}</span>
                    </div>
                    <div style="margin-top: 9px; display: flex; gap: 8px">
                        <Button label=t!("Xóa hẳn") kind="color" hue="coral" on_press=remove />
                        <Button label=t!("Giữ lại") kind="soft" on_press=shut />
                    </div>
                </div>
            </Show>
            <Show when=yes!(asking)>
                <div role="status" style=format!("padding: 2px 8px 10px; {WORDS}")>
                    <span>{t!("Đang đợi bạn xác nhận với Windows Hello")}</span>
                </div>
            </Show>
            <Show when=yes!(svg)>
                <div style="padding: 4px 8px 12px; display: flex; flex-direction: column; align-items: center; gap: 10px; text-align: center; animation: bz-rise .2s ease">
                    <QrSheet svg=svg size=196 say=calc(move || t!("Mã QR của {}", title.get())) />
                    <div style=WORDS>
                        <span>{t!("Quét bằng app xác thực trên điện thoại. Ai quét được mã này cũng tạo được mã đăng nhập của bạn.")}</span>
                    </div>
                    <Button label=t!("Đóng") kind="soft" on_press=shut />
                </div>
            </Show>
        </div>
    }
}

/// Thêm tài khoản: dán hay chọn ảnh mã QR, hoặc dán khóa.
#[component]
fn Adder(adding: RwSignal<bool>) -> impl IntoView {
    let s = State::here();
    let head = s.head(KIND);
    let (name, key) = (RwSignal::new(String::new()), RwSignal::new(String::new()));
    let (busy, wrong) = (RwSignal::new(false), RwSignal::new(String::new()));
    let told = RwSignal::new(None::<CodesAdded>);
    let (asks, ends) = (calc(move || told.with(Option::is_none)), calc(move || told.with(Option::is_some)));
    let (form, zone) = (NodeRef::<html::Div>::new(), NodeRef::<html::Button>::new());
    // Vừa bấm vào ô dán: nhắc bước kế tiếp.
    let armed = RwSignal::new(false);
    // Form nằm trong thanh, và thanh đang trượt đi. Form vẫn còn đó, chỉ là không ai thấy.
    let hidden = move || !head.float && !s.open.get_untracked();
    // Cửa sổ widget thường không giữ bàn phím, mà Ctrl+V phải tới được đây.
    let ready = move || {
        s.wake();
        s.later(head.timer("codes-add-pin", "codes-add-bar"), 60, move || {
            if let Some(el) = zone.try_get_untracked().flatten() {
                crate::desk::focus(&el);
            }
        });
    };
    // Người dùng hay rời đi để chụp mã QR rồi mới quay lại. Thanh mở ra lần nữa thì lại sẵn sàng nhận Ctrl+V.
    Effect::new(move |_| {
        if (head.float || s.open.get()) && asks.get_untracked() {
            ready();
        }
    });

    let settle = move |got: Result<CodesAdded, Oops>| {
        // Form đã bị đóng trong lúc đợi.
        if busy.try_set(false).is_some() {
            return;
        }
        // Thanh tự đóng khi hộp chọn file che nó. Mở lại để người dùng thấy đọc được hay không.
        if hidden() {
            s.show(false);
        }
        match got {
            Ok(done) => {
                name.try_set(String::new());
                key.try_set(String::new());
                told.try_set(Some(done));
            }
            Err(e) => {
                wrong.try_set(e.0);
            }
        }
    };
    let start = move || {
        let free = busy.try_get_untracked() == Some(false);
        if free {
            busy.set(true);
            wrong.set(String::new());
        }
        free
    };
    let save = move || {
        let (who, text) = (name.get_untracked(), key.get_untracked());
        if text.trim().is_empty() {
            return wrong.set(t!("Bạn dán ảnh mã QR hoặc khóa vào trước nhé").into());
        }
        if start() {
            spawn_local(async move { settle(api::otp_add(&who, &text).await) });
        }
    };
    let read = move |files: Vec<File>| {
        if files.is_empty() || !start() {
            return;
        }
        let who = name.get_untracked();
        spawn_local(async move {
            let mut all = CodesAdded::default();
            for file in &files {
                match api::otp_photo(&who, file).await {
                    Ok(one) => {
                        all.names.extend(one.names);
                        all.had += one.had;
                        all.skipped += one.skipped;
                        all.parts = all.parts.max(one.parts);
                    }
                    Err(e) => return settle(Err(e)),
                }
            }
            settle(Ok(all));
        });
    };
    // Nghe ở cả cửa sổ: quay lại từ app khác thì con trỏ không còn nằm trong form, và Ctrl+V sẽ rơi ra ngoài mà không ai hay.
    let on_paste = window_event_listener(ev::paste, move |e| {
        if e.default_prevented() || hidden() || !asks.get_untracked() {
            return;
        }
        let at = event_target::<web_sys::Element>(&e);
        let typing = matches!(at.tag_name().as_str(), "INPUT" | "TEXTAREA");
        if typing && !form.get_untracked().is_some_and(|f| f.contains(Some(&at))) {
            return;
        }
        // Có app chép kèm chữ cạnh ảnh. Ở đây ảnh mới là thứ cần, nên cứ có ảnh là lấy.
        let files = files_in(e.clipboard_data().and_then(|d| d.files()));
        if !files.is_empty() {
            e.prevent_default();
            return read(files);
        }
        // Dán khóa lúc con trỏ chưa nằm trong ô nào thì khóa vẫn vào đúng ô của nó.
        let text = e.clipboard_data().and_then(|d| d.get_data("text/plain").ok()).filter(|t| !t.trim().is_empty());
        if let Some(text) = text.filter(|_| !typing) {
            e.prevent_default();
            key.set(text.trim().into());
        }
    });
    on_cleanup(move || on_paste.remove());
    let on_key = move |e: ev::KeyboardEvent| {
        if is_enter(&e) && event_target::<web_sys::Element>(&e).tag_name() == "INPUT" {
            e.prevent_default();
            save();
        } else if e.key() == "Escape" {
            e.stop_propagation();
            adding.set(false);
        }
    };
    let pick = move |_: ev::MouseEvent| browse(true, read);
    let arm = move |_: ev::MouseEvent| {
        armed.set(true);
        ready();
    };
    let shut = move |_: ev::MouseEvent| adding.set(false);
    let again = move |_: ev::MouseEvent| {
        told.set(None);
        armed.set(false);
        ready();
    };
    let hint = calc(move || match (busy.get(), armed.get()) {
        (true, _) => t!("Đang đọc…"),
        (_, true) => t!("Giờ bấm Ctrl + V nhé"),
        _ => t!("Dán ảnh mã QR vào đây"),
    });
    let lines = calc(move || told.with(|t| t.as_ref().map(report).unwrap_or_default()));
    let is_new = calc(move || told.with(|t| t.as_ref().is_some_and(|t| !t.names.is_empty())));
    view! {
        <div data-form>
            <Show when=yes!(asks)>
                <div node_ref=form tabindex="-1" on:keydown=on_key on:pointerdown=move |_| s.wake() style="outline: 0; display: flex; flex-direction: column; gap: 10px; font: 800 14px/20px Nunito, sans-serif; color: var(--ink-2)">
                    <button type="button" node_ref=zone on:click=arm style="width: 100%; box-sizing: border-box; padding: 13px 12px; border: 2px dashed var(--edge); border-radius: 16px; background: var(--tint); display: flex; flex-direction: column; align-items: center; gap: 3px; text-align: center; color: var(--ink); cursor: pointer">
                        <Icon icon="image" size=26.0 stroke="var(--ink-2)" w=2.2 />
                        <span aria-live="polite" style="font: 800 16px/21px Nunito, sans-serif">{txt!(hint)}</span>
                        <span style="font: 700 13px/18px Nunito, sans-serif; color: var(--ink-2); text-wrap: balance">{t!("Chụp mã bằng Win + Shift + S, rồi quay lại đây bấm Ctrl + V")}</span>
                    </button>
                    <Button label=t!("Chọn file ảnh") kind="soft" icon="image" on_press=pick />
                    <label data-caption style="display: block">
                        <span>{t!("Hoặc dán khóa trang web đưa")}</span>
                        <input autocomplete="off" spellcheck="false" maxlength="4000" placeholder=t!("Dãy chữ và số, hoặc link otpauth://") prop:value=txt!(key) on:input=move |e| key.set(event_target_value(&e)) style=FIELD />
                    </label>
                    <label data-caption style="display: block">
                        <span>{t!("Tên tài khoản")}</span>
                        <input autocomplete="off" spellcheck="false" maxlength="60" placeholder=t!("Mã QR thường có sẵn tên") prop:value=txt!(name) on:input=move |e| name.set(event_target_value(&e)) style=FIELD />
                    </label>
                    <Show when=yes!(wrong)>
                        <div role="alert" style=format!("{WORDS}; color: var(--ink)")>
                            <span>{txt!(wrong)}</span>
                        </div>
                    </Show>
                    <div style="display: flex; align-items: center; gap: 4px">
                        <Button label=t!("Thêm") on_press=move |_: ev::MouseEvent| save() />
                        <Button label=t!("Đóng") kind="plain" on_press=shut />
                    </div>
                </div>
            </Show>
            <Show when=yes!(ends)>
                <div role="status" style="animation: bz-rise .2s ease">
                    <Each list=lines key=|i, _| i let:line>
                        <div style="margin-bottom: 4px; font: 800 16px/22px Nunito, sans-serif; color: var(--ink); overflow-wrap: anywhere">
                            {txt!(line)}
                        </div>
                    </Each>
                    <Show when=yes!(is_new)>
                        <div style=format!("margin-top: 6px; {WORDS}")>
                            <span>{t!("Khóa chỉ nằm trên máy này. Máy hỏng hay cài lại Windows là mất mã, nên bạn làm thêm hai việc này nhé:")}</span>
                            <ul style="margin: 5px 0 0; padding-left: 20px">
                                <li>{t!("Cất mã khôi phục mà trang web đưa cho.")}</li>
                                <li>{t!("Quét cùng mã QR đó bằng một app xác thực trên điện thoại.")}</li>
                            </ul>
                        </div>
                    </Show>
                    <div style="margin-top: 11px; display: flex; gap: 8px">
                        <Button label=t!("Xong") on_press=shut />
                        <Button label=t!("Thêm nữa") icon="plus" kind="soft" on_press=again />
                    </div>
                </div>
            </Show>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_code_and_its_mask_are_split_the_same_way() {
        for (code, want) in [("123456", "123 456"), ("1234567", "1234 567"), ("12345678", "1234 5678")] {
            assert_eq!(halves(code), want);
            let shape: Vec<usize> = want.split(' ').map(str::len).collect();
            let mask: Vec<usize> = masked(code.len() as u32).split(' ').map(|part| part.chars().count()).collect();
            assert_eq!(mask, shape);
        }
    }

    #[test]
    fn every_outcome_of_adding_is_told() {
        let one = CodesAdded { names: vec!["GitHub".into()], parts: 1, ..CodesAdded::default() };
        assert_eq!(report(&one), ["Đã thêm GitHub"]);
        let same = CodesAdded { had: 1, parts: 1, ..CodesAdded::default() };
        assert_eq!(report(&same), ["Tài khoản này đã có sẵn rồi"]);
        let pack = CodesAdded { names: vec!["A".into(), "B".into()], had: 1, skipped: 1, parts: 2 };
        assert_eq!(report(&pack).len(), 4);
    }
}
