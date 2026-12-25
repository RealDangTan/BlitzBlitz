//! Từ NotePreview.dc.html của bản vẽ.
use crate::prelude::*;

#[component]
pub fn NotePreview(
    #[prop(into)] text: Signal<String>,
    #[prop(into, default = "var(--sky)".into())] bg: Signal<String>,
    #[prop(into, default = 6.into())] lines: Signal<usize>,
) -> impl IntoView {
    let rows = calc(move || preview(&text.get(), lines.get()));
    view! {
        <div>
            <div style=css!("padding: 16px 16px 18px; background: {}; display: flex; flex-direction: column; gap: 8px; font-size: 14px; line-height: 1.45; font-weight: 700; color: var(--ink-2)", bg)>
                <Each list=rows key=|i, _| i let:r>
                    <div>
                        <Show when=yes!(r.head)>
                            <div style="font-size: 19px; color: var(--ink); font-family: 'Baloo 2', Nunito, sans-serif; font-weight: 800; line-height: 1.15">
                                <span>{txt!(r.text)}</span>
                            </div>
                        </Show>
                        <Show when=yes!(r.bold)>
                            <div style="font-weight: 800; color: var(--ink)">
                                <span>{txt!(r.text)}</span>
                            </div>
                        </Show>
                        <Show when=yes!(r.para)>
                            <div>
                                <span>{txt!(r.text)}</span>
                            </div>
                        </Show>
                        <Show when=yes!(r.list)>
                            <ul style="margin: 0; padding-left: 18px; display: flex; flex-direction: column; gap: 4px">
                                <Each list=sig!(r.items) key=|i, _| i let:x>
                                    <li>
                                        <span>{txt!(x)}</span>
                                    </li>
                                </Each>
                            </ul>
                        </Show>
                    </div>
                </Each>
            </div>
        </div>
    }
}

#[derive(Clone, Default, Debug, PartialEq)]
struct Row {
    head: bool,
    bold: bool,
    para: bool,
    list: bool,
    text: String,
    items: Vec<String>,
}

/// Mấy dòng đầu của một file Markdown, bỏ ảnh và dấu định dạng, dừng trước tiêu đề thứ hai.
fn preview(text: &str, lines: usize) -> Vec<Row> {
    let plain = |s: &str| s.chars().filter(|c| !matches!(c, '*' | '`')).collect::<String>();
    let mut rows: Vec<Row> = vec![];
    for line in text.lines().filter(|l| !l.trim().is_empty() && !l.starts_with("![") && !l.starts_with("[[")).take(lines) {
        if let Some(head) = heading(line) {
            if !rows.is_empty() {
                break;
            }
            rows.push(Row { head: true, text: head.into(), ..Row::default() });
        } else if let Some(item) = bullet(line) {
            match rows.last_mut().filter(|r| r.list) {
                Some(last) => last.items.push(plain(item)),
                None => rows.push(Row { list: true, items: vec![plain(item)], ..Row::default() }),
            }
        } else {
            let bold = line.trim().strip_prefix("**").and_then(|l| l.strip_suffix("**")).is_some_and(|l| !l.is_empty() && !l.contains('*'));
            rows.push(Row { bold, para: !bold, text: plain(line), ..Row::default() });
        }
    }
    rows
}

fn heading(line: &str) -> Option<&str> {
    let rest = line.trim_start_matches('#');
    (rest.len() < line.len() && rest.starts_with(char::is_whitespace)).then(|| rest.trim_start())
}

/// Chữ sau `-`, `*` hay `1.`, bỏ cả ô `[ ]` của việc cần làm.
fn bullet(line: &str) -> Option<&str> {
    let line = line.trim_start();
    let digits = line.trim_start_matches(|c: char| c.is_ascii_digit());
    let rest = match line.strip_prefix(['-', '*']) {
        Some(rest) => rest,
        None if digits.len() < line.len() => digits.strip_prefix('.')?,
        None => return None,
    };
    let text = rest.strip_prefix(char::is_whitespace)?.trim_start();
    let boxed = text.strip_prefix('[').and_then(|t| {
        let mut chars = t.chars();
        chars.next()?;
        chars.as_str().strip_prefix(']')?.strip_prefix(char::is_whitespace)
    });
    Some(boxed.map_or(text, str::trim_start))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preview_stops_before_the_second_heading() {
        let rows = preview("# Một\n- [ ] a **b**\n2. c\n\n![](x.png)\n**Đậm**\nthường\n# Hai\nhết", 9);
        assert_eq!(rows.iter().map(|r| r.text.as_str()).collect::<Vec<_>>(), ["Một", "", "Đậm", "thường"]);
        assert_eq!(rows[1].items, ["a b", "c"]);
        assert!(rows[2].bold && rows[3].para);
    }
}
