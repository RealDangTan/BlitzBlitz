//! Từ DeskScene.dc.html của bản vẽ: màn hình nền giả, chỉ để so với bản vẽ. App thật nổi trên desktop thật.
use widgets::prelude::*;

#[component]
pub fn DeskScene(
    #[prop(into, optional)] app: Signal<bool>,
    #[prop(into, default = "15:00".into())] time: Signal<String>,
    #[prop(into, optional)] on_app: On,
) -> impl IntoView {
    view! {
        <div>
            <div style="position: absolute; inset: 0; overflow: hidden">
                <svg aria-hidden="true" viewBox="0 0 1440 900" preserveAspectRatio="xMidYMax slice" style="position: absolute; inset: 0; width: 100%; height: 100%; display: block" inner_html=include_str!("art/desk-scene-art.svg") />
                <div style="position: absolute; left: 22px; top: 58px; width: 92px; display: flex; flex-direction: column; align-items: center; gap: 5px">
                    <span data-hue="yellow" style="display: block">
                        <Icon icon="folder" size=46.0 fill="var(--face)" stroke="var(--hink)" w=1.5 />
                    </span>
                    <span style="font: 800 13px/1.2 Nunito, sans-serif; color: #23284a; text-align: center">
                        "Dự án"
                    </span>
                </div>
                <div style="position: absolute; left: 22px; top: 158px; width: 92px; display: flex; flex-direction: column; align-items: center; gap: 5px">
                    <span data-hue="sky" style="display: block">
                        <Icon icon="image" size=46.0 fill="var(--face)" stroke="var(--hink)" w=1.5 />
                    </span>
                    <span style="font: 800 13px/1.2 Nunito, sans-serif; color: #23284a; text-align: center">
                        "Ảnh chụp"
                    </span>
                </div>
                <div style="position: absolute; left: 22px; top: 258px; width: 92px; display: flex; flex-direction: column; align-items: center; gap: 5px">
                    <span data-hue="gray" style="display: block">
                        <Icon icon="file-text" size=46.0 fill="var(--face)" stroke="var(--hink)" w=1.5 />
                    </span>
                    <span style="font: 800 13px/1.2 Nunito, sans-serif; color: #23284a; text-align: center">
                        "Hợp đồng"
                    </span>
                </div>
                <Show when=yes!(app)>
                    <div aria-label="Một app khác đang mở" style="position: absolute; left: 260px; right: 66px; top: 52px; bottom: 112px; box-sizing: border-box; border: 2px solid #b9c1da; border-radius: 14px; background: #ffffff; overflow: hidden; display: flex; flex-direction: column">
                        <div style="flex: none; height: 42px; padding: 0 16px; background: #eceff7; display: flex; align-items: center; gap: 18px; font: 700 14px/1.3 Nunito, sans-serif; color: #4b5178">
                            <span style="flex: 1; padding-left: 70px; text-align: center">
                                "App đặt bàn cà phê"
                            </span>
                            <Icon icon="minus" size=16.0 fill="none" stroke="#5f6588" w=2.4 />
                            <span style="width: 11px; height: 11px; border: 2px solid #5f6588; border-radius: 3px" />
                            <Icon icon="x" size=16.0 fill="none" stroke="#5f6588" w=2.4 />
                        </div>
                        <div style="flex: 1; min-height: 0; display: flex">
                            <div style="flex: none; width: 152px; box-sizing: border-box; padding: 24px 18px; border-right: 2px solid #eceff7; display: flex; flex-direction: column; gap: 18px">
                                <span style="display: block; width: 70%; height: 10px; border-radius: 5px; background: #dfe3f0" />
                                <span style="display: block; width: 52%; height: 10px; border-radius: 5px; background: #dfe3f0" />
                                <span style="display: block; width: 84%; height: 10px; border-radius: 5px; background: #dfe3f0" />
                                <span style="display: block; width: 60%; height: 10px; border-radius: 5px; background: #dfe3f0" />
                                <span style="display: block; width: 76%; height: 10px; border-radius: 5px; background: #dfe3f0" />
                            </div>
                            <div style="flex: 1; min-width: 0; padding: 30px 34px; background: #f5f6fb; display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 26px; align-content: start">
                                <div style="height: 480px; box-sizing: border-box; padding: 16px; border-radius: 20px; background: #ffffff; border: 2px solid #dfe3f0; display: flex; flex-direction: column; gap: 14px">
                                    <span style="display: block; width: 46%; height: 13px; border-radius: 5px; background: #c9cfe6" />
                                    <div style="height: 170px; border-radius: 12px; overflow: hidden; opacity: .8">
                                        <Pic art="window" height="170px" />
                                    </div>
                                    <span style="display: block; width: 82%; height: 10px; border-radius: 5px; background: #dfe3f0" />
                                    <span style="display: block; width: 64%; height: 10px; border-radius: 5px; background: #dfe3f0" />
                                    <div style="display: grid; grid-template-columns: repeat(3, 1fr); gap: 10px">
                                        <span style="display: block; width: 100%; height: 44px; border-radius: 5px; background: #eceff7" />
                                        <span style="display: block; width: 100%; height: 44px; border-radius: 5px; background: #eceff7" />
                                        <span style="display: block; width: 100%; height: 44px; border-radius: 5px; background: #eceff7" />
                                    </div>
                                    <span style="flex: 1" />
                                    <span style="display: block; width: 100%; height: 40px; border-radius: 5px; background: #c9cfe6" />
                                </div>
                                <div style="height: 480px; box-sizing: border-box; padding: 16px; border-radius: 20px; background: #ffffff; border: 2px solid #dfe3f0; display: flex; flex-direction: column; gap: 14px">
                                    <span style="display: block; width: 46%; height: 13px; border-radius: 5px; background: #c9cfe6" />
                                    <div style="height: 170px; border-radius: 12px; overflow: hidden; opacity: .8">
                                        <Pic art="lamp" height="170px" />
                                    </div>
                                    <span style="display: block; width: 82%; height: 10px; border-radius: 5px; background: #dfe3f0" />
                                    <span style="display: block; width: 64%; height: 10px; border-radius: 5px; background: #dfe3f0" />
                                    <div style="display: grid; grid-template-columns: repeat(3, 1fr); gap: 10px">
                                        <span style="display: block; width: 100%; height: 44px; border-radius: 5px; background: #eceff7" />
                                        <span style="display: block; width: 100%; height: 44px; border-radius: 5px; background: #eceff7" />
                                        <span style="display: block; width: 100%; height: 44px; border-radius: 5px; background: #eceff7" />
                                    </div>
                                    <span style="flex: 1" />
                                    <span style="display: block; width: 100%; height: 40px; border-radius: 5px; background: #c9cfe6" />
                                </div>
                                <div style="height: 480px; box-sizing: border-box; padding: 16px; border-radius: 20px; background: #ffffff; border: 2px solid #dfe3f0; display: flex; flex-direction: column; gap: 14px">
                                    <span style="display: block; width: 46%; height: 13px; border-radius: 5px; background: #c9cfe6" />
                                    <div style="height: 170px; border-radius: 12px; overflow: hidden; opacity: .8">
                                        <Pic art="cup" height="170px" />
                                    </div>
                                    <span style="display: block; width: 82%; height: 10px; border-radius: 5px; background: #dfe3f0" />
                                    <span style="display: block; width: 64%; height: 10px; border-radius: 5px; background: #dfe3f0" />
                                    <div style="display: grid; grid-template-columns: repeat(3, 1fr); gap: 10px">
                                        <span style="display: block; width: 100%; height: 44px; border-radius: 5px; background: #eceff7" />
                                        <span style="display: block; width: 100%; height: 44px; border-radius: 5px; background: #eceff7" />
                                        <span style="display: block; width: 100%; height: 44px; border-radius: 5px; background: #eceff7" />
                                    </div>
                                    <span style="flex: 1" />
                                    <span style="display: block; width: 100%; height: 40px; border-radius: 5px; background: #c9cfe6" />
                                </div>
                            </div>
                            <div style="flex: none; width: 156px; padding: 24px 16px; box-sizing: border-box; border-left: 2px solid #eceff7; display: flex; flex-direction: column; gap: 14px">
                                <span style="display: block; width: 60%; height: 10px; border-radius: 5px; background: #dfe3f0" />
                                <span style="display: block; width: 100%; height: 10px; border-radius: 5px; background: #dfe3f0" />
                                <span style="display: block; width: 84%; height: 10px; border-radius: 5px; background: #dfe3f0" />
                                <span style="display: block; width: 100%; height: 10px; border-radius: 5px; background: #dfe3f0" />
                                <span style="display: block; width: 48%; height: 10px; border-radius: 5px; background: #dfe3f0" />
                                <span style="display: block; width: 92%; height: 10px; border-radius: 5px; background: #dfe3f0" />
                                <span style="display: block; width: 70%; height: 10px; border-radius: 5px; background: #dfe3f0" />
                            </div>
                        </div>
                    </div>
                </Show>
                <div style="position: absolute; left: 0; right: 0; bottom: 0; height: 56px; box-sizing: border-box; padding: 0 18px; background: #f1f4fb; border-top: 2px solid #d5dbec; display: flex; align-items: center; justify-content: center; gap: 8px">
                    <span data-hue="gray" style="width: 40px; height: 40px; border-radius: 11px; display: flex; align-items: center; justify-content: center">
                        <Icon icon="layout-grid" size=27.0 fill="var(--face)" stroke="var(--hink)" w=1.7 />
                    </span>
                    <span data-hue="yellow" style="width: 40px; height: 40px; border-radius: 11px; display: flex; align-items: center; justify-content: center">
                        <Icon icon="folder" size=27.0 fill="var(--face)" stroke="var(--hink)" w=1.7 />
                    </span>
                    <span data-hue="sky" style="width: 40px; height: 40px; border-radius: 11px; display: flex; align-items: center; justify-content: center">
                        <Icon icon="globe" size=27.0 fill="var(--face)" stroke="var(--hink)" w=1.7 />
                    </span>
                    <span data-hue="grape" style="width: 40px; height: 40px; border-radius: 11px; display: flex; align-items: center; justify-content: center">
                        <Icon icon="pen-tool" size=27.0 fill="var(--face)" stroke="var(--hink)" w=1.7 />
                    </span>
                    <span data-hue="coral" style="width: 40px; height: 40px; border-radius: 11px; display: flex; align-items: center; justify-content: center">
                        <Icon icon="mail" size=27.0 fill="var(--face)" stroke="var(--hink)" w=1.7 />
                    </span>
                    <button type="button" aria-label="Mở BlitzBlitz" title="BlitzBlitz" on:click=fire!(on_app) style="position: relative; width: 44px; height: 44px; padding: 0; border: 0; border-radius: 12px; background: #ffffff; display: flex; align-items: center; justify-content: center; cursor: pointer">
                        <Zet size=30.0 hands=false />
                        <span aria-hidden="true" style="position: absolute; left: 14px; bottom: 1px; width: 16px; height: 4px; border-radius: 2px; background: #2560f0" />
                    </button>
                    <div style="position: absolute; right: 18px; top: 0; height: 54px; display: flex; align-items: center; gap: 14px; font: 800 13px/1.3 Nunito, sans-serif; color: #4b5178">
                        <Icon icon="volume-2" size=19.0 fill="none" stroke="#4b5178" w=2.2 />
                        <span style="text-align: right">
                            <span>{txt!(time)}</span>
                            <br />
                            "23/12/2026"
                        </span>
                    </div>
                </div>
            </div>
        </div>
    }
}
