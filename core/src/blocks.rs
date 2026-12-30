//! Main của Profile: có những khối nào, đứng ở đâu, trông ra sao, và kết quả nào được hiện ở đó.
//!
//! Khối người dùng viết là bản ghi [`Block`]. Khối app tự điền thì luôn có sẵn, và chỉ thành bản ghi khi người dùng dời,
//! đổi độ rộng hay cất nó.

use crate::data::Data;
use crate::fmt::fold;
use crate::habits;
use crate::model::*;
use crate::rules::RESULTS_ON_MAIN;
use crate::t;
use crate::time::Day;
use crate::vi;
use std::cmp::Reverse;

pub const LEVEL: &str = "level";
/// Khối "Thành tích", chỉ có mặt khi đã đạt ít nhất một cái.
pub const WINS: &str = "wins";
pub const RESULTS: &str = "results";
pub const PROJECTS: &str = "projects";
/// Khối "Sở thích" có sẵn: nơi ở của mọi [`Hobby`] chưa nằm trong khối nào.
pub const HOBBIES: &str = "hobbies";

/// Một đề mục quen: chưa ai xếp thì nó đứng ở đâu, rộng mấy cột, icon và màu gì.
struct Known {
    /// Có khi đây là khối có sẵn.
    id: &'static str,
    title: &'static str,
    /// Tên đã bỏ dấu, tiếng Việt và tiếng Anh, để nhận ra khối người dùng tự đặt tên.
    names: [&'static str; 2],
    icon: &'static str,
    hue: Hue,
    span: u8,
}

const fn known(names: [&'static str; 2], icon: &'static str, hue: Hue, span: u8) -> Known {
    Known { id: "", title: "", names, icon, hue, span }
}

/// Theo đúng thứ tự mặc định trên trang.
const KNOWN: [Known; 12] = [
    known(["gioi thieu", "about"], "user-round", Hue::Coral, 2),
    Known { id: LEVEL, title: "Level", names: ["", ""], icon: "star", hue: Hue::Yellow, span: 1 },
    known(["kinh nghiem", "experience"], "briefcase", Hue::Sky, 2),
    known(["ky nang", "skills"], "wrench", Hue::Grape, 1),
    Known { id: WINS, title: vi!("Thành tích"), names: ["", ""], icon: "trophy", hue: Hue::Yellow, span: 1 },
    Known { id: RESULTS, title: vi!("Kết quả nổi bật"), names: ["", ""], icon: "sparkles", hue: Hue::Coral, span: 2 },
    known(["hoc van", "education"], "graduation-cap", Hue::Pink, 1),
    Known { id: HOBBIES, title: vi!("Sở thích"), names: ["so thich", "hobbies"], icon: "heart", hue: Hue::Pink, span: 1 },
    known(["ngon ngu", "languages"], "languages", Hue::Mint, 1),
    known(["chung chi", "certificates"], "award", Hue::Mint, 1),
    Known { id: PROJECTS, title: "Project", names: ["", ""], icon: "folder", hue: Hue::Sky, span: 3 },
    known(["lien ket", "links"], "link", Hue::Sky, 1),
];

/// Đề mục lạ thì lấy màu lần lượt, theo thứ tự được viết ra.
const HUES: [Hue; 5] = [Hue::Sky, Hue::Grape, Hue::Mint, Hue::Pink, Hue::Coral];

fn rank(b: &Block) -> usize {
    let by_id = KNOWN.iter().position(|k| k.id == b.id && !k.id.is_empty());
    let name = fold(b.title.trim());
    let by_name = || KNOWN.iter().position(|k| !name.is_empty() && k.names.contains(&name.as_str()));
    by_id.or_else(by_name).unwrap_or(KNOWN.len())
}

/// Tên một khối. Khối có sẵn mà người dùng chưa đặt tên thì có tên riêng của nó.
pub fn title(b: &Block) -> String {
    match KNOWN.get(rank(b)) {
        Some(k) if b.title.is_empty() => t!(k.title).into(),
        _ => b.title.clone(),
    }
}

/// Icon và màu của một khối mới mang tên này.
pub fn look(title: &str) -> (&'static str, Hue) {
    KNOWN.get(rank(&Block { title: title.into(), ..Block::default() })).map_or(("text-align-start", HUES[0]), |k| (k.icon, k.hue))
}

/// Khối này do app tự điền, nên không sửa hay xóa được, chỉ dời và cất.
pub fn is_auto(id: &str) -> bool {
    [LEVEL, WINS, RESULTS, PROJECTS].contains(&id)
}

/// Một khối kèm dáng của nó, sẵn để vẽ.
#[derive(Clone, Debug, PartialEq)]
pub struct Slot {
    pub block: Block,
    pub title: String,
    pub icon: &'static str,
    pub hue: Hue,
    pub span: u8,
}

/// Mọi khối trên Main theo đúng thứ tự, kể cả khối đang cất.
pub fn slots(data: &Data) -> Vec<Slot> {
    let mut all: Vec<Block> = data.blocks.values().filter(|b| b.trashed.is_none()).cloned().collect();
    all.sort_by(|a, b| (a.created, &a.id).cmp(&(b.created, &b.id)));
    let loose = data.hobbies.values().any(|h| home(data, h) == HOBBIES);
    let won = !data.wins.is_empty();
    all.retain(|b| b.id != WINS || won);
    for id in [LEVEL, RESULTS, PROJECTS].into_iter().chain(won.then_some(WINS)).chain(loose.then_some(HOBBIES)) {
        if !data.blocks.contains_key(id) {
            all.push(built_in(id));
        }
    }
    let mut strange = 0;
    let mut out: Vec<(usize, Slot)> = all
        .into_iter()
        .map(|block| {
            let rank = rank(&block);
            let (icon, hue, span) = KNOWN.get(rank).map_or_else(
                || {
                    strange += 1;
                    ("text-align-start", HUES[(strange - 1) % HUES.len()], 1)
                },
                |k| (k.icon, k.hue, k.span),
            );
            let span = block.span.unwrap_or(span).clamp(1, 3);
            (rank, Slot { title: title(&block), icon, hue, span, block })
        })
        .collect();
    // Khối chưa có chỗ đứng riêng thì sau những khối đã xếp. Sắp ổn định nên khối viết trước vẫn đứng trước.
    out.sort_by(|(a, x), (b, y)| {
        let key = |rank: usize, s: &Slot| (s.block.order.is_none(), s.block.order.unwrap_or(rank as f64));
        let (a, b) = (key(*a, x), key(*b, y));
        a.0.cmp(&b.0).then(a.1.total_cmp(&b.1))
    });
    out.into_iter().map(|(_, s)| s).collect()
}

fn built_in(id: &str) -> Block {
    let kind = if id == HOBBIES { BlockKind::Tiles } else { BlockKind::Text };
    Block { id: id.into(), kind, ..Block::default() }
}

/// Bản ghi của một khối, hoặc khối có sẵn khi nó chưa có bản ghi.
pub fn find(data: &Data, id: &str) -> Option<Block> {
    let ready = is_auto(id) || id == HOBBIES;
    data.blocks.get(id).cloned().or_else(|| ready.then(|| built_in(id)))
}

/// Khối mà sở thích này nằm trong. Khối đó không có trên máy này thì nó về khối "Sở thích" có sẵn.
fn home<'a>(data: &Data, h: &'a Hobby) -> &'a str {
    h.block.as_deref().filter(|b| data.blocks.contains_key(*b)).unwrap_or(HOBBIES)
}

