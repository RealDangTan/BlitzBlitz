//! Từ DockHeader.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn DockHeader(
    #[prop(into, default = "Tasks".into())] title: Signal<String>,
    #[prop(into, optional)] sort_on: Signal<bool>,
    #[prop(into, optional)] keys: Signal<String>,
    #[prop(into, optional)] q: Signal<String>,
    #[prop(into, optional)] search_ref: NodeRef<html::Input>,
    #[prop(into, optional)] on_search: On<String>,
    #[prop(into, optional)] on_sort: On,
) -> impl IntoView {
    let has_sort = on_sort.is_set();
    view! {
        <div>
            <div style="width: 100%; display: flex; flex-direction: column; gap: 14px">
                <h1 style="margin: 0; padding: 0 6px; font-size: 26px; font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.15">
                    <span>{txt!(title)}</span>
                </h1>
                <div style="display: flex; gap: 8px">
                    <div style="flex: 1; min-width: 0">
                        <SearchField value=q on_text=on_search keys=keys input_ref=search_ref />
                    </div>
                    <Show when=move || has_sort>
                        <IconButton icon="arrow-down-up" label=t!("Sắp xếp") on=sort_on on_press=on_sort />
                    </Show>
                </div>
            </div>
        </div>
    }
}
