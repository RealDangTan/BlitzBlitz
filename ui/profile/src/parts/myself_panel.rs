//! Từ MyselfPanel.dc.html của bản vẽ. Đưa một file viết về mình vào thành các khối, hoặc xuất trang ra một file mới.
use crate::prelude::*;
use std::time::Duration;
use web_sys::{DragEvent, File, HtmlInputElement};

/// Bảng đang mở, và những gì đang nằm trong đó.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MyselfBox {
    /// Đang ở phần xuất ra.
    pub out: bool,
    pub text: String,
    /// Chữ của người dùng trước khi Zét xếp lại, để lấy về được.
    pub was: Option<String>,
    /// Zét đang xếp.
    pub busy: bool,
    /// Vì sao Zét chưa xếp được.
    pub oops: String,
    /// Những khối không muốn xuất.
    pub skip: Vec<Id>,
}

/// Một khối sẽ có sau khi đưa vào.
#[derive(Clone, Debug, PartialEq)]
pub struct MyselfRow {
    pub title: String,
    pub note: String,
    pub icon: &'static str,
    pub hue: &'static str,
    pub tag: &'static str,
    /// Khối mới, nên nhãn có màu.
    pub fresh: bool,
}

/// Đưa kèm file này cho một AI bất kỳ thì nó viết lại đúng khung mà `core/src/myself.rs` đọc được.
const PROMPT: &str = vi!(
    "Mình gửi kèm file viết về bản thân mình. Hãy viết lại nội dung đó theo đúng khung bên dưới, để app BlitzBlitz đọc được.\n\nLuật:\n- Chỉ dùng điều có trong file. Không đoán, không thêm. Thiếu thì bỏ dòng đó.\n- Giữ ngôn ngữ của file.\n- Trả về đúng một khối mã Markdown, không giải thích gì thêm.\n\nKhung:\n# Tên của mình\nMột câu giới thiệu ngắn\n- Email: địa chỉ email\n- Web: trang web\n\n## Giới thiệu\nMột tới ba câu.\n\n## Kinh nghiệm\n### Vị trí, Nơi làm\n6/2026 tới nay\n- Một việc đã làm được, dưới 20 chữ\n\n## Kỹ năng\n- Tên nhóm: mục 1, mục 2, mục 3\n\n## Ngôn ngữ\n- Tên: trình độ\n\n## Sở thích\n- Mỗi dòng một sở thích, tối đa 3 chữ\n\nFile có phần nào khung chưa có thì thêm một đề mục ## mới, viết theo một trong các kiểu trên."
);
const SAMPLE: &str = vi!("# Tên của bạn\nMột câu về bạn\n## Kinh nghiệm\n### Vị trí, Nơi làm\n…");

const H3: &str = "margin: 0; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; font-size: 20px; line-height: 1.3";
const STEP_NO: &str = "flex: none; width: 34px; height: 34px; box-sizing: border-box; border: 2px solid #e0a800; border-bottom-width: 5px; border-radius: 12px; background: #ffd21f; display: flex; align-items: center; justify-content: center; font: 800 17px/1 'Baloo 2', Nunito, sans-serif; color: #4a3500";

