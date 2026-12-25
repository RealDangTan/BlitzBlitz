//! Từ WidgetArt.dc.html của bản vẽ.
use crate::prelude::*;
use blitz_core::wire::WidgetGroup;

#[component]
pub fn WidgetArt(
    #[prop(into)] art: Signal<WidgetKind>,
) -> impl IntoView {
    let is = move |kind: WidgetKind| move || art.get() == kind;
    let hue = calc(move || match art.get() {
        WidgetKind::Note | WidgetKind::Today => "sky",
        WidgetKind::Pomo => "pink",
        WidgetKind::Habit => "coral",
        WidgetKind::Zet => "grape",
        WidgetKind::Game | WidgetKind::Isle => "mint",
        other => other.look().1.as_str(),
    });
    // Ba mươi widget thêm sau không có tranh riêng, dùng chính icon của nó phóng to.
    let plain = calc(move || art.get().group() != WidgetGroup::Main);
    let icon = calc(move || art.get().look().0.to_owned());
    view! {
        <div>
            <div data-hue=at!(hue) aria-hidden="true" style="position: relative; width: 96px; height: 96px; border-radius: 20px; background: var(--halo); overflow: hidden; isolation: isolate">
                <Show when=is(WidgetKind::Note)>
                    <div data-hue="pink" style="position: absolute; left: 26px; top: 30px; width: 58px; height: 52px; box-sizing: border-box; padding: 8px 7px; background: var(--face); box-shadow: 0 4px 0 var(--edge); border-radius: 4px; transform: rotate(5deg); color: var(--hink); font: 800 13px/1.15 Nunito, sans-serif" />
                    <div data-hue="yellow" style="position: absolute; left: 12px; top: 16px; width: 58px; height: 52px; box-sizing: border-box; padding: 8px 7px; background: var(--face); box-shadow: 0 4px 0 var(--edge); border-radius: 4px; transform: rotate(-5deg); color: var(--hink); font: 800 13px/1.15 Nunito, sans-serif">
                        {t!("Gọi anh Nam")}
                    </div>
                </Show>
                <Show when=is(WidgetKind::Pomo)>
                    <svg width="96" height="96" viewBox="0 0 96 96" style="display: block" inner_html=include_str!("art/widget-art-pomo.svg") />
                </Show>
                <Show when=is(WidgetKind::Today)>
                    <div style="position: absolute; left: 12px; top: 14px; width: 72px; height: 66px; box-sizing: border-box; padding: 9px 8px; border: 2px solid #84d6ff; border-bottom-width: 5px; border-radius: 12px; background: #ffffff; display: flex; flex-direction: column; justify-content: space-between">
                        <span style="display: flex; align-items: center; gap: 6px">
                            <span style="flex: none; display: block; width: 15px; height: 15px; box-sizing: border-box; border-radius: 5px; border: 3px solid #f0412f; background: #ffffff" />
                            <span style="display: block; width: 34px; height: 6px; border-radius: 3px; background: #c9cfe6" />
                        </span>
                        <span style="display: flex; align-items: center; gap: 6px">
                            <span style="flex: none; display: block; width: 15px; height: 15px; box-sizing: border-box; border-radius: 5px; border: 3px solid #2fb873; background: #2fb873" />
                            <span style="display: block; width: 24px; height: 6px; border-radius: 3px; background: #c9cfe6" />
                        </span>
                        <span style="display: flex; align-items: center; gap: 6px">
                            <span style="flex: none; display: block; width: 15px; height: 15px; box-sizing: border-box; border-radius: 5px; border: 3px solid #2f6bff; background: #ffffff" />
                            <span style="display: block; width: 30px; height: 6px; border-radius: 3px; background: #c9cfe6" />
                        </span>
                    </div>
                </Show>
                <Show when=is(WidgetKind::Habit)>
                    <span data-hue="coral" style="position: absolute; left: 10px; top: 28px; width: 48px; height: 48px; box-sizing: border-box; border-radius: 50%; background: var(--face); border: 3px solid var(--edge); border-bottom-width: 6px" />
                    <span data-hue="sky" style="position: absolute; left: 50px; top: 14px; width: 34px; height: 34px; box-sizing: border-box; border-radius: 50%; background: var(--face); border: 3px solid var(--edge); border-bottom-width: 6px" />
                    <span data-hue="grape" style="position: absolute; left: 56px; top: 54px; width: 26px; height: 26px; box-sizing: border-box; border-radius: 50%; background: var(--face); border: 3px solid var(--edge); border-bottom-width: 6px" />
                </Show>
                <Show when=is(WidgetKind::Zet)>
                    <div style="position: absolute; left: 22px; top: 18px">
                        <Zet size=52.0 />
                    </div>
                    <div style="position: absolute; left: 0; right: 0; bottom: 0; height: 20px; background: #36125f; display: flex; align-items: center; justify-content: center; gap: 5px">
                        <span style="display: block; width: 8px; height: 8px; border-radius: 3px; background: #4cc3ff" />
                        <span style="display: block; width: 8px; height: 8px; border-radius: 3px; background: #ffd21f" />
                        <span style="display: block; width: 8px; height: 8px; border-radius: 3px; background: #5fdd9d" />
                    </div>
                </Show>
                <Show when=is(WidgetKind::Game)>
                    <div style="position: absolute; left: 14px; top: 8px; transform: rotate(-12deg)">
                        <Zet size=40.0 hands=false />
                    </div>
                    <div data-hue="grape" style="position: absolute; left: 50px; bottom: 17px; width: 17px; height: 24px; box-sizing: border-box; border-radius: 5px 5px 0 0; background: var(--face); border: 3px solid var(--edge); border-bottom: 0" />
                    <div data-hue="coral" style="position: absolute; left: 72px; bottom: 17px; width: 14px; height: 15px; box-sizing: border-box; border-radius: 5px 5px 0 0; background: var(--face); border: 3px solid var(--edge); border-bottom: 0" />
                    <div style="position: absolute; left: 0; right: 0; bottom: 11px; height: 6px; background: #2fb873" />
                </Show>
                <Show when=is(WidgetKind::Isle)>
                    <svg width="96" height="96" viewBox="0 0 100 100" preserveAspectRatio="none" style="display: block" inner_html=include_str!("../../../widgets/src/parts/art/pet-isle.svg") />
                    <div style="position: absolute; left: 20px; top: 21px">
                        <widgets::parts::Pet sp="rua-reu" size=56.0 />
                    </div>
                </Show>
                <Show when=yes!(plain)>
                    <div style="height: 100%; display: flex; align-items: center; justify-content: center">
                        <Icon icon=icon size=50.0 fill="var(--fill)" stroke="var(--tink)" w=1.8 />
                    </div>
                </Show>
            </div>
        </div>
    }
}
