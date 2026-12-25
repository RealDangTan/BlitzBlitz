//! Từ MdBar.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn MdBar(
    #[prop(into, default = t!("Tự lưu").into())] saved: Signal<String>,
    #[prop(into, optional)] on_tool: On<&'static str>, // bold, head, list, todo, image, file, board
    #[prop(into, optional)] phone: Signal<bool>,
) -> impl IntoView {
    // Giữ con trỏ ở lại trong trang khi bấm nút.
    let keep = |e: ev::MouseEvent| e.prevent_default();
    let tool = move |what: &'static str| move |_| on_tool.call(what);
    let when = move |yes: &'static str, no: &'static str| calc(move || if phone.get() { yes } else { no });
    let key = when("flex: 1 1 0; min-width: 0; max-width: 48px; height: 46px", "flex: none; width: 36px; height: 38px");
    let gap = when("4", "7");
    let rest = when("none", "1");
    // Điện thoại: chừa chỗ cho vạch cuối màn khi không có bàn phím.
    let frame = when(
        "height: calc(74px - min(20px, var(--kb, 0px))); padding: 0 12px calc(20px - min(20px, var(--kb, 0px))) 6px",
        "height: 54px; padding: 0 14px",
    );
    view! {
        <div>
            <style>".md-tool:hover{background:var(--soft)!important}"</style>
            <div role="toolbar" aria-label=t!("Chèn vào trang") style=css!("width: 100%; box-sizing: border-box; {}; display: flex; align-items: center; gap: 1px; background: var(--paper)", frame)>
                <button type="button" class="md-tool" on:mousedown=keep on:click=tool("bold") aria-label=t!("Đậm") title=t!("Đậm") style=css!("{}; padding: 0; border: 0; border-radius: 10px; background: transparent; display: flex; align-items: center; justify-content: center; color: var(--ink-2); font-size: 19px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.15; line-height: 1; cursor: pointer", key)>
                    "B"
                </button>
                <button type="button" class="md-tool" on:mousedown=keep on:click=tool("head") aria-label=t!("Tiêu đề") title=t!("Tiêu đề") style=css!("{}; padding: 0; border: 0; border-radius: 10px; background: transparent; display: flex; align-items: center; justify-content: center; color: var(--ink-2); font-size: 19px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.15; line-height: 1; cursor: pointer", key)>
                    "H"
                </button>
                <button type="button" class="md-tool" on:mousedown=keep on:click=tool("list") aria-label=t!("Danh sách") title=t!("Danh sách") style=css!("{}; padding: 0; border: 0; border-radius: 10px; background: transparent; display: flex; align-items: center; justify-content: center; color: var(--ink-2); font-size: 19px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.15; line-height: 1; cursor: pointer", key)>
                    <Icon icon="list" size=20.0 fill="none" stroke="var(--ink-2)" w=2.3 />
                </button>
                <button type="button" class="md-tool" on:mousedown=keep on:click=tool("todo") aria-label=t!("Ô tick") title=t!("Ô tick") style=css!("{}; padding: 0; border: 0; border-radius: 10px; background: transparent; display: flex; align-items: center; justify-content: center; color: var(--ink-2); font-size: 19px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.15; line-height: 1; cursor: pointer", key)>
                    <Icon icon="square-check" size=20.0 fill="none" stroke="var(--ink-2)" w=2.3 />
                </button>
                <span aria-hidden="true" style=css!("flex: none; width: 2px; height: 22px; margin: 0 {}px; border-radius: 1px; background: var(--line)", gap) />
                <button type="button" class="md-tool" on:mousedown=keep on:click=tool("image") aria-label=t!("Ảnh") title=t!("Ảnh") style=css!("{}; padding: 0; border: 0; border-radius: 10px; background: transparent; display: flex; align-items: center; justify-content: center; color: var(--ink-2); font-size: 19px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.15; line-height: 1; cursor: pointer", key)>
                    <Icon icon="image" size=20.0 fill="none" stroke="var(--ink-2)" w=2.3 />
                </button>
                <button type="button" class="md-tool" on:mousedown=keep on:click=tool("file") aria-label="File" title="File" style=css!("{}; padding: 0; border: 0; border-radius: 10px; background: transparent; display: flex; align-items: center; justify-content: center; color: var(--ink-2); font-size: 19px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.15; line-height: 1; cursor: pointer", key)>
                    <Icon icon="paperclip" size=20.0 fill="none" stroke="var(--ink-2)" w=2.3 />
                </button>
                <button type="button" class="md-tool" on:mousedown=keep on:click=tool("board") aria-label="Board" title="Board" style=css!("{}; padding: 0; border: 0; border-radius: 10px; background: transparent; display: flex; align-items: center; justify-content: center; color: var(--ink-2); font-size: 19px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.15; line-height: 1; cursor: pointer", key)>
                    <Icon icon="presentation" size=20.0 fill="none" stroke="var(--ink-2)" w=2.3 />
                </button>
                <span style=css!("flex: {}", rest) />
                <span aria-live="polite" style="flex: none; display: flex; align-items: center; gap: 5px; color: var(--ink-3); font-size: 13px; font-weight: 800">
                    <Icon icon="check" size=15.0 fill="none" stroke="#2fb873" w=3.6 />
                    <span>{txt!(saved)}</span>
                </span>
            </div>
        </div>
    }
}
