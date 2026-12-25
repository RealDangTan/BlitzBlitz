//! Đọc Linked folder và ghi chú trong đó, rồi ra hình của từng file. File gốc chỉ được đọc, không bao giờ bị sửa.

use crate::prelude::*;
use blitz_core::wire::{FileKind, Oops, Tree};
use std::collections::BTreeMap;
use std::sync::Arc;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;

/// Bao nhiêu chữ đầu là đủ cho một thẻ.
const PREVIEW: usize = 1200;
/// Đọc xong chừng này ghi chú thì hiện ra một lượt, để lưới không giật theo từng file.
const NOTES: usize = 24;
/// Nền của thẻ ghi chú. Mỗi file luôn giữ một màu.
const TINTS: [&str; 6] = ["", "var(--sky)", "var(--sun)", "var(--leaf)", "var(--rose)", "var(--pinky)"];

impl State {
    /// Đọc mọi Linked folder, và đọc lại khi đường dẫn đổi hoặc có file mới. Gọi một lần khi màn được vẽ.
    pub(crate) fn keep_trees(self) {
        Effect::new(move |_| {
            let (paths, revs) = (self.app.paths.get(), self.app.folder_rev.get());
            let mut live: Vec<Id> = self.app.with(|d| d.live_projects().into_iter().map(|p| p.id.clone()).collect());
            let here = self.place.with_untracked(|p| p.project.clone());
            live.sort_by_key(|id| *id != here);
            for id in live {
                let Some(path) = paths.get(&id) else {
                    if self.trees.with_untracked(|t| t.contains_key(&id)) {
                        self.trees.update(|t| {
                            t.remove(&id);
                        });
                    }
                    continue;
                };
                let now = (path.clone(), revs.get(&id).copied().unwrap_or_default());
                if self.read.with_value(|r| r.get(&id) != Some(&now)) {
                    self.read.update_value(|r| {
                        r.insert(id.clone(), now.clone());
                    });
                    self.read_tree(id, now);
                }
            }
        });
    }

    fn read_tree(self, id: Id, asked: (String, u32)) {
        self.trees.update(|t| {
            t.entry(id.clone()).or_insert(Shelf::Loading);
        });
        spawn_local(async move {
            let got = match api::tree(&id).await {
                Ok(tree) => Shelf::Ready(Arc::new(tree)),
                Err(e) => Shelf::Failed(e.0),
            };
            // Trong lúc đọc, người dùng có thể đã chọn thư mục khác: lần đọc sau mới là lần đúng.
            if self.read.try_with_value(|r| r.get(&id) == Some(&asked)) == Some(true) {
                self.trees.update(|t| {
                    t.insert(id, got);
                });
            }
        });
    }

    /// Đọc lại một thư mục, như sau khi cắm lại ổ rời.
    pub fn read_again(self, id: &str) {
        let Some(path) = self.app.paths.with_untracked(|p| p.get(id).cloned()) else { return };
        let now = (path, self.app.folder_rev.with_untracked(|r| r.get(id).copied()).unwrap_or_default());
        self.read.update_value(|r| {
            r.insert(id.to_owned(), now.clone());
        });
        self.trees.update(|t| {
            t.insert(id.to_owned(), Shelf::Loading);
        });
        let mine = format!("{id}/");
        let failed: Vec<String> = self.texts.with_untracked(|t| t.iter().filter(|(k, n)| k.starts_with(&mine) && !n.trouble.is_empty()).map(|(k, _)| k.clone()).collect());
        self.asked.update_value(|a| a.retain(|k| !failed.contains(k)));
        self.read_tree(id.to_owned(), now);
    }