#[component]
pub fn MyselfPanel(
    #[prop(into)] now: Signal<MyselfBox>,
    /// Những khối đọc được từ chữ đang có.
    #[prop(into)]
    found: Signal<Vec<MyselfRow>>,
    /// Bao nhiêu khối sẽ vào trang. Khác với số dòng trong `found`, vì phần đầu trang không phải khối.
    #[prop(into)]
    count: Signal<usize>,
    /// Tên các khối được giữ nguyên.
    #[prop(into, optional)]
    kept: Signal<Vec<String>>,
    /// Các khối xuất được: id, tên, và có đang chọn không.
    #[prop(into)]
    outs: Signal<Vec<(Id, String, bool)>>,
    #[prop(into)] out: Signal<String>,
    #[prop(optional)] phone: bool,
    /// Sang phần xuất ra (`true`) hay đưa vào.
    #[prop(into, optional)]
    on_tab: On<bool>,
    #[prop(into, optional)] on_text: On<String>,
    #[prop(into, optional)] on_file: On<File>,
    #[prop(into, optional)] on_ask: On,
    #[prop(into, optional)] on_stop: On,
    /// Lấy lại chữ trước khi Zét xếp.
    #[prop(into, optional)]
    on_back: On,
    #[prop(into, optional)] on_take: On,
    #[prop(into, optional)] on_skip: On<Id>,
    #[prop(into, optional)] on_save: On,
    #[prop(into, optional)] on_say: On<&'static str>,
) -> impl IntoView {
    let leaving = calc(move || now.with(|m| m.out));
    let coming = calc(move || !leaving.get());
    let copied = RwSignal::new("");
    let copy = move |which: &'static str, text: String| {
        spawn_local(async move {
            if !crate::dom::copy_text(&text).await {
                return on_say.call(t!("Chưa chép được. Bạn bôi đen đoạn đó rồi chép giúp mình nhé"));
            }
            let _ = copied.try_set(which);
            let done = move || {
                copied.try_update(|c| if *c == which { *c = "" });
            };
            set_timeout(done, Duration::from_millis(2600));
        });
    };
    let copy_label = move |which: &'static str, label: &'static str| calc(move || if copied.get() == which { t!("Đã chép") } else { label }.to_owned());
    let copy_icon = move |which: &'static str| calc(move || if copied.get() == which { "check" } else { "copy" }.to_owned());
    let lead = calc(move || match leaving.get() {
        true => t!("Trang này thành một file Markdown, đưa cho AI viết CV hay cất đi đều được."),
        false => t!("File viết kiểu nào cũng được. Zét xếp lại thành khối, bạn xem trước rồi mới đưa vào trang."),
    });

    // Thả file vào đâu trong bảng cũng được.
    let root = NodeRef::<html::Div>::new();
    let over = RwSignal::new(false);
    let ready = move || now.with_untracked(|m| !m.out && !m.busy);
    let has_files = |e: &DragEvent| e.data_transfer().is_some_and(|d| d.types().includes(&"Files".into(), 0));
    let drag_over = move |e: DragEvent| {
        if has_files(&e) {
            // Không nhận thì webview tự mở file đó, mất luôn trang đang xem.
            e.prevent_default();
            over.set(ready());
        }
    };
    let drag_leave = move |e: DragEvent| {
        let to = e.related_target().and_then(|t| wasm_bindgen::JsCast::dyn_into::<web_sys::Node>(t).ok());
        if !to.is_some_and(|t| root.get_untracked().is_some_and(|r| r.contains(Some(&t)))) {
            over.set(false);
        }
    };
    let drop_in = move |e: DragEvent| {
        over.set(false);
        if !has_files(&e) {
            return;
        }
        e.prevent_default();
        if let Some(file) = e.data_transfer().and_then(|d| d.files()).and_then(|f| f.get(0)).filter(|_| ready()) {
            on_file.call(file);
        }
    };

    let (seg, head, grow) = if phone { ("flex: 1 1 100%", "12px 14px 6px", "1 1 0") } else { ("flex: none", "0 26px 12px", "none") };
    view! {
        <div>
            <div node_ref=root on:dragover=drag_over on:dragleave=drag_leave on:drop=drop_in style="height: 100%; min-height: 0; width: 100%; display: flex; flex-direction: column; color: var(--ink); font: 700 16px/1.45 Nunito, sans-serif">
                <div style=format!("flex: none; padding: {head}; display: flex; flex-wrap: wrap; align-items: center; gap: 8px 18px")>
                    <div style=seg>
                        <Segmented label=t!("Đưa vào hay xuất ra") fill=phone>
                            <div style=format!("flex: {grow}")>
                                <SegItem label=t!("Đưa vào") icon="" on=coming fill=phone on_press=move |_| on_tab.call(false) />
                            </div>
                            <div style=format!("flex: {grow}")>
                                <SegItem label=t!("Xuất ra") icon="" on=leaving fill=phone on_press=move |_| on_tab.call(true) />
                            </div>
                        </Segmented>
                    </div>
                    <span style="flex: 1 1 260px; min-width: 0; color: var(--ink-2)">{txt!(lead)}</span>
                </div>
                <Show when=yes!(coming)>
                    <Coming now=now found=found count=count kept=kept phone=phone over=over on_text=on_text on_file=on_file on_ask=on_ask on_stop=on_stop on_back=on_back on_take=on_take
                        copy_text=copy_label("in", t!("Chép câu lệnh")) copy_icon=copy_icon("in") on_copy=move |_| copy("in", t!(PROMPT).to_owned()) />
                </Show>
                <Show when=yes!(leaving)>
                    <Leaving outs=outs out=out phone=phone on_skip=on_skip on_save=on_save copy_text=copy_label("out", t!("Chép")) copy_icon=copy_icon("out") on_copy=move |_| copy("out", out.get_untracked()) />
                </Show>
            </div>
        </div>
    }
}

