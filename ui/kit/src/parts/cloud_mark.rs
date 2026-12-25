//! Từ CloudMark.dc.html của bản vẽ. Đứng ngay trước nút ba chấm của thứ đang ở trên cloud.
use crate::prelude::*;

#[component]
pub fn CloudMark() -> impl IntoView {
    view! {
        <div>
            <span role="img" aria-label=t!("Đang ở trên cloud") title=t!("Đang ở trên cloud") style="flex: none; display: block">
                <Icon icon="cloud" size=19.0 fill="none" stroke="var(--blue-2)" w=2.6 />
            </span>
        </div>
    }
}
