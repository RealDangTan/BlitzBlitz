//! MYSELF.md: một file Markdown viết về mình, để đưa cả trang Main vào một lần, hoặc xuất ra một file mới.
//!
//! Khung chung cho cả hai chiều:
//!
//! ```text
//! # Tên của bạn
//! Một câu giới thiệu
//! - Email: ban@example.com
//! ## Kinh nghiệm
//! ### Product Designer, Quán Gió
//! 6/2026 tới nay
//! - Vẽ lại luồng giữ chỗ
//! ```
//!
//! Mỗi `##` là một khối, và cách viết bên trong quyết định khối trông thế nào. File gốc của người dùng chỉ được đọc.

use crate::act::{Action, MainEdit, Tile};
use crate::blocks::{self, RESULTS};
use crate::data::Data;
use crate::fmt::fold;
use crate::model::*;

/// Một trang đọc được từ file.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Page {
    pub name: String,
    pub intro: String,
    pub links: Vec<Pair>,
    pub parts: Vec<Part>,
}

/// Một khối đọc được từ file.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Part {
    pub title: String,
    pub kind: BlockKind,
    pub text: String,
    pub stops: Vec<Stop>,
    pub pairs: Vec<Pair>,
    /// Tên các ô, khi đây là khối ô nhỏ.
    pub tiles: Vec<String>,
}

/// Dòng ngay dưới một mốc mà không dài hơn chừng này thì là thời gian, dài hơn thì là chữ.
const WHEN_MOST: usize = 40;

/// Một dòng của khối, chưa biết khối đó là kiểu gì. `bullet` là dòng có gạch đầu dòng.
struct Row {
    text: String,
    bullet: bool,
}

/// Đọc một file viết theo khung. Chỗ nào lạ thì thành chữ, không bỏ đi dòng nào có nội dung.
pub fn read(md: &str) -> Page {
    let mut page = Page::default();
    let mut parts: Vec<(String, Vec<Row>, Vec<Stop>)> = vec![];
    for raw in md.trim_start_matches('\u{feff}').lines() {
        let line = raw.trim();
        let rule = line.len() >= 3 && line.chars().all(|c| "-*_=".contains(c));
        if line.is_empty() || rule || line.starts_with("```") {
            continue;
        }
        let depth = line.chars().take_while(|c| *c == '#').count();
        let words = line.trim_start_matches('#').trim();
        // "#nhãn" viết liền không phải đề mục.
        let heading = depth > 0 && (words.is_empty() || line[depth..].starts_with(char::is_whitespace));
        // Mốc không tên vẫn là một mốc, còn khối không tên thì chữ bên dưới thuộc về khối trước.
        if heading && words.is_empty() && depth != 3 {
            continue;
        }
        match depth {
            1 if heading && page.name.is_empty() && parts.is_empty() => page.name = plain(words),
            1 | 2 if heading => parts.push((plain(words), vec![], vec![])),
            3 if heading && !parts.is_empty() => {
                let (title, place) = words.split_once(',').unwrap_or((words, ""));
                let stop = Stop { title: plain(title), place: plain(place), ..Stop::default() };
                parts.last_mut().expect("vừa xem là có").2.push(stop);
            }
            _ => {
                let row = row(if heading { words } else { line });
                match parts.last_mut() {
                    None if row.bullet => page.links.push(pair(&row.text)),
                    None => push(&mut page.intro, &row.text, " "),
                    Some((_, _, stops)) if !stops.is_empty() => {
                        let stop = stops.last_mut().expect("vừa xem là có");
                        let short = row.text.chars().count() <= WHEN_MOST;
                        if short && !row.bullet && stop.when.is_empty() && stop.text.is_empty() {
                            stop.when = row.text;
                        } else {
                            push(&mut stop.text, &row.text, "\n");
                        }
                    }
                    Some((_, rows, _)) => rows.push(row),
                }
            }
        }
    }
    // Khối kết quả là của app: có trong file xuất ra nhưng không nhận ngược lại.
    let own = blocks::title(&Block { id: RESULTS.into(), ..Block::default() });
    let ours = ["ket qua noi bat".to_owned(), fold(&own)];
    let named = parts.into_iter().filter(|(title, ..)| !ours.contains(&fold(title)));
    page.parts = named.map(|(title, rows, stops)| part(title, rows, stops)).collect();
    page
}