/// Phần đưa vào: dán chữ hay thả file, nhờ Zét xếp, rồi xem trước.
#[component]
fn Coming(
    now: Signal<MyselfBox>,
    found: Signal<Vec<MyselfRow>>,
    count: Signal<usize>,
    kept: Signal<Vec<String>>,
    phone: bool,
    /// Đang giữ một file ngay trên bảng.
    #[prop(into)]
    over: Signal<bool>,
    on_text: On<String>,
    on_file: On<File>,
    on_ask: On,
    on_stop: On,
    on_back: On,
    on_take: On,
    copy_text: Signal<String>,
    copy_icon: Signal<String>,
    #[prop(into)] on_copy: On,
) -> impl IntoView {
    let (pad, two, paste, look, foot) = if phone {
        ("10px 14px 24px", "minmax(0, 1fr)", 170, 200, "10px 14px 14px")
    } else {
        ("8px 26px 22px", "minmax(0, 1.12fr) minmax(0, 1fr)", 214, 420, "14px 22px 16px 26px")
    };
    let busy = calc(move || now.with(|m| m.busy));
    let calm = calc(move || !busy.get());
    let blank = calc(move || now.with(|m| m.text.trim().is_empty()));
    let can_ask = calc(move || !busy.get() && !blank.get());
    let changed = calc(move || !busy.get() && now.with(|m| m.was.is_some()));
    let some = calc(move || !busy.get() && count.get() > 0);
    let none = calc(move || !some.get());
    // Chữ chưa theo khung thì Zét là bước tiếp theo, còn đã ra khối rồi thì nút đưa vào mới là nút chính.
    let ask_kind = calc(move || if some.get() { "soft" } else { "primary" });
    let rim = calc(move || if over.get() { "var(--blue)" } else { "var(--line)" });
    let ground = calc(move || if over.get() { "var(--pick)" } else { "var(--paper)" });
    let more = RwSignal::new(phone);
    let picked = move |e: ev::Event| {
        let input = event_target::<HtmlInputElement>(&e);
        let file = input.files().and_then(|f| f.get(0));
        // Chọn lại đúng file đó lần nữa thì vẫn phải báo.
        input.set_value("");
        if let Some(file) = file {
            on_file.call(file);
        }
    };
    let see = calc(move || if some.get() { t!("Sẽ thành {} khối", count.get()) } else { t!("Xem trước").to_owned() });
    let none_text = calc(move || match (busy.get(), blank.get()) {
        (true, _) => t!("Zét đang đọc và xếp lại từng phần."),
        (_, true) => t!("Có chữ rồi là thấy ngay trang sẽ có những khối nào."),
        _ if phone => t!("Chưa thấy khối nào. Mỗi khối cần mở đầu bằng một dòng có ##."),
        _ => t!("Chữ này chưa chia thành khối. Bấm Để Zét xếp là xong."),
    });
    let mood = calc(move || if busy.get() { "dance" } else { "idle" });
    let keep_text = calc(move || kept.with(|k| if some.get() && !k.is_empty() { t!("Giữ nguyên: {}.", k.join(", ")) } else { String::new() }));
    let shown = calc(move || if some.get() { found.get() } else { vec![] });
    let foot_note = calc(move || if some.get() { t!("Đưa vào rồi vẫn hoàn tác được.") } else { t!("File gốc của bạn chỉ được đọc, app không sửa gì trong đó.") });
    let take = calc(move || t!("Đưa {} khối vào trang", count.get()));
    view! {
        <div data-scroll style=format!("flex: 1; min-height: 0; overflow: auto; box-sizing: border-box; padding: {pad}; display: grid; grid-template-columns: {two}; gap: 20px 26px; align-items: start")>
            <ol style="list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: 20px">
                <li style="display: flex; gap: 13px">
                    <span aria-hidden="true" style=STEP_NO>"1"</span>
                    <div style="flex: 1; min-width: 0">
                        <h3 style=H3>{if phone { t!("Dán chữ hoặc chọn file") } else { t!("Dán chữ, hoặc thả file vào đây") }}</h3>
                        <textarea aria-label=t!("Chữ viết về bạn") placeholder=t!(SAMPLE) prop:value=move || now.with(|m| m.text.clone()) readonly=move || busy.get() on:input=move |e| on_text.call(event_target_value(&e))
                            style=css!("display: block; width: 100%; height: {paste}px; margin-top: 8px; resize: none; box-sizing: border-box; padding: 11px 14px 0; border: 2px solid {}; border-bottom-width: 5px; border-radius: 14px; outline-color: var(--blue); background: {}; color: var(--ink); font: 700 14px/1.5 Nunito, sans-serif", rim, ground) />
                        <div style="margin-top: 8px; display: flex; flex-wrap: wrap; align-items: center; gap: 8px">
                            <Show when=yes!(calm)>
                                <div style="position: relative; width: max-content">
                                    <Button label=t!("Chọn file .md") icon="folder-input" kind="soft" />
                                    <input type="file" accept=".md,.markdown,.txt" tabindex="-1" aria-label=t!("Chọn file .md") on:change=picked style="position: absolute; inset: 0; width: 100%; height: 100%; opacity: 0; font-size: 0; cursor: pointer" />
                                </div>
                            </Show>
                            <Show when=yes!(changed)>
                                <Button label=t!("Lấy lại chữ cũ") kind="plain" on_press=on_back />
                            </Show>
                        </div>
                    </div>
                </li>
                <li style="display: flex; gap: 13px">
                    <span aria-hidden="true" style=STEP_NO>"2"</span>
                    <div style="flex: 1; min-width: 0">
                        <h3 style=H3>{t!("Nhờ Zét xếp thành khối")}</h3>
                        <p style="margin: 3px 0 0; color: var(--ink-2)">
                            {if phone {
                                t!("Zét xếp giúp được khi bạn mở app trên máy tính. Ở đây bạn nhờ một AI khác bằng câu lệnh bên dưới.")
                            } else {
                                t!("Chữ của bạn được gửi tới AI đang chọn trong Cài đặt. Bên cạnh đã hiện đúng ý rồi thì bỏ qua bước này.")
                            }}
                        </p>
                        {(!phone).then(|| view! {
                            <Show when=yes!(can_ask)>
                                <div style="margin-top: 10px">
                                    <Button label=t!("Để Zét xếp") icon="sparkles" kind=ask_kind on_press=on_ask />
                                </div>
                            </Show>
                            <Show when=yes!(busy)>
                                <div role="status" style="margin-top: 10px; display: flex; flex-wrap: wrap; align-items: center; gap: 8px 14px">
                                    <span style="font-weight: 800">{t!("Zét đang xếp…")}</span>
                                    <Button label=t!("Dừng") icon="x" kind="soft" on_press=on_stop />
                                </div>
                            </Show>
                            <Show when=yes!(now.oops)>
                                <p role="alert" style="margin: 10px 0 0; padding: 9px 14px 10px; border-radius: 14px; background: var(--sun); color: var(--sun-ink)">
                                    {txt!(now.oops)}
                                </p>
                            </Show>
                        })}
                        <button type="button" aria-expanded=at!(more) on:click=move |_| more.update(|m| *m = !*m) style="min-height: 44px; margin-top: 6px; padding: 0; border: 0; background: transparent; display: flex; align-items: center; gap: 6px; color: var(--blue); font: 800 15px/1.3 Nunito, sans-serif; text-align: left; cursor: pointer">
                            {t!("Dùng AI khác")}
                            <Icon icon=calc(move || if more.get() { "chevron-up" } else { "chevron-down" }.to_owned()) size=18.0 fill="none" stroke="var(--blue)" w=2.6 />
                        </button>
                        <Show when=move || more.get()>
                            <p style="margin: 0; color: var(--ink-2)">
                                {t!("Chép câu lệnh này, gửi cho AI bạn hay dùng kèm file của bạn, rồi dán đoạn nó trả về vào ô ở bước 1. File có thông tin riêng, nên chỉ gửi cho nơi bạn tin.")}
                            </p>
                            <div style="margin-top: 8px; border: 2px solid var(--line); border-radius: 16px; background: var(--soft); overflow: hidden">
                                <div data-scroll tabindex="0" style="height: 122px; box-sizing: border-box; padding: 11px 15px; overflow: auto; white-space: pre-wrap; font-size: 14px; line-height: 1.5; color: var(--ink-2)">
                                    {t!(PROMPT)}
                                </div>
                            </div>
                            <div style="margin-top: 8px">
                                <Button label=copy_text icon=copy_icon kind="soft" on_press=on_copy />
                            </div>
                        </Show>
                    </div>
                </li>
            </ol>
            <section aria-label=t!("Xem trước") style=format!("box-sizing: border-box; min-height: {look}px; padding: 16px 18px 18px; border-radius: 20px; background: var(--dock); display: flex; flex-direction: column")>
                <h3 style=H3>{txt!(see)}</h3>
                <Show when=yes!(none)>
                    <div style="flex: 1; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 10px; padding: 18px 10px; color: var(--ink-2); text-align: center">
                        <Zet size=92.0 mood=mood />
                        <span style="text-wrap: balance">{txt!(none_text)}</span>
                    </div>
                </Show>
                <Each list=shown key=|i, _| i let:b>
                    <div data-hue=move || b.with(|b| b.hue) style="margin-top: 8px; padding: 8px 12px 9px; border: 2px solid var(--line); border-radius: 14px; background: var(--paper); display: flex; align-items: center; gap: 11px">
                        <Icon icon=calc(move || b.with(|b| b.icon.to_owned())) size=24.0 fill="var(--fill)" stroke="var(--ink)" w=2.0 />
                        <span style="flex: 1; min-width: 0">
                            <span style="display: block; font-weight: 800; line-height: 1.3; overflow-wrap: anywhere">{txt!(b.title)}</span>
                            <span style="display: block; font-size: 14px; line-height: 1.35; color: var(--ink-2); overflow: hidden; text-overflow: ellipsis; white-space: nowrap">{txt!(b.note)}</span>
                        </span>
                        <span style=move || format!("flex: none; padding: 3px 9px 4px; border-radius: 9px; {}; font: 800 14px/1.2 Nunito, sans-serif", if b.with(|b| b.fresh) { "background: var(--leaf); color: var(--green-2)" } else { "background: var(--soft); color: var(--ink-2)" })>
                            {txt!(b.tag)}
                        </span>
                    </div>
                </Each>
                <Show when=yes!(keep_text)>
                    <p style="margin: 12px 0 0; font-size: 15px; color: var(--ink-2)">{txt!(keep_text)}</p>
                </Show>
            </section>
        </div>
        <footer style=format!("flex: none; padding: {foot}; border-top: 2px solid var(--line); display: flex; align-items: center; justify-content: flex-end; gap: 12px")>
            <span style="flex: 1; min-width: 0; font-size: 15px; color: var(--ink-2)">{txt!(foot_note)}</span>
            <Show when=yes!(some)>
                <Button label=take on_press=on_take />
            </Show>
        </footer>
    }
}