    /// Đọc chữ của những file ghi chú này, trừ những file đã đọc.
    pub fn read_notes<'a>(self, items: impl Iterator<Item = &'a Item>) {
        let mut want: Vec<Item> = vec![];
        self.asked.update_value(|asked| {
            for i in items.filter(|i| i.kind == FileKind::Text && has_preview(&i.ext)) {
                if asked.insert(note_key(i)) {
                    want.push(i.clone());
                }
            }
        });
        if want.is_empty() {
            return;
        }
        spawn_local(async move {
            for some in want.chunks(NOTES) {
                let mut got: BTreeMap<String, Note> = BTreeMap::new();
                for i in some {
                    // Không đọc được thì thẻ hiện icon như mọi file khác; mở ra mới nói lý do.
                    let note = text_of(i).await.unwrap_or_else(|e| Note { trouble: e.0, ..Note::default() });
                    got.insert(note_key(i), note);
                }
                if self.texts.try_update(|t| t.extend(got)).is_none() {
                    return;
                }
            }
        });
    }

    /// File nằm ngay trong một chỗ.
    pub fn items(self, place: &Place) -> Vec<Item> {
        self.trees.with(|t| self.app.with(|d| items_in(d, t.get(&place.project).and_then(Shelf::tree), place)))
    }

    /// Mọi file của một Project, để đếm và chọn ảnh bìa.
    fn all_items(self, id: &str) -> Vec<Item> {
        let mut top = self.items(&Place::root(id));
        if top.is_empty() {
            top = self.trees.with(|t| t.get(id).and_then(Shelf::tree).map(|t| t.files.iter().take(COVER_FROM).map(|f| Item::disk(id, f)).collect()).unwrap_or_default());
        }
        top
    }

    /// Ba file làm ảnh bìa của một Project hay một thư mục con: ảnh trước, còn thiếu thì lấy file khác.
    pub fn cover_of(self, place: &Place) -> Vec<Look> {
        let all = if place.sub.is_empty() {
            self.all_items(&place.project)
        } else {
            self.trees.with(|t| {
                let files = t.get(&place.project).and_then(Shelf::tree).map(|t| t.files.as_slice()).unwrap_or_default();
                let mine = files.iter().filter(|f| inside(&f.path, &place.sub).is_some());
                mine.take(COVER_FROM).map(|f| Item::disk(&place.project, f)).collect()
            })
        };
        let looks: Vec<(Item, Look)> = all.into_iter().take(COVER_FROM).map(|i| (i.clone(), self.look(&i))).collect();
        let (seen, rest): (Vec<_>, Vec<_>) = looks.into_iter().partition(|(_, l)| l.is_picture());
        let three: Vec<(Item, Look)> = seen.into_iter().chain(rest).take(3).collect();
        self.read_notes(three.iter().map(|(i, _)| i));
        three.into_iter().map(|(_, l)| l).collect()
    }

    /// Vài tấm ảnh trong các Project, để chọn làm ảnh bìa.
    pub fn pictures(self, most: usize) -> Vec<OwnPic> {
        let projects = self.app.with(|d| main_projects(d, &self.app.paths.get()));
        let mut all: Vec<(usize, OwnPic)> = vec![];
        for p in projects {
            let mine = self.all_items(&p.id).into_iter().filter(|i| i.kind == FileKind::Image).filter_map(|i| {
                let src = format!("file:{}/{}", i.project, i.path()?);
                Some(OwnPic { src, look: self.look(&i), title: i.title })
            });
            all.extend(mine.take(most).enumerate());
        }
        // Mỗi Project góp một tấm trước, để không phải cả dãy là ảnh của một nơi.
        all.sort_by_key(|(turn, _)| *turn);
        all.into_iter().take(most).map(|(_, p)| p).collect()
    }

    /// "6 file", hoặc vì sao chưa đếm được.
    pub fn count_note(self, id: &str) -> String {
        // Board và bản sao trong app cũng nằm ở đây, dù không có trong thư mục.
        let copies = self.items(&Place::root(id)).iter().filter(|i| i.path().is_none()).count();
        self.trees.with(|t| match t.get(id) {
            Some(Shelf::Ready(tree)) => t!("{} file", tree.files.len() + copies),
            Some(Shelf::Failed(_)) => t!("Chưa mở được thư mục").into(),
            Some(Shelf::Loading) => t!("Đang đọc").into(),
            None if copies > 0 => t!("{copies} file", copies),
            None => t!("Chưa có thư mục trên máy này").into(),
        })
    }

    /// Hình của một file. Ghi chú chưa đọc xong thì tạm là icon.
    pub fn look(self, i: &Item) -> Look {
        self.texts.with(|t| look_of(i, t.get(&note_key(i)).map(|n| n.text.as_str())))
    }
}

