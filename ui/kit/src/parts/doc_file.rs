//! Từ DocFile.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn DocFile(
    #[prop(into, default = "Báo giá v2".into())] label: Signal<String>,
    #[prop(into, default = "PDF".into())] kind: Signal<String>,
    #[prop(into, optional)] href: Signal<String>,
    #[prop(into, optional)] on_open: On,
    #[prop(into, optional)] on_remove: On,
) -> impl IntoView {
    let board = calc(move || kind.get() == "BOARD");
    let file = calc(move || !board.get());
    let hue = calc(move || file_hue(&kind.get()));
    let icon = calc(move || match kind.get().as_str() {
        "BOARD" => "presentation",
        "LINK" => "link",
        _ => "file",
    });
    let sub = calc(move || match kind.get().as_str() {
        "BOARD" => "Board".to_owned(),
        "LINK" => "Link".to_owned(),
        kind => format!("File {kind}"),
    });
    let bg = calc(move || if board.get() { "var(--halo)" } else { "var(--paper)" });
    let line = calc(move || if board.get() { "var(--light)" } else { "var(--line)" });
    let can_remove = on_remove.is_set();
    let remove_label = calc(move || t!("Bỏ {} khỏi trang", label.get()));
    view! {
        <div>
            <div data-hue=at!(hue) style=css!("width: 100%; min-height: 58px; box-sizing: border-box; background: {}; border: 2px solid {}; border-bottom: 5px solid {}; border-radius: 16px; display: flex; align-items: stretch", bg, line, line)>
                <Show when=yes!(board)>
                    <a href=at!(href) on:click=move |e| on_open.follow(e) style="flex: 1; min-width: 0; padding: 6px 4px 6px 10px; border: 0; background: transparent; display: flex; align-items: center; gap: 12px; color: var(--ink); font-family: inherit; text-align: left; text-decoration: none; cursor: pointer">
                        <span style="flex: none; width: 36px; height: 36px; box-sizing: border-box; background: var(--face); border: 2px solid var(--edge); border-bottom: 4px solid var(--edge); border-radius: 11px; display: flex; align-items: center; justify-content: center">
                            <Icon icon=icon size=19.0 fill="none" stroke="var(--hink)" w=2.4 />
                        </span>
                        <span style="flex: 1; min-width: 0">
                            <span style="display: block; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-size: 15px; font-weight: 800; line-height: 1.3">
                                <span>{txt!(label)}</span>
                            </span>
                            <span style="display: block; font-size: 13px; font-weight: 700; line-height: 1.3; color: var(--ink-2)">
                                <span>{txt!(sub)}</span>
                            </span>
                        </span>
                    </a>
                </Show>
                <Show when=yes!(file)>
                    <button type="button" on:click=fire!(on_open) style="flex: 1; min-width: 0; padding: 6px 4px 6px 10px; border: 0; background: transparent; display: flex; align-items: center; gap: 12px; color: var(--ink); font-family: inherit; text-align: left; text-decoration: none; cursor: pointer">
                        <span style="flex: none; width: 36px; height: 36px; box-sizing: border-box; background: var(--face); border: 2px solid var(--edge); border-bottom: 4px solid var(--edge); border-radius: 11px; display: flex; align-items: center; justify-content: center">
                            <Icon icon=icon size=19.0 fill="none" stroke="var(--hink)" w=2.4 />
                        </span>
                        <span style="flex: 1; min-width: 0">
                            <span style="display: block; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-size: 15px; font-weight: 800; line-height: 1.3">
                                <span>{txt!(label)}</span>
                            </span>
                            <span style="display: block; font-size: 13px; font-weight: 700; line-height: 1.3; color: var(--ink-2)">
                                <span>{txt!(sub)}</span>
                            </span>
                        </span>
                    </button>
                </Show>
                <Show when=move || can_remove>
                    <button type="button" on:click=fire!(on_remove) aria-label=at!(remove_label) title=at!(remove_label) style="flex: none; width: 40px; padding: 0; border: 0; background: transparent; display: flex; align-items: center; justify-content: center; cursor: pointer">
                        <Icon icon="x" size=15.0 fill="none" stroke="var(--ink-3)" w=3.0 />
                    </button>
                </Show>
            </div>
        </div>
    }
}