/// Các ô của một khối ô nhỏ.
pub fn hobbies_in<'a>(data: &'a Data, block: &str) -> Vec<&'a Hobby> {
    let mut all: Vec<&Hobby> = data.hobbies.values().filter(|h| home(data, h) == block).collect();
    all.sort_by(|a, b| a.order.total_cmp(&b.order));
    all
}

/// Những ô mất theo khi xóa hẳn khối này. Ô thêm từ máy khác sau lúc khối vào Thùng rác thì được giữ lại.
pub fn gone_with<'a>(data: &'a Data, block: &str) -> Vec<&'a Hobby> {
    let at = data.blocks.get(block).and_then(|b| b.trashed);
    hobbies_in(data, block).into_iter().filter(|h| h.created <= at).collect()
}

/// Các thẻ của một dòng trong khối [`BlockKind::Chips`], cách nhau bằng dấu phẩy. Dấu phẩy trong ngoặc là chữ của thẻ, nên
/// "Figma (icon, ảnh), Notion" là hai thẻ. Ngoặc mở mà không đóng thì là chữ thường, để phần sau vẫn tách được.
pub fn chips(text: &str) -> Vec<&str> {
    let mut open: Vec<(char, usize)> = vec![];
    let mut commas: Vec<usize> = vec![];
    for (at, c) in text.char_indices() {
        match c {
            ',' => commas.push(at),
            '(' | '（' => open.push((')', at)),
            '[' => open.push((']', at)),
            '{' => open.push(('}', at)),
            ')' | '）' | ']' | '}' => {
                let shut = if c == '）' { ')' } else { c };
                // Một cặp vừa khép lại: những dấu phẩy nằm trong nó không tách thẻ nữa.
                if let Some(i) = open.iter().rposition(|(want, _)| *want == shut) {
                    let from = open[i].1;
                    open.truncate(i);
                    commas.retain(|comma| *comma < from);
                }
            }
            _ => {}
        }
    }
    let starts = std::iter::once(0).chain(commas.iter().map(|comma| comma + 1));
    let ends = commas.iter().copied().chain(std::iter::once(text.len()));
    starts.zip(ends).map(|(from, to)| text[from..to].trim()).filter(|chip| !chip.is_empty()).collect()
}

