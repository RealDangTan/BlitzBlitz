//! Đường nối các habit trong một Stack: một chuỗi hạt cong từ habit làm trước tới habit làm sau, với khóa nối ở giữa. Làm
//! xong habit trước thì hạt sáng lên và chạy về phía habit kế.

use super::drag::What;
use crate::plan::{GHOST, Round, Xy};
use crate::prelude::*;

/// Vòng viền của bong bóng nằm ngoài bán kính của nó 11 px, nên đường nối bắt đầu xa hơn thế một chút.
const RIM: f64 = 16.0;
/// Hai bong bóng gần nhau quá thì không còn chỗ cho chuỗi hạt: chỉ còn khóa nối, kẹp giữa hai viền.
const TIGHT: f64 = 76.0;

const FLOW: &str = "@keyframes habit-flow{to{stroke-dashoffset:-15px}}";

/// Hình của một đường nối, tính theo mặt canvas.
#[derive(Clone, Debug, Default, PartialEq)]
struct Way {
    /// Đường cong. Trống khi hai bong bóng sát nhau.
    line: String,
    /// Chỗ và hướng của đầu mũi tên.
    tip: String,
    /// Chỗ của khóa nối.
    mid: Xy,
}

/// Đi từ `a` tới `b`. `None` khi hai bong bóng chồng tâm lên nhau.
fn way(a: Round, b: Round) -> Option<Way> {
    let far = (b.x - a.x).hypot(b.y - a.y);
    if far < 1.0 {
        return None;
    }
    let (ux, uy) = ((b.x - a.x) / far, (b.y - a.y) / far);
    let room = far - a.r - b.r;
    let half = a.r + room / 2.0;
    let flat = (a.x + ux * half, a.y + uy * half);
    if room < TIGHT {
        return Some(Way { mid: flat, ..Way::default() });
    }
    // Đi từ trái sang phải thì cong lên trên, như một bước nhảy.
    let bend = (room * 0.5).min(110.0);
    let peak = (flat.0 + uy * bend, flat.1 - ux * bend);
    let edge = |c: Round, gap: f64| {
        let (dx, dy) = (peak.0 - c.x, peak.1 - c.y);
        let k = (c.r + gap) / dx.hypot(dy).max(1.0);
        (c.x + dx * k, c.y + dy * k)
    };
    let (from, to) = (edge(a, RIM), edge(b, RIM + 4.0));
    let turn = (to.1 - peak.1).atan2(to.0 - peak.0).to_degrees();
    Some(Way {
        line: format!("M{:.1} {:.1}Q{:.1} {:.1} {:.1} {:.1}", from.0, from.1, peak.0, peak.1, to.0, to.1),
        tip: format!("translate({:.1} {:.1}) rotate({turn:.1})", to.0, to.1),
        mid: ((from.0 + 2.0 * peak.0 + to.0) / 4.0, (from.1 + 2.0 * peak.1 + to.1) / 4.0),
    })
}

#[derive(Clone, PartialEq)]
struct Row {
    /// Habit làm sau.
    id: Id,
    hue: Word,
    /// Tới lượt habit làm sau.
    lit: bool,
    way: Way,
}