/// Chỉ xem từng này file đầu để chọn ảnh bìa.
const COVER_FROM: usize = 300;

/// Chữ của một file ghi chú đã đọc.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Note {
    pub text: String,
    /// File dài, đây chỉ là phần đầu.
    pub cut: bool,
    /// Vì sao không đọc được. Trống là đọc được.
    pub trouble: String,
}

async fn text_of(i: &Item) -> Result<Note, Oops> {
    if let Some(path) = i.path() {
        let file = api::read_text(&i.project, path).await?;
        return Ok(Note { text: file.text, cut: file.cut, ..Note::default() });
    }
    let lost = |_| Oops(t!("App chưa đọc được bản sao này.").into());
    let reply = JsFuture::from(window().fetch_with_str(&file_url(i))).await.map_err(lost)?;
    let text = JsFuture::from(reply.unchecked_into::<web_sys::Response>().text().map_err(lost)?).await.map_err(lost)?;
    Ok(Note { text: text.as_string().unwrap_or_default(), ..Note::default() })
}

/// Địa chỉ nội dung thật của một file.
pub fn file_url(i: &Item) -> String {
    match &i.from {
        Source::Disk(path) => bridge::url(&format!("file/{}/{path}", i.project)),
        Source::Copy(_, media) => bridge::url(&format!("media/{media}")),
        Source::Board(_) => String::new(),
    }
}

/// File sửa rồi thì có khóa mới, nên chữ cũ không bị dùng lại.
pub fn note_key(i: &Item) -> String {
    format!("{}/{}@{}", i.project, i.key, i.modified)
}

pub fn look_of(i: &Item, text: Option<&str>) -> Look {
    let base = Look { kind: i.ext.clone(), ..Look::default() };
    match &i.from {
        Source::Board(_) if i.face.is_empty() => base,
        Source::Board(_) => Look { kind: base.kind, ..look_at(&i.face) },
        Source::Copy(_, media) => real_look(base, i, bridge::url(&format!("media/{media}")), text),
        Source::Disk(path) => {
            let small = bridge::url(&format!("thumb/{}/{path}", i.project));
            match Look::drawn(&small) {
                Some(drawn) => Look { kind: base.kind, md: head_of(text), ..drawn },
                None => real_look(base, i, small, text),
            }
        }
    }
}

fn real_look(base: Look, i: &Item, src: String, text: Option<&str>) -> Look {
    match i.kind {
        FileKind::Image => Look { src, ..base },
        FileKind::Audio => Look { sound: true, ..base },
        FileKind::Pdf => Look { page: true, ..base },
        FileKind::Text if has_preview(&i.ext) => {
            let n = i.key.bytes().fold(0usize, |a, b| a.wrapping_mul(31).wrapping_add(b as usize));
            Look { md: head_of(text), bg: TINTS[n % TINTS.len()].into(), ..base }
        }
        _ => base,
    }
}

fn head_of(text: Option<&str>) -> String {
    text.unwrap_or_default().chars().take(PREVIEW).collect()
}

