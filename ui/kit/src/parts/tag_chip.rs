//! Từ TagChip.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn TagChip(
    #[prop(into, default = "Khách hàng".into())] label: Signal<String>,
    #[prop(into, default = "briefcase".into())] icon: Signal<String>,
    #[prop(into, default = "sky".into())] hue: Signal<&'static str>, // ["yellow","sky","coral","grape","mint","pink"]
    #[prop(into, default = true.into())] clear: Signal<bool>,
    #[prop(into, optional)] on_press: On,
    #[prop(into, optional)] on_clear: On,
) -> impl IntoView {
    let live = on_press.is_set();
    let gap = calc(move || if clear.get() { 0 } else { 11 });
    let say = calc(move || format!("Tag {}", label.get()));
    let clear_say = calc(move || t!("Gỡ tag {}", label.get()));
    view! {
        <div>
            <div data-hue=at!(hue) style="width: max-content; max-width: 100%; height: 38px; border-radius: 12px; background: var(--halo); display: flex; align-items: center; color: var(--tink); font: 800 14px/1.2 Nunito, sans-serif">
                <Show when=move || live>
                    <button type="button" on:click=fire!(on_press) aria-label=at!(say) title=at!(say) style=css!("flex: 0 1 auto; min-width: 0; height: 38px; padding: 0 {}px 0 9px; border: 0; border-radius: 12px; background: transparent; display: flex; align-items: center; gap: 5px; color: inherit; font: inherit; cursor: pointer", gap)>
                        <Icon icon=icon size=17.0 fill="var(--fill)" stroke="var(--tink)" w=2.0 />
                        <span style="min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap">
                            <span>{txt!(label)}</span>
                        </span>
                    </button>
                </Show>
                <Show when=move || !live>
                    <span style=css!("flex: 0 1 auto; min-width: 0; padding: 0 {}px 0 9px; display: flex; align-items: center; gap: 5px", gap)>
                        <Icon icon=icon size=17.0 fill="var(--fill)" stroke="var(--tink)" w=2.0 />
                        <span style="min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap">
                            <span>{txt!(label)}</span>
                        </span>
                    </span>
                </Show>
                <Show when=yes!(clear)>
                    <button type="button" on:click=fire!(on_clear) data-clear aria-label=at!(clear_say) title=at!(clear_say) style="flex: none; width: 34px; height: 38px; padding: 0; border: 0; border-radius: 12px; background: transparent; display: flex; align-items: center; justify-content: center; cursor: pointer">
                        <span style="width: 20px; height: 20px; border-radius: 50%; background: var(--light); display: flex; align-items: center; justify-content: center">
                            <Icon icon="x" size=12.0 fill="none" stroke="var(--tink)" w=3.6 />
                        </span>
                    </button>
                </Show>
            </div>
        </div>
    }
}