/// Nối hai bản viết theo khung, khi một file dài được xếp lại từng đoạn. Mục trùng tên thì gộp làm một. Chữ đứng trước đề
/// mục đầu tiên của `more` là phần còn dở của mục trước đó, nên không mất chữ nào.
pub fn join(md: &str, more: &str) -> String {
    let mut name: Option<(&str, String)> = None;
    let mut head: Vec<&str> = vec![];
    let mut parts: Vec<(String, Vec<&str>)> = vec![];
    let mut at: Option<usize> = None;
    for piece in [md, more] {
        let mut opening = true;
        for line in piece.lines() {
            let raw = line.trim().trim_start_matches('\u{feff}');
            let words = raw.trim_start_matches('#');
            let depth = raw.len() - words.len();
            if !matches!(depth, 1 | 2) || !words.starts_with(char::is_whitespace) {
                match at {
                    Some(i) => parts[i].1.push(line),
                    None => head.push(line),
                }
                continue;
            }
            let key = fold(&plain(words));
            if depth == 1 && opening {
                match &name {
                    None => {
                        name = Some((line, key));
                        continue;
                    }
                    // AI viết lại tên ở đầu đoạn sau.
                    Some((_, had)) if *had == key => continue,
                    Some(_) => {}
                }
            }
            opening = false;
            at = parts.iter().position(|(had, _)| *had == key).or_else(|| {
                parts.push((key, vec![line]));
                Some(parts.len() - 1)
            });
        }
    }
    let all = name.into_iter().map(|(line, _)| line).chain(head).chain(parts.into_iter().flat_map(|(_, lines)| lines));
    all.collect::<Vec<_>>().join("\n")
}

/// Hình của khối đoán từ cách viết.
fn part(title: String, rows: Vec<Row>, mut stops: Vec<Stop>) -> Part {
    let text = rows.iter().map(|r| r.text.as_str()).collect::<Vec<_>>().join("\n");
    let mut out = Part { title, ..Part::default() };
    if !stops.is_empty() {
        // Lời dẫn trước mốc đầu tiên thành một mốc không tên, để không mất chữ nào.
        if !text.is_empty() {
            stops.insert(0, Stop { text, ..Stop::default() });
        }
        return Part { kind: BlockKind::Stops, stops, ..out };
    }
    let listed = !rows.is_empty() && rows.iter().all(|r| r.bullet);
    if listed && rows.iter().all(|r| split(&r.text).is_some()) {
        out.pairs = rows.iter().map(|r| pair(&r.text)).collect();
        out.kind = if out.pairs.iter().any(|p| blocks::chips(&p.text).len() > 1) { BlockKind::Chips } else { BlockKind::Pairs };
    } else if listed && rows.iter().all(|r| r.text.split_whitespace().count() <= 3) {
        out.kind = BlockKind::Tiles;
        out.tiles = rows.iter().map(|r| plain(&r.text)).collect();
    } else {
        out.text = text;
    }
    out
}

fn row(line: &str) -> Row {
    let bullet = ["- ", "* ", "+ ", "• "].iter().find_map(|mark| line.strip_prefix(mark));
    let numbered = || line.split_once(['.', ')']).filter(|(n, rest)| n.parse::<u8>().is_ok() && rest.starts_with(' ')).map(|(_, rest)| rest);
    let found = bullet.or_else(numbered);
    Row { text: found.unwrap_or(line).trim().to_owned(), bullet: found.is_some() }
}

fn push(to: &mut String, more: &str, between: &str) {
    if !to.is_empty() {
        to.push_str(between);
    }
    to.push_str(more);
}

/// Bỏ dấu in đậm, cho những chỗ chỉ hiện chữ thường.
fn plain(s: &str) -> String {
    s.trim().trim_matches('*').trim().to_owned()
}

/// "Email: ban@example.com". Dấu hai chấm của một địa chỉ web không tính.
fn split(row: &str) -> Option<(&str, &str)> {
    row.split_once(':').filter(|(_, rest)| !rest.starts_with("//"))
}

fn pair(row: &str) -> Pair {
    let (name, text) = split(row).unwrap_or((row, ""));
    Pair { name: plain(name), text: text.trim().trim_start_matches("**").trim().to_owned() }
}

/// Sẽ có gì đổi khi đưa trang này vào.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Preview {
    /// Từng khối, và nó có thay một khối đang có không.
    pub parts: Vec<(Part, bool)>,
    /// Tên các khối đang có mà file không nhắc tới, chúng được giữ nguyên.
    pub kept: Vec<String>,
}