#[component]
pub fn Links() -> impl IntoView {
    let s = State::here();
    let rows = Memo::new(move |_| {
        // Đang kéo một đầu thì đường nối theo tay.
        let place = |id: &str, group: &str| {
            let at = s.plan.with(|p| p.at.get(id).copied())?;
            let (dx, dy) = s.carried(&What::Bubble(id.to_owned()), Some(group)).unwrap_or_default();
            Some(Round { x: at.x + dx, y: at.y + dy, r: at.r })
        };
        s.scene.with(|scene| {
            let link = |first: &str, id: &str, group: &str, hue: Word, lit: bool| {
                let first = scene.bubble(first)?;
                let way = way(place(&first.id, &first.group)?, place(id, group)?)?;
                Some(Row { id: id.to_owned(), hue, lit, way })
            };
            // Habit đang tạo cũng nối ngay, để thấy nó sẽ đứng sau ai.
            let new = s.form.with(|f| match f {
                Some(Form { cue: CueDraft::After(Some(first)), group, hue, .. }) => link(first, GHOST, group, hue.as_str(), false),
                _ => None,
            });
            scene.bubbles.iter().filter_map(|b| link(b.after.as_deref()?, &b.id, &b.group, b.hue, b.cued)).chain(new).collect::<Vec<_>>()
        })
    });
    view! {
        <style>{FLOW}</style>
        <Each list=rows key=|_, l| l.id.clone() let:l>
            {
                let ink = calc(move || if l.with(|l| l.lit) { "var(--edge)" } else { "var(--light)" });
                let flow = calc(move || if l.with(|l| l.lit) { "animation: habit-flow .7s linear infinite" } else { "" });
                let lock = calc(move || if l.with(|l| l.lit) { "background: var(--face); border: 3px solid var(--edge); animation: bz-pop .5s ease" } else { "background: var(--paper); border: 3px solid var(--light)" });
                let glyph = calc(move || if l.with(|l| l.lit) { "var(--hink)" } else { "var(--tink)" });
                let long = calc(move || l.with(|l| !l.way.line.is_empty()));
                let (x, y) = (calc(move || l.with(|l| l.way.mid.0)), calc(move || l.with(|l| l.way.mid.1)));
                view! {
                    <div aria-hidden="true" data-hue=at!(l.hue) style="pointer-events: none">
                        <Show when=yes!(long)>
                            <svg style="position: absolute; z-index: 1; left: 0; top: 0; width: 1px; height: 1px; overflow: visible; fill: none; stroke-linecap: round; stroke-linejoin: round">
                                <path d=at!(l.way.line) style=css!("stroke: {}; stroke-width: 8; stroke-dasharray: .1 14.9; {}", ink, flow) />
                                <path d={"M-9 -9L0 0L-9 9"} transform=at!(l.way.tip) style=css!("stroke: {}; stroke-width: 6", ink) />
                            </svg>
                        </Show>
                        <div style=css!("position: absolute; z-index: 3; left: {}px; top: {}px; translate: -50% -50%", x, y)>
                            <div style=css!("width: 32px; height: 32px; box-sizing: border-box; border-radius: 50%; display: flex; align-items: center; justify-content: center; {}", lock)>
                                <Icon icon="link" size=16.0 fill="none" stroke=glyph w=3.0 />
                            </div>
                        </div>
                    </div>
                }
            }
        </Each>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(x: f64, y: f64) -> Round {
        Round { x, y, r: 50.0 }
    }

    #[test]
    fn a_far_link_leaps_from_rim_to_rim() {
        let way = way(at(0.0, 0.0), at(400.0, 0.0)).unwrap();
        // Từ trái sang phải thì khóa nối nằm giữa và ở phía trên.
        assert!((way.mid.0 - 200.0).abs() < 2.0 && way.mid.1 < -20.0);
        let ends: Vec<f64> = way.line.split(['M', 'Q', ' ']).filter_map(|n| n.parse().ok()).collect();
        let [x, y, _, _, to_x, to_y] = ends[..] else { panic!("{}", way.line) };
        assert!((f64::hypot(x, y) - 66.0).abs() < 0.2, "ra khỏi viền của habit trước");
        assert!((f64::hypot(to_x - 400.0, to_y) - 70.0).abs() < 0.2, "dừng trước viền của habit sau");
    }

    #[test]
    fn bubbles_side_by_side_only_get_the_lock() {
        let way = way(at(0.0, 0.0), at(0.0, 120.0)).unwrap();
        assert_eq!((way.line.as_str(), way.mid), ("", (0.0, 60.0)));
    }

    #[test]
    fn bubbles_on_the_same_spot_have_no_link() {
        assert_eq!(way(at(5.0, 5.0), at(5.0, 5.0)), None);
    }
}
