//! D24. Hũ quà: để dành giờ công sức cho một món quà thật.
use super::{Brief, Pinned, State, WidgetKind, is_enter};
use crate::prelude::*;
use blitz_core::act::Saving;
use blitz_core::jar::{self, FIRST_JAR, Saved};

const KIND: WidgetKind = WidgetKind::Jar;
/// Sáu hàng, mỗi hàng sáu viên.
const MARBLES: usize = 36;
const WHEEL: [Hue; 6] = [Hue::Yellow, Hue::Pink, Hue::Mint, Hue::Grape, Hue::Coral, Hue::Sky];
/// Màu đầu tiên của mỗi hàng, lệch với hàng dưới để hai viên cạnh nhau không trùng màu.
const STARTS: [usize; 6] = [0, 4, 2, 0, 4, 2];
/// Giá điền sẵn, nằm trong khoảng gợi ý cho món đầu.
const PRICE: &str = "12";
const FIELD: &str = "display: block; width: 100%; height: 42px; box-sizing: border-box; margin-top: 4px; padding: 0 12px; border: 2px solid var(--line); border-radius: 13px; outline: 0; background: var(--paper); color: var(--ink); font: 700 15px Nunito, sans-serif";

fn marble(i: usize) -> String {
    let (row, at) = (i / 6, i % 6);
    let (x, y) = (24 + 22 * at + 11 * (row % 2), 160 - 19 * row);
    let hue = WHEEL[(STARTS[row] + at) % 6].as_str();
    format!(r#"<g data-hue="{hue}"><circle cx="{x}" cy="{}.5" r="11" fill="var(--edge)"/><circle cx="{x}" cy="{y}" r="11" fill="var(--face)"/></g>"#, y + 2)
}

/// Cái hũ với bấy nhiêu viên bi. Đầy thì nắp bật ra.
fn picture(count: usize, full: bool) -> String {
    let marbles: String = (0..count.min(MARBLES)).map(marble).collect();
    let lid = if full { "rotate(-14 40 20) translate(-4 -9)" } else { "" };
    format!(
        r##"<defs><clipPath id="jar-in"><path d="M18 60Q18 44 34 42H136Q152 44 152 60V152Q152 176 128 176H42Q18 176 18 152Z"/></clipPath></defs>
<path d="M12 60Q12 40 34 36H136Q158 40 158 60V156Q158 186 128 186H42Q12 186 12 156Z" fill="var(--line-2)"/>
<path d="M16 60Q16 42 34 38H136Q154 42 154 60V150Q154 176 128 176H42Q16 176 16 150Z" fill="var(--page)"/>
<g clip-path="url(#jar-in)">{marbles}</g>
<path d="M30 62v66" stroke="var(--paper)" stroke-width="8" stroke-linecap="round" opacity=".75"/>
<g data-hue="grape" transform="{lid}"><rect x="28" y="20" width="114" height="22" rx="9" fill="var(--edge)"/><rect x="28" y="16" width="114" height="20" rx="9" fill="var(--face)"/></g>"##
    )
}

#[component]
pub fn JarPin() -> impl IntoView {
    let s = State::here();
    let open = s.app.memo(|d, _| jar::open(d));
    let first = s.app.memo(|d, _| d.jars.is_empty());
    let editing = RwSignal::new(false);
    let name = RwSignal::new(String::new());
    let hours = RwSignal::new(PRICE.to_owned());
    let (name_ref, hours_ref) = (NodeRef::<html::Input>::new(), NodeRef::<html::Input>::new());

    let asking = calc(move || editing.get() || open.with(Option::is_none));
    let full = calc(move || !asking.get() && open.with(|o| o.as_ref().is_some_and(Saved::is_full)));
    let filling = calc(move || !asking.get() && !full.get());
    let seen = calc(move || !asking.get());
    let title = calc(move || open.with(|o| o.as_ref().map_or(KIND.label().to_owned(), |s| s.jar.name.clone())));
    let tone = calc(move || if full.get() { "color" } else { "white" });
    let art = Memo::new(move |_| open.with(|o| o.as_ref().map(|s| picture(s.marbles(MARBLES), s.is_full()))).unwrap_or_default());
    let left = calc(move || open.with(|o| o.as_ref().map(|s| t!("Còn {} giờ công sức nữa là đầy", s.left())).unwrap_or_default()));
    let sum = calc(move || open.with(|o| o.as_ref().map(|s| t!("{} trên {} giờ", s.hours(), s.jar.hours)).unwrap_or_default()));
    let say = calc(move || format!("{}: {}", title.get(), sum.get()));
    let hint = calc(move || {
        let (least, most) = FIRST_JAR;
        let how = t!("Xong việc 1 tiếng thì hũ thêm 1 giờ.");
        if first.get() { format!("{how} {}", t!("Món đầu nên {least} đến {most} giờ, vài ngày là đầy.", least, most)) } else { how.to_owned() }
    });
    let brief = calc(move || {
        open.with(|o| match o {
            None => Brief { text: t!("Đặt một món quà").into(), ..Brief::of(KIND) },
            Some(s) if s.is_full() => Brief { text: t!("Đầy rồi, nhận quà").into(), short: t!("đầy").into(), bright: true, ..Brief::of(KIND) },
            Some(s) => Brief {
                value: t!("{} giờ", s.left()),
                text: t!("nữa là đầy hũ").into(),
                short: s.left().to_string(),
                ring: Some(100.0 * s.hours() as f64 / f64::from(s.jar.hours)),
                ..Brief::of(KIND)
            },
        })
    });

    let shut = move || {
        editing.try_set(false);
        name.try_set(String::new());
        hours.try_set(PRICE.to_owned());
    };
    let edit = move |_: ev::MouseEvent| {
        if let Some(s) = open.get_untracked() {
            name.set(s.jar.name);
            hours.set(s.jar.hours.to_string());
            editing.set(true);
        }
    };
    let save = move || {
        let go = |field: NodeRef<html::Input>| {
            if let Some(el) = field.get_untracked() {
                crate::desk::focus(&el);
            }
        };
        let what = name.with_untracked(|n| n.trim().to_owned());
        let price = hours.with_untracked(|h| h.parse::<u16>().unwrap_or_default());
        if what.is_empty() {
            return go(name_ref);
        }
        if price == 0 {
            return go(hours_ref);
        }
        spawn_local(async move {
            match s.app.act(Action::Jar(Saving::Set { name: what, hours: price })).await {
                Ok(_) => shut(),
                Err(e) => s.app.say(e.0),
            }
        });
    };
    let take = move |_: ev::MouseEvent| {
        let Some(Saved { jar, .. }) = open.get_untracked() else { return };
        s.app.send_undoable(Action::Jar(Saving::Take { jar: jar.id }), move |_| {
            if s.app.peek(|d| d.prefs().cheer) {
                s.leap();
            }
            t!("Quà của bạn đây: {}", jar.name)
        });
    };
    let give_up = move |_: ev::MouseEvent| {
        let Some(Saved { jar, .. }) = open.get_untracked() else { return };
        shut();
        s.app.send_undoable(Action::Jar(Saving::Drop { jar: jar.id }), move |_| t!("Đã thôi hũ “{}”", jar.name));
    };
    let on_key = move |e: ev::KeyboardEvent| {
        if is_enter(&e) {
            e.prevent_default();
            save();
        } else if e.key() == "Escape" && editing.get_untracked() {
            e.stop_propagation();
            shut();
        }
    };
    // Chỉ nhận chữ số. Chữ vừa gõ bị bỏ thì ô phải được viết lại ngay, vì với signal thì không có gì đổi.
    let on_hours = move |e: ev::Event| {
        let typed = event_target_value(&e);
        let digits: String = typed.chars().filter(char::is_ascii_digit).collect();
        if digits != typed {
            event_target::<web_sys::HtmlInputElement>(&e).set_value(&digits);
        }
        hours.set(digits);
    };
    let save_label = calc(move || if editing.get() { t!("Lưu") } else { t!("Đặt hũ") }.to_owned());
    let head = s.head(KIND);
    view! {
        <Pinned kind=KIND brief=brief>
            <WidgetBox title=title icon="gift" hue="grape" tone=tone float=head.float pinned=head.pinned on_fold=head.fold on_pin=head.off on_grab=head.grab>
                <Show when=yes!(seen)>
                    <svg role="img" aria-label=at!(say) width="170" height="196" viewBox="0 0 170 196" style="display: block; margin: 4px auto 0; overflow: visible" inner_html=move || art.get() />
                </Show>
                <Show when=yes!(filling)>
                    <div style="margin-top: 5px; text-align: center; font: 800 15px/20px Nunito, sans-serif; color: var(--ink-2)">
                        <span>{txt!(left)}</span>
                    </div>
                    <div style="display: flex; align-items: center; justify-content: center; gap: 2px; font: 800 14px/20px Nunito, sans-serif; color: var(--ink-3)">
                        <span>{txt!(sum)}</span>
                        <IconButton icon="pencil" label=t!("Sửa hũ") kind="plain" size=36.0 glyph=16.0 w=2.6 on_press=edit />
                    </div>
                </Show>
                <Show when=yes!(full)>
                    <div style="margin-top: 7px; display: flex; justify-content: center">
                        <Button label=t!("Nhận quà thôi") icon="gift" on_press=take />
                    </div>
                </Show>
                <Show when=yes!(asking)>
                    <div on:keydown=on_key style="display: flex; flex-direction: column; gap: 9px; font: 800 14px/20px Nunito, sans-serif; color: var(--ink-2)">
                        <label data-caption style="display: block">
                            <span>{t!("Món quà")}</span>
                            <input node_ref=name_ref autocomplete="off" maxlength="60" placeholder=t!("Ví dụ: tai nghe mới") prop:value=txt!(name) on:input=move |e| name.set(event_target_value(&e)) style=FIELD />
                        </label>
                        <label data-caption style="display: block">
                            <span>{t!("Giá, tính bằng giờ công sức")}</span>
                            <input node_ref=hours_ref inputmode="numeric" autocomplete="off" maxlength="4" prop:value=txt!(hours) on:input=on_hours style=FIELD />
                        </label>
                        <div style="font: 700 14px/20px Nunito, sans-serif; color: var(--ink-3)">
                            <div>
                                <span>{txt!(hint)}</span>
                            </div>
                            <div style="margin-top: 4px">
                                <span>{t!("Chọn thứ không đi ngược điều bạn đang tập.")}</span>
                            </div>
                        </div>
                        <div style="display: flex; align-items: center; gap: 4px">
                            <Button label=save_label on_press=move |_: ev::MouseEvent| save() />
                            <Show when=yes!(editing)>
                                <Button label=t!("Hủy") kind="plain" on_press=move |_: ev::MouseEvent| shut() />
                            </Show>
                        </div>
                        <Show when=yes!(editing)>
                            <div style="margin: -6px 0 -4px -10px">
                                <Button label=t!("Thôi hũ này") kind="plain" on_press=give_up />
                            </div>
                        </Show>
                    </div>
                </Show>
            </WidgetBox>
        </Pinned>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn neighbours_in_the_jar_never_share_a_colour() {
        let hue = |row: usize, at: usize| (STARTS[row] + at) % 6;
        for row in 1..6 {
            for at in 0..6_usize {
                // Hàng lẻ lệch nửa viên sang phải, nên mỗi viên tựa lên hai viên của hàng dưới.
                let below = if row % 2 == 1 { [Some(at), Some(at + 1)] } else { [at.checked_sub(1), Some(at)] };
                for under in below.into_iter().flatten().filter(|under| *under < 6) {
                    assert_ne!(hue(row, at), hue(row - 1, under), "hàng {row}, viên {at}");
                }
            }
        }
        assert_eq!(picture(MARBLES + 5, true).matches("<circle").count(), MARBLES * 2);
    }
}
