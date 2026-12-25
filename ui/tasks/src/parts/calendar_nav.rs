//! Từ CalendarNav.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn CalendarNav(
    #[prop(into)] span: Signal<Span>,
    #[prop(into, default = "Tháng 12, 2026".into())] title: Signal<String>,
    #[prop(into, optional)] off: Signal<bool>,
    #[prop(into, optional)] phone: Signal<bool>,
    #[prop(into, optional)] on_span: On<Span>,
    #[prop(into, optional)] on_prev: On,
    #[prop(into, optional)] on_next: On,
    #[prop(into, optional)] on_today: On,
) -> impl IntoView {
    let spans = Signal::stored(vec![(Span::Day, t!("Ngày" @ "lịch")), (Span::Month, t!("Tháng")), (Span::Year, t!("Năm"))]);
    let unit = calc(move || match span.get() {
        Span::Day => t!("Ngày" @ "lịch"),
        Span::Month => t!("Tháng"),
        Span::Year => t!("Năm"),
    });
    let prev_label = calc(move || t!("{} trước", unit.get()));
    let next_label = calc(move || t!("{} sau", unit.get()));
    let desk = calc(move || !phone.get());
    view! {
        <div>
            <Show when=yes!(phone)>
                <div style="width: 100%; display: flex; align-items: center; justify-content: space-between; gap: 6px">
                    <div style="flex: none">
                        <PeriodNav title=title prev_label=prev_label next_label=next_label least=72.0 high=48.0 off=off on_prev=on_prev on_next=on_next on_today=on_today />
                    </div>
                    <div style="flex: 1; min-width: 0; max-width: 216px">
                        <Segmented label=t!("Xem theo") fill=true>
                            <Each list=spans key=|i, _| i let:v>
                                <div style="flex: 1 1 auto; min-width: 0">
                                    <SegItem icon="" label=calc(move || v.get().1.to_owned()) hue="sky" pad=0.0 fill=true on=calc(move || v.get().0 == span.get()) on_press=move |_| on_span.call(v.get_untracked().0) />
                                </div>
                            </Each>
                        </Segmented>
                    </div>
                </div>
            </Show>
            <Show when=yes!(desk)>
                <div style="width: max-content; display: flex; align-items: center; gap: 12px">
                    <Segmented label=t!("Xem theo")>
                        <Each list=spans key=|i, _| i let:v>
                            <SegItem icon="" label=calc(move || v.get().1.to_owned()) hue="sky" pad=11.0 on=calc(move || v.get().0 == span.get()) on_press=move |_| on_span.call(v.get_untracked().0) />
                        </Each>
                    </Segmented>
                    <PeriodNav title=title prev_label=prev_label next_label=next_label least=128.0 off=off on_prev=on_prev on_next=on_next on_today=on_today />
                </div>
            </Show>
        </div>
    }
}
