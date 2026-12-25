//! Từ DatePager.dc.html của bản vẽ: hai trang của bảng ngày, "Ngày" cho một việc và "Đếm ngày" cho một dịp.
use crate::prelude::*;

/// Vẽ [`DatePicker`] hoặc [`CountPicker`] và đưa cho nó nút chuyển trang, để nút nằm trong khung và chỉ có ở trang chính.
#[component]
pub fn DatePager(
    /// Đang ở trang đếm ngày.
    #[prop(into)]
    count: Signal<bool>,
    /// Chỉ có trang ngày, như với ghi chú: không có nút chuyển.
    #[prop(into, optional)]
    single: Signal<bool>,
    /// Đổi trang: `true` là sang đếm ngày.
    #[prop(into)]
    on_turn: On<bool>,
    /// Vẽ một trang (`true` là đếm ngày), với thứ phải đứng trên cùng của nó.
    #[prop(into)]
    page: Callback<(bool, ChildrenFn), AnyView>,
) -> impl IntoView {
    let count = Memo::new(move |_| count.get());
    // Đổi trang là dựng lại cả bảng, nên con trỏ phải tự đi theo sang nút mới.
    let turned = StoredValue::new(false);
    let turn = move |to: bool| {
        if to != count.get_untracked() {
            turned.set_value(true);
            on_turn.call(to);
        }
    };
    let on_key = move |e: ev::KeyboardEvent| {
        let to = match e.key().as_str() {
            "ArrowLeft" | "Home" => false,
            "ArrowRight" | "End" => true,
            _ => return,
        };
        e.prevent_default();
        turn(to);
    };
    let many = calc(move || !single.get());
    let switch = move || {
        let group = NodeRef::<html::Div>::new();
        Effect::new(move |_| {
            let Some(group) = group.get().filter(|_| turned.try_update_value(std::mem::take) == Some(true)) else { return };
            request_animation_frame(move || {
                if let Some(on) = crate::dom::all(&group, r#"button[aria-pressed="true"]"#).first() {
                    crate::dom::focus(on);
                }
            });
        });
        let item = move |to: bool, label: &'static str| view! {
            <div style="flex: 1; min-width: 0">
                <SegItem icon="" label=label pad=8.0 fill=true on=calc(move || count.get() == to) on_press=move |_| turn(to) />
            </div>
        };
        view! {
            <Show when=yes!(many)>
                <div node_ref=group on:keydown=on_key style="max-width: 340px; margin: 0 auto 14px">
                    <Segmented label=t!("Loại ngày") fill=true>
                        {item(false, t!("Ngày"))} {item(true, t!("Đếm ngày"))}
                    </Segmented>
                </div>
            </Show>
        }
        .into_any()
    };
    let top: ChildrenFn = std::sync::Arc::new(switch);
    view! { <div>{move || page.run((count.get(), top.clone()))}</div> }
}
