//! Danh sách mà mỗi dòng là một signal: dòng cũ được giữ lại và chỉ đổi đúng chỗ cần đổi.

use leptos::prelude::*;
use std::collections::HashMap;
use std::hash::Hash;
use std::sync::{Arc, Mutex};

/// `<Each list=rows key=|i, row| row.id.clone() let:row>`; `row` là `Signal<T>`.
///
/// Khóa theo thứ tự (`|i, _| i`) thì giống bản vẽ. Với thứ có thể thêm, xóa, kéo hay đang gõ dở thì dùng id,
/// để con trỏ, hoạt ảnh và ô đang gõ đi theo đúng dòng của nó.
#[component]
pub fn Each<T, K, KF, V, C>(
    #[prop(into)] list: Signal<Vec<T>>,
    key: KF,
    children: C,
) -> impl IntoView
where
    T: Clone + Send + Sync + 'static,
    K: Clone + Eq + Hash + Send + Sync + 'static,
    KF: Fn(usize, &T) -> K + Send + Sync + 'static,
    V: IntoView + 'static,
    C: Fn(Signal<T>) -> V + Clone + Send + Sync + 'static,
{
    let rows: Arc<Mutex<HashMap<K, ArcRwSignal<T>>>> = Arc::default();
    let live = {
        let rows = rows.clone();
        move || {
            let now = list.get();
            let mut have = rows.lock().unwrap_or_else(|e| e.into_inner());
            let mut keys: Vec<(K, ArcRwSignal<T>)> = Vec::with_capacity(now.len());
            let mut next = HashMap::with_capacity(now.len());
            for (i, item) in now.into_iter().enumerate() {
                let k = key(i, &item);
                // Hai dòng trùng khóa thì chỉ giữ dòng đầu, còn hơn là vẽ sai cả danh sách.
                if next.contains_key(&k) {
                    continue;
                }
                let row = match have.remove(&k) {
                    Some(row) => {
                        row.set(item);
                        row
                    }
                    None => ArcRwSignal::new(item),
                };
                next.insert(k.clone(), row.clone());
                keys.push((k, row));
            }
            *have = next;
            keys
        }
    };
    view! {
        <For each=live key=|(k, _)| k.clone() children=move |(_, row)| children(Signal::from(row)) />
    }
}