/// Phần xuất ra: chọn khối, xem file, rồi chép hoặc lưu.
#[component]
fn Leaving(
    outs: Signal<Vec<(Id, String, bool)>>,
    out: Signal<String>,
    phone: bool,
    on_skip: On<Id>,
    on_save: On,
    copy_text: Signal<String>,
    copy_icon: Signal<String>,
    #[prop(into)] on_copy: On,
) -> impl IntoView {
    let (pad, two, way, foot) = if phone { ("10px 14px 24px", "minmax(0, 1fr)", "row", "10px 14px 14px") } else { ("8px 26px 22px", "230px minmax(0, 1fr)", "column", "14px 22px 16px 26px") };
    // WebView của Android không tự lưu file, nên ở đó chỉ có nút chép.
    let copy_kind = if phone { "primary" } else { "soft" };
    view! {
        <div data-scroll style=format!("flex: 1; min-height: 0; overflow: auto; box-sizing: border-box; padding: {pad}; display: grid; grid-template-columns: {two}; gap: 18px 26px; align-items: start")>
            <div>
                <h3 style=H3>{t!("Chọn khối muốn xuất")}</h3>
                <div style=format!("margin-top: 10px; display: flex; flex-direction: {way}; flex-wrap: wrap; gap: 8px")>
                    <Each list=outs key=|_, b| b.0.clone() let:b>
                        <Chip label=calc(move || b.with(|b| b.1.clone())) icon=calc(move || if b.with(|b| b.2) { "check" } else { "plus" }.to_owned()) on=calc(move || b.with(|b| b.2)) on_press=move |_| on_skip.call(b.with_untracked(|b| b.0.clone())) />
                    </Each>
                </div>
            </div>
            <div style="min-width: 0; box-sizing: border-box; padding: 18px 22px; border: 2px solid var(--line); border-radius: 18px; background: var(--soft); white-space: pre-wrap; overflow-wrap: anywhere; font-size: 15px; line-height: 1.55">
                {txt!(out)}
            </div>
        </div>
        <footer style=format!("flex: none; padding: {foot}; border-top: 2px solid var(--line); display: flex; flex-wrap: wrap; align-items: center; justify-content: flex-end; gap: 8px")>
            <span style="flex: 1 1 200px; min-width: 0; font-size: 15px; color: var(--ink-2)">
                {t!("Đây là file mới, file gốc của bạn vẫn y nguyên.")}
            </span>
            <Button label=copy_text icon=copy_icon kind=copy_kind on_press=on_copy />
            {(!phone).then(|| view! { <Button label=t!("Lưu thành file .md") icon="download" on_press=on_save /> })}
        </footer>
    }
}