pub fn preview(data: &Data, page: &Page) -> Preview {
    let mine = mine(data);
    let old = |p: &Part| mine.iter().any(|s| fold(&s.title) == fold(&p.title));
    let named = |s: &&blocks::Slot| page.parts.iter().any(|p| fold(&p.title) == fold(&s.title));
    Preview {
        parts: page.parts.iter().map(|p| (p.clone(), old(p))).collect(),
        kept: mine.iter().filter(|s| !named(s)).map(|s| s.title.clone()).collect(),
    }
}

fn mine(data: &Data) -> Vec<blocks::Slot> {
    blocks::slots(data).into_iter().filter(|s| !blocks::is_auto(&s.block.id)).collect()
}

/// Đưa cả trang vào Main, một lần hoàn tác là về như cũ. Khối trùng tên thì thay, khối khác giữ nguyên, khối mới xếp sau.
/// Tên, câu giới thiệu và dòng liên hệ chỉ đổi khi file có viết.
pub fn take(data: &Data, page: &Page) -> Action {
    let mine = mine(data);
    let mut out = vec![];
    if !page.name.is_empty() || !page.intro.is_empty() {
        let me = data.me();
        let pick = |new: &str, old: String| if new.is_empty() { old } else { new.to_owned() };
        let me = Me { name: pick(&page.name, me.name.clone()), intro: pick(&page.intro, me.intro.clone()), ..me };
        out.push(Action::Save(vec![me.into()]));
    }
    if !page.links.is_empty() {
        out.push(Action::Save(vec![Front { links: page.links.clone(), ..data.front() }.into()]));
    }
    for (i, p) in page.parts.iter().enumerate() {
        // File viết hai khối trùng tên thì chỉ khối đầu thay khối đang có, khối sau thành khối mới.
        let first = !page.parts[..i].iter().any(|x| fold(&x.title) == fold(&p.title));
        let old = mine.iter().find(|s| first && fold(&s.title) == fold(&p.title)).map(|s| &s.block);
        let base = old.cloned().unwrap_or_default();
        // "Tên: chữ" đọc ra thành thẻ hay hai cột đều được, nên khối cũ đang là kiểu nào thì giữ kiểu đó.
        let paired = |k: BlockKind| matches!(k, BlockKind::Chips | BlockKind::Pairs);
        let kind = if old.is_some() && paired(base.kind) && paired(p.kind) { base.kind } else { p.kind };
        let had = old.map(|b| blocks::hobbies_in(data, &b.id)).unwrap_or_default();
        let tile = |name: &String| {
            let old = had.iter().find(|h| fold(&h.name) == fold(name));
            Tile { hobby: old.map(|h| h.id.clone()), name: name.clone(), habit: old.and_then(|h| h.habit.clone()) }
        };
        let tiles = p.tiles.iter().map(tile).collect();
        let (title, text, stops, pairs) = (p.title.clone(), p.text.clone(), p.stops.clone(), p.pairs.clone());
        out.push(Action::Main(MainEdit::Write { block: Block { title, kind, text, stops, pairs, hidden: false, ..base }, tiles }));
    }
    Action::Many(out)
}

/// Những khối có thể xuất ra file, theo thứ tự trên trang. Kết quả nổi bật chỉ có mặt khi có cái bật "Đưa vào CV".
pub fn exports(data: &Data) -> Vec<blocks::Slot> {
    let any = !for_cv(data).is_empty();
    blocks::slots(data).into_iter().filter(|s| !blocks::is_auto(&s.block.id) || (any && s.block.id == RESULTS)).collect()
}

fn for_cv(data: &Data) -> Vec<&Outcome> {
    blocks::results(data).into_iter().filter(|o| o.cv && !o.text.trim().is_empty()).collect()
}

/// Viết trang thành Markdown theo đúng khung mà [`read`] đọc được. `ids` là những khối được chọn.
pub fn write(data: &Data, ids: &[Id]) -> String {
    let (me, front) = (data.me(), data.front());
    let mut out = vec![format!("# {}", me.name)];
    out.extend(Some(me.intro).filter(|t| !t.is_empty()));
    out.extend(front.links.iter().map(line));
    for s in exports(data).iter().filter(|s| ids.contains(&s.block.id)) {
        out.extend([String::new(), format!("## {}", s.title)]);
        let b = &s.block;
        if b.id == RESULTS {
            out.extend(for_cv(data).into_iter().map(|o| format!("- {}", o.text.trim())));
            continue;
        }
        match b.kind {
            BlockKind::Text => out.extend(b.text.lines().map(Into::into)),
            BlockKind::Chips | BlockKind::Pairs => out.extend(b.pairs.iter().map(line)),
            BlockKind::Tiles => out.extend(blocks::hobbies_in(data, &b.id).into_iter().map(|h| format!("- {}", h.name))),
            BlockKind::Stops => {
                for x in &b.stops {
                    let head = if x.place.is_empty() { x.title.clone() } else { format!("{}, {}", x.title, x.place) };
                    out.push(format!("### {head}").trim_end().into());
                    out.extend(Some(x.when.clone()).filter(|t| !t.is_empty()));
                    out.extend(x.text.lines().map(|l| format!("- {l}")));
                }
            }
        }
    }
    out.join("\n") + "\n"
}

