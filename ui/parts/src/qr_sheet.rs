//! Mã QR của phần nền, vẽ thành một tấm giấy trắng có viền. Bản tối cũng giữ chấm đậm trên nền trắng, vì nhiều app chỉ quét
//! được kiểu đó.
use crate::prelude::*;

/// Khung nhìn và phần chấm đen của một mã QR.
#[derive(Clone, PartialEq)]
struct Cells {
    view: String,
    dots: String,
}

/// Rút hai thứ đó từ SVG của phần nền, để vẽ lại bằng màu và viền của tấm này.
fn dark_cells(svg: &str) -> Cells {
    let attr = |name: &str| {
        let (_, rest) = svg.split_once(&format!(" {name}=\""))?;
        rest.split_once('"').map(|(value, _)| value.to_owned())
    };
    Cells { view: attr("viewBox").unwrap_or_else(|| "0 0 1 1".into()), dots: attr("d").unwrap_or_default() }
}

#[component]
pub fn QrSheet(
    /// SVG từ `blitz_sync::qr_svg`. Trống thì tấm giấy để trắng.
    #[prop(into)]
    svg: Signal<String>,
    #[prop(into)] size: Signal<i32>,
    #[prop(into)] say: Signal<String>,
) -> impl IntoView {
    let qr = Memo::new(move |_| svg.with(|svg| dark_cells(svg)));
    let (view, dots) = (sig!(qr.view), sig!(qr.dots));
    view! {
        <div style="flex: none">
            <svg role="img" aria-label=at!(say) width=at!(size) height=at!(size) viewBox=at!(view) style="display: block; box-sizing: border-box; background: #ffffff; border: 2px solid #e3e6f2; border-bottom: 5px solid #e3e6f2; border-radius: 18px">
                <path d=at!(dots) fill="#23284a" />
            </svg>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_code_from_the_shell_is_redrawn_without_its_own_colours() {
        let svg = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 29 29" shape-rendering="crispEdges"><path fill="currentColor" d="M4 4h1v1h-1z"/></svg>"#;
        let qr = dark_cells(svg);
        assert_eq!((qr.view.as_str(), qr.dots.as_str()), ("0 0 29 29", "M4 4h1v1h-1z"));
        assert_eq!(dark_cells("").dots, "");
    }
}
