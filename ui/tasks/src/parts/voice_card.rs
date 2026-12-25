//! Từ VoiceCard.dc.html của bản vẽ.
use super::dom::typing;
use crate::prelude::*;

/// Thẻ đang hiện gì.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct VoiceData {
    pub step: VoiceStep,
    /// Câu nghe được. Chưa nghe được gì thì là lời mời nói, và `quiet` bật.
    pub text: String,
    pub quiet: bool,
    pub offline: bool,
    pub name: String,
    pub name_rows: usize,
}

#[derive(Clone, PartialEq)]
struct Bar {
    h: i32,
    s: f64,
}

#[derive(Clone, PartialEq)]
struct Heard {
    t: String,
    ink: &'static str,
}

#[component]
pub fn VoiceCard(
    #[prop(into)] data: Signal<VoiceData>,
    /// Bảng chọn đang mở bên trong thẻ, là `children`.
    #[prop(into, optional)]
    picking: Signal<bool>,
    #[prop(into, optional)] phone: Signal<bool>,
    /// Nơi để, ngày và mức quan trọng của bản nháp.
    #[prop(into, optional)]
    chips: ViewFn,
    #[prop(into, optional)] on_cancel: On,
    #[prop(into, optional)] on_stop: On,
    #[prop(into, optional)] on_again: On,
    #[prop(into, optional)] on_name: On<String>,
    #[prop(into, optional)] on_add: On<()>,
    #[prop(optional)] children: Option<ChildrenFn>,
) -> impl IntoView {
    let bars = [16, 30, 22, 42, 28, 44, 24, 34, 16].into_iter().enumerate().map(|(i, h)| Bar { h, s: 0.7 + (i % 3) as f64 * 0.17 }).collect::<Vec<_>>();
    let bars = Signal::stored(bars);
    let heard = Memo::new(move |_| {
        data.with(|d| {
            let words: Vec<&str> = d.text.split(' ').collect();
            let end = words.len() - 1;
            words.iter().enumerate().map(|(i, t)| Heard { t: (*t).to_owned(), ink: if d.quiet || (!d.text.is_empty() && i == end) { "var(--ink-3)" } else { "var(--ink)" } }).collect::<Vec<_>>()
        })
    });
    let step = move |s: VoiceStep| move || data.with(|d| d.step == s);
    let calm = calc(move || !picking.get());
    let shell = calc(move || {
        if phone.get() {
            return "padding: 8px 4px 0".to_owned();
        }
        let top = if step(VoiceStep::Review)() && calm.get() { 12 } else { 18 };
        format!("background: var(--paper); border: 2px solid var(--line-2); border-bottom: 6px solid var(--line-2); border-radius: 20px; max-height: max(320px, calc(100vh - 166px)); overflow: auto; padding: {top}px 20px 16px")
    });
    let (picker, chips) = (StoredValue::new(children), StoredValue::new(chips));
    view! {
        <div>
            <div role="group" aria-label=t!("Thêm task bằng giọng nói") style=css!("width: 100%; box-sizing: border-box; {}; display: flex; flex-direction: column; gap: 14px", shell)>
                <Show when=step(VoiceStep::Listen)>
                    <div style="display: flex; align-items: center; gap: 14px">
                        <span aria-hidden="true" data-hue="coral" style="flex: none; width: 46px; height: 46px; border-radius: 50%; box-sizing: border-box; background: var(--face); border-bottom: 5px solid var(--edge); box-shadow: 0 0 0 7px var(--tint); display: flex; align-items: center; justify-content: center">
                            <Icon icon="mic" size=23.0 fill="#ffffff" stroke="var(--hink)" w=2.2 />
                        </span>
                        <div style="flex: 1; min-width: 0; margin-left: 4px; font-size: 20px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.15">
                            {t!("Đang nghe")}
                        </div>
                        <div aria-hidden="true" style="flex: none; height: 44px; display: flex; align-items: center; gap: 5px">
                            <Each list=bars key=|i, _| i let:b>
                                <span style=css!("width: 6px; height: {}px; border-radius: 3px; background: #ff8a65; animation: bz-bar {}s ease-in-out infinite", b.h, b.s) />
                            </Each>
                        </div>
                    </div>
                    <div aria-live="polite" style="min-height: 66px; font-size: 22px; line-height: 1.5; font-weight: 800; text-wrap: pretty">
                        <Each list=heard key=|i, _| i let:w>
                            <span style=css!("color: {}", w.ink)>
                                <span>{txt!(w.t)}</span>
                                " "
                            </span>
                        </Each>
                        <span aria-hidden="true" style="display: inline-block; width: 4px; height: 24px; margin-bottom: -4px; border-radius: 2px; background: #2560f0" />
                    </div>
                    <div style="display: flex; align-items: center; justify-content: flex-end; gap: 6px">
                        <Button label=t!("Bỏ") kind="plain" on_press=on_cancel />
                        <Button label=t!("Nói xong") icon="check" on_press=on_stop />
                    </div>
                </Show>
                <Show when=step(VoiceStep::Think)>
                    <div style="font-size: 20px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.15">
                        {t!("Zét đang tách thông tin")}
                    </div>
                    <div style="min-height: 66px; font-size: 22px; line-height: 1.5; font-weight: 800; color: var(--ink-3)">
                        <span>{txt!(data.text)}</span>
                    </div>
                </Show>
                <Show when=step(VoiceStep::Review)>
                    <Show when=yes!(calm)>
                        <div style="display: flex; flex-direction: column; gap: 4px">
                            <div style="display: flex; align-items: center; gap: 12px">
                                <div style="flex: 1; min-width: 0; font-size: 20px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.15">
                                    {t!("Xem lại rồi thêm")}
                                </div>
                                <Button label=t!("Nói lại") kind="plain" icon="mic" on_press=on_again />
                            </div>
                            <Show when=move || data.with(|d| !d.offline)>
                                <div style="color: var(--ink-3); font-size: 15px; line-height: 1.45; text-wrap: pretty">
                                    {t!("Bạn nói: “")}
                                    <span>{txt!(data.text)}</span>
                                    "”"
                                </div>
                            </Show>
                            <Show when=yes!(data.offline)>
                                <div style="display: flex; align-items: center; gap: 8px; padding: 10px 12px; border-radius: 12px; background: var(--soft); color: var(--ink-2); font-weight: 700">
                                    <Icon icon="wifi-off" size=18.0 fill="none" stroke="var(--ink-2)" w=2.4 />
                                    {t!("Đang mất mạng nên cả câu thành tên task. Bạn sửa ở đây được.")}
                                </div>
                            </Show>
                        </div>
                    </Show>
                    <textarea aria-label=t!("Tên task") rows=at!(data.name_rows) prop:value=txt!(data.name) on:input=move |e| on_name.call(event_target_value(&e).replace('\n', " ")) on:keydown=move |e| {
                        if e.key() == "Enter" && !typing(&e) {
                            e.prevent_default();
                            on_add.call(());
                        }
                    } style="width: 100%; flex: none; box-sizing: border-box; padding: 9px 14px; border: 2px solid var(--line); border-bottom-width: 5px; border-radius: 14px; outline-color: var(--blue); background: var(--paper); color: var(--ink); font: 700 16px Nunito, sans-serif; resize: none; overflow: hidden; font-size: 19px; line-height: 1.35; font-weight: 800" />
                    <div data-chips style="display: flex; flex-wrap: wrap; gap: 8px">
                        {chips.with_value(|c| c.run())}
                    </div>
                    {move || picker.with_value(|p| p.as_ref().map(|p| p()))}
                    <div style="display: flex; align-items: center; justify-content: flex-end; gap: 6px">
                        <Button label=t!("Bỏ") kind="plain" on_press=on_cancel />
                        <Button label=t!("Thêm") on_press=move |_| on_add.call(()) />
                    </div>
                </Show>
            </div>
        </div>
    }
}