fn line(p: &Pair) -> String {
    match (p.name.is_empty(), p.text.is_empty()) {
        (true, _) => format!("- {}", p.text),
        (_, true) => format!("- {}", p.name),
        _ => format!("- {}: {}", p.name, p.text),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "\u{feff}# Tên của bạn\r\nVẽ giao diện app\r\n- Email: ban@example.com\r\n- https://example.com\r\n\r\n\
## Giới thiệu\r\nMình vẽ giao diện.\r\nĐang học **Rust**.\r\n\
## Kinh nghiệm\r\n### Product Designer, Quán Gió\r\n6/2026 tới nay\r\n- Vẽ lại luồng giữ chỗ\r\n- Làm bản bấm thử\r\n### Thực tập, Company A\r\n\
## Kỹ năng\r\n- **Design**: Figma, Icon\r\n- Code: Rust\r\n\
## Ngôn ngữ\r\n- Tiếng Việt: tiếng mẹ đẻ\r\n\
## Sở thích\r\n1. Chụp ảnh\r\n2. Trồng cây\r\n\
## Kết quả nổi bật\r\n- Của app\r\n\
## Giải thưởng\r\n- Giải nhì một cuộc thi thiết kế của trường\r\n";

    #[test]
    fn the_way_a_section_is_written_picks_the_shape_of_its_block() {
        let page = read(SAMPLE);
        assert_eq!((page.name.as_str(), page.intro.as_str()), ("Tên của bạn", "Vẽ giao diện app"));
        assert_eq!(page.links[0], Pair { name: "Email".into(), text: "ban@example.com".into() });
        assert_eq!(page.links[1], Pair { name: "https://example.com".into(), text: String::new() });
        let kinds: Vec<_> = page.parts.iter().map(|p| (p.title.as_str(), p.kind)).collect();
        use BlockKind::*;
        let want = [("Giới thiệu", Text), ("Kinh nghiệm", Stops), ("Kỹ năng", Chips), ("Ngôn ngữ", Pairs), ("Sở thích", Tiles), ("Giải thưởng", Text)];
        assert_eq!(kinds, want);
        let work = &page.parts[1].stops;
        assert_eq!((work[0].title.as_str(), work[0].place.as_str(), work[0].when.as_str()), ("Product Designer", "Quán Gió", "6/2026 tới nay"));
        assert_eq!((work[0].text.as_str(), work[1].when.as_str()), ("Vẽ lại luồng giữ chỗ\nLàm bản bấm thử", ""));
        assert_eq!(page.parts[2].pairs[0].name, "Design");
        assert_eq!(page.parts[4].tiles, ["Chụp ảnh", "Trồng cây"]);
    }

    #[test]
    fn a_file_in_another_shape_never_loses_words() {
        let page = read("# An\n# Việc đã làm\nLời dẫn\n### Kỹ sư\n- ý một\n#### Đề mục sâu\n---\n## \n## Lẫn lộn\nmột câu\n- một ý\n#nhãn");
        assert_eq!((page.name.as_str(), page.parts.len()), ("An", 2));
        let stops = &page.parts[0].stops;
        assert_eq!((stops[0].text.as_str(), stops[1].title.as_str()), ("Lời dẫn", "Kỹ sư"));
        assert_eq!(stops[1].text, "ý một\nĐề mục sâu");
        assert_eq!(page.parts[1].text, "một câu\nmột ý\n#nhãn");
        assert!(read("chỉ có chữ").parts.is_empty());
    }

    #[test]
    fn pieces_of_a_long_file_join_by_section() {
        let first = "# An\n## Kinh nghiệm\n### Thợ gốm, Xưởng Nhỏ\n2024\n- Nặn bình";
        let more = "# An\n- Nung lò\n## Sở thích\n- Gốm\n## kinh nghiệm\n- Tráng men";
        let page = read(&join(first, more));
        assert_eq!((page.name.as_str(), page.parts.len()), ("An", 2));
        assert_eq!(page.parts[0].stops[0].text, "Nặn bình\nNung lò\nTráng men");
        assert_eq!(page.parts[1].tiles, ["Gốm"]);
    }
}