/// Icon và màu của một ô mới, đoán từ tên. Tên lạ thì là ngôi sao, màu đổi lần lượt.
pub fn hobby_look(name: &str, i: usize) -> (String, Hue) {
    let (icon, hue) = match fold(name.trim()).as_str() {
        "chup anh" | "photography" => ("camera", Hue::Coral),
        "ve tay" | "ve" | "drawing" => ("brush", Hue::Grape),
        "trong cay" | "gardening" => ("leaf", Hue::Mint),
        "di bo" | "walking" => ("footprints", Hue::Sky),
        "doc sach" | "reading" => ("book-open", Hue::Pink),
        _ => ("star", [Hue::Coral, Hue::Grape, Hue::Mint, Hue::Sky, Hue::Pink, Hue::Yellow][i % 6]),
    };
    (icon.into(), hue)
}

/// Habit mà một sở thích đang nối tới, và số ngày đã làm trong tháng này. Habit đã xóa thì coi như chưa nối.
pub fn tie<'a>(data: &'a Data, h: &Hobby, today: Day) -> Option<(&'a Habit, u32)> {
    let habit = data.habits.get(h.habit.as_deref()?).filter(|h| h.trashed.is_none())?;
    Some((habit, habits::days_this_month(data, habit, today)))
}

/// Mọi Result, mới nhất trước.
pub fn results(data: &Data) -> Vec<&Outcome> {
    let mut all: Vec<&Outcome> = data.outcomes.values().filter(|o| o.trashed.is_none()).collect();
    all.sort_by_key(|o| Reverse((o.day, o.created)));
    all
}

/// Những Result đứng trên Main: cái người dùng đã chọn trước, còn chỗ thì thêm cái mới nhất mà họ chưa nói gì.
pub fn on_main(data: &Data) -> Vec<&Outcome> {
    let all = results(data);
    let picked = all.iter().filter(|o| o.main == Some(true)).take(RESULTS_ON_MAIN);
    let room = RESULTS_ON_MAIN - picked.clone().count();
    let fresh = all.iter().filter(|o| o.main.is_none()).take(room);
    let mut out: Vec<&Outcome> = picked.chain(fresh).copied().collect();
    out.sort_by_key(|o| Reverse((o.day, o.created)));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_comma_inside_brackets_belongs_to_its_chip() {
        let figma = "Figma (interactive UI prototypes, UX brainstorming), Obsidian/Notion";
        assert_eq!(chips(figma), ["Figma (interactive UI prototypes, UX brainstorming)", "Obsidian/Notion"]);
        assert_eq!(chips("Agentic CLI (Claude Code, Cursor, ...)"), ["Agentic CLI (Claude Code, Cursor, ...)"]);
        assert_eq!(chips("Web [HTML, CSS], App {Swift, Kotlin}, Vẽ"), ["Web [HTML, CSS]", "App {Swift, Kotlin}", "Vẽ"]);
        assert_eq!(chips("Thiết kế（Figma, Sketch）, Ảnh"), ["Thiết kế（Figma, Sketch）", "Ảnh"]);
        assert_eq!(chips("Rust (web (Leptos, Yew), game [Bevy, wgpu]), Go"), ["Rust (web (Leptos, Yew), game [Bevy, wgpu])", "Go"]);
    }

    #[test]
    fn a_bracket_with_no_partner_is_just_a_letter() {
        assert_eq!(chips("Figma (icon, Notion, Excel"), ["Figma (icon", "Notion", "Excel"]);
        assert_eq!(chips("Figma (icon, web (HTML, CSS), Excel"), ["Figma (icon", "web (HTML, CSS)", "Excel"]);
        assert_eq!(chips("a) Figma, b) Notion"), ["a) Figma", "b) Notion"]);
    }

    #[test]
    fn plain_chips_split_as_before() {
        assert_eq!(chips(" Figma ,Icon,, Minh họa, "), ["Figma", "Icon", "Minh họa"]);
        assert!(chips("  ").is_empty() && chips(" , ,").is_empty());
    }
}