/// Hình ở một địa chỉ ảnh của app: `media:<id>`, `file:<project>/<đường dẫn>`, hoặc tên một ảnh vẽ sẵn.
pub fn look_at(src: &str) -> Look {
    if let Some((project, path)) = src.strip_prefix("file:").and_then(|p| p.split_once('/')) {
        let (stem, ext) = split_name(last_of(path));
        let item = Item {
            key: path.to_owned(),
            project: project.to_owned(),
            title: stem.to_owned(),
            kind: kind_of(&ext),
            ext,
            from: Source::Disk(path.to_owned()),
            size: None,
            modified: 0,
            bytes: 0,
            face: String::new(),
        };
        return look_of(&item, None);
    }
    let base = Look { kind: "PNG".into(), ..Look::default() };
    if let Some(id) = src.strip_prefix("media:") {
        return Look { src: bridge::url(&format!("media/{id}")), ..base };
    }
    if src.contains(':') { Look { src: src.to_owned(), ..base } } else { Look { art: src.to_owned(), ..base } }
}

/// Ảnh trong một file ghi chú của Linked folder được ghi theo đường dẫn cạnh file đó. Đổi sang địa chỉ mà app mở được.
pub fn note_with_pics(text: &str, project: &str, path: &str) -> String {
    let dir = dir_of(path);
    let fix = |line: &str| -> Option<String> {
        let at = line.find("![")?;
        let open = at + line[at..].find("](")? + 2;
        let end = open + line[open..].find(')')?;
        let src = line[open..end].trim().trim_start_matches("./");
        let far = src.contains(':') || src.starts_with(['/', '\\', '#']) || !last_of(src).contains('.');
        if far {
            return None;
        }
        let mut parts: Vec<&str> = dir.split('/').filter(|p| !p.is_empty()).collect();
        let src = percent_decode(src);
        for p in src.split(['/', '\\']) {
            match p {
                ".." => {
                    parts.pop()?;
                }
                "." | "" => {}
                p => parts.push(p),
            }
        }
        Some(format!("{}file:{project}/{}{}", &line[..open], parts.join("/"), &line[end..]))
    };
    text.split('\n').map(|l| fix(l).unwrap_or_else(|| l.to_owned())).collect::<Vec<_>>().join("\n")
}

/// Địa chỉ của một link có chữ `label` trong ghi chú.
pub fn link_in(text: &str, label: &str) -> Option<String> {
    let rest = &text[text.find(&format!("[{label}]("))? + label.len() + 3..];
    let href = rest[..rest.find(')')?].trim();
    href.starts_with("http").then(|| href.to_owned())
}

/// `%20` thành dấu cách. Chữ có `%` mà không phải mã thì để nguyên.
fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        let hex = (bytes[i] == b'%').then(|| s.get(i + 1..i + 3)).flatten().and_then(|h| u8::from_str_radix(h, 16).ok());
        match hex {
            Some(b) => {
                out.push(b);
                i += 3;
            }
            None => {
                out.push(bytes[i]);
                i += 1;
            }
        }
    }
    String::from_utf8(out).unwrap_or_else(|_| s.to_owned())
}

/// Cây của một chỗ, để hỏi vài điều mà không chép nó ra.
pub fn with_tree<T>(s: State, id: &str, f: impl FnOnce(&Tree) -> T) -> Option<T> {
    s.trees.with(|t| t.get(id).and_then(Shelf::tree).map(f))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pictures_in_a_note_are_found_next_to_the_note() {
        let fix = |line: &str| note_with_pics(line, "p", "Ghi chép/Tháng 12/a.md");
        assert_eq!(fix("![Bìa](b%20c.png)"), "![Bìa](file:p/Ghi chép/Tháng 12/b c.png)");
        assert_eq!(fix("![](../ảnh/d.jpg)"), "![](file:p/Ghi chép/ảnh/d.jpg)");
        for same in ["![](https://a.b/c.png)", "![](wire)", "![](../../../../ngoài.png)", "không có ảnh", "![hỏng"] {
            assert_eq!(fix(same), same);
        }
    }

    #[test]
    fn a_link_is_found_by_its_label() {
        assert_eq!(link_in("xem [trang mẫu](https://a.b/c) nhé", "trang mẫu").as_deref(), Some("https://a.b/c"));
        assert_eq!(link_in("[a](file.md)", "a"), None);
        assert_eq!(link_in("[a](https://x", "a"), None);
    }
}
