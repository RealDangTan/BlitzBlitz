//! Viết và xếp Main của Profile. Khối nào đứng đâu thì tính ở `blocks.rs`, ở đây chỉ ghi lại điều người dùng đổi.

use super::*;

/// Một việc làm trên Main. Phần đầu trang ([`Front`]) và chữ của Result không có luật gì, nên dùng [`Action::Save`].
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MainEdit {
    /// Ghi một khối, khối mới thì để `id` trống. Khối ô nhỏ thì `tiles` là cả dãy ô: ô nào không còn trong đó thì bỏ.
    Write { block: Block, tiles: Vec<Tile> },
    /// Trang gồm đúng những khối này, theo đúng thứ tự này. Khối nào vắng mặt thì cất vào khay.
    Lay { ids: Vec<Id> },
    Size { id: Id, span: u8 },
    /// Thứ tự, độ rộng và khay về như lúc đầu. Nội dung các khối giữ nguyên.
    Reset,
    /// Nối một sở thích với Habit này. `None` là tạo một Habit mới từ chính nó.
    Tie { hobby: Id, habit: Option<Id> },
    /// Cho một Result lên Main, hoặc gỡ xuống.
    Show { result: Id, on: bool },
}

/// Một ô trong khối ô nhỏ.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Tile {
    /// Sở thích đang có. Trống là ô mới.
    pub hobby: Option<Id>,
    pub name: String,
    pub habit: Option<Id>,
}

impl Run<'_> {
    pub(super) fn main_edit(&mut self, what: MainEdit) -> Result<(), Refused> {
        match what {
            MainEdit::Write { block, tiles } => self.write_block(block, tiles),
            MainEdit::Lay { ids } => {
                let all = blocks::slots(self.data());
                let was: Vec<&Id> = all.iter().map(|s| &s.block.id).filter(|id| ids.contains(id)).collect();
                // Chỉ cất đi một khối thì những khối còn lại vẫn theo thứ tự mặc định.
                let moved = was != ids.iter().collect::<Vec<_>>();
                for s in &all {
                    let at = ids.iter().position(|id| *id == s.block.id);
                    let order = at.filter(|_| moved).map(|i| i as f64).or(s.block.order);
                    self.lay(&s.block, Block { order, hidden: at.is_none(), ..s.block.clone() });
                }
                Ok(())
            }
            MainEdit::Size { id, span } => {
                let b = self.block(&id)?;
                self.put(Block { span: Some(span.clamp(1, 3)), ..b });
                Ok(())
            }
            MainEdit::Reset => {
                for s in blocks::slots(self.data()) {
                    self.lay(&s.block, Block { order: None, span: None, hidden: false, ..s.block.clone() });
                }
                Ok(())
            }
            MainEdit::Tie { hobby, habit } => self.tie(&hobby, habit),
            MainEdit::Show { result, on } => self.show_result(&result, on),
        }
    }

    /// Một khối, có sẵn hay do người dùng viết, để ghi lại.
    pub(super) fn block(&self, id: &str) -> Result<Block, Refused> {
        let b = blocks::find(self.data(), id).ok_or(Refused::Missing)?;
        Ok(Block { created: b.created.or(Some(self.now())), ..b })
    }

    fn lay(&mut self, old: &Block, new: Block) {
        if new != *old {
            self.put(Block { created: new.created.or(Some(self.now())), ..new });
        }
    }

    fn write_block(&mut self, b: Block, tiles: Vec<Tile>) -> Result<(), Refused> {
        let title = b.title.trim().to_owned();
        if title.is_empty() {
            return Err(Refused::NoName);
        }
        let trim = |s: &str| s.trim().to_owned();
        let stops = b.stops.iter().map(|s| Stop { title: trim(&s.title), place: trim(&s.place), when: trim(&s.when), text: lines(&s.text) });
        let pairs = b.pairs.iter().map(|p| Pair { name: trim(&p.name), text: trim(&p.text) });
        let block = Block {
            id: if b.id.is_empty() { self.made() } else { b.id },
            created: b.created.or(Some(self.now())),
            title,
            text: lines(&b.text),
            // Chỉ bỏ dòng trống hẳn. Dòng mới ghi được một nửa thì vẫn là chữ của người dùng.
            stops: stops.filter(|s| *s != Stop::default()).collect(),
            pairs: pairs.filter(|p| *p != Pair::default()).collect(),
            ..b
        };
        let (id, kind) = (block.id.clone(), block.kind);
        self.put(block);
        if kind == BlockKind::Tiles {
            self.write_tiles(&id, tiles);
        }
        Ok(())
    }

    fn write_tiles(&mut self, block: &str, tiles: Vec<Tile>) {
        let old: Vec<Hobby> = blocks::hobbies_in(self.data(), block).into_iter().cloned().collect();
        let home = Some(block.to_owned()).filter(|b| b != blocks::HOBBIES);
        let mut kept = BTreeSet::new();
        // Ô đã nối habit mà chưa đặt tên thì mang tên của habit đó.
        let tied = |id: &Id| self.data().habits.get(id).filter(|h| h.trashed.is_none()).map(|h| h.name.trim().to_owned());
        let named = tiles.into_iter().map(|t| {
            let own = Some(t.name.trim().to_owned()).filter(|n| !n.is_empty());
            (own.or_else(|| tied(t.habit.as_ref()?)).unwrap_or_default(), t)
        });
        let named: Vec<(String, Tile)> = named.filter(|(name, _)| !name.is_empty()).collect();
        for (i, (name, t)) in named.into_iter().enumerate() {
            let was = old.iter().find(|h| Some(&h.id) == t.hobby.as_ref()).cloned();
            let h = was.unwrap_or_else(|| Hobby { id: self.made(), created: Some(self.now()), ..Hobby::default() });
            let (icon, hue) = if h.name == name { (h.icon, h.hue) } else { blocks::hobby_look(&name, i) };
            kept.insert(h.id.clone());
            self.put(Hobby { id: h.id, created: h.created, name, icon, hue, order: i as f64, habit: t.habit, block: home.clone() });
        }
        let gone = old.into_iter().filter(|h| !kept.contains(&h.id)).map(|h| Write::Gone(Kind::Hobby, h.id));
        self.write(gone.collect());
    }

    fn tie(&mut self, hobby: &str, habit: Option<Id>) -> Result<(), Refused> {
        let h = self.data().hobbies.get(hobby).cloned().ok_or(Refused::Missing)?;
        let habit = match habit {
            Some(id) => self.habit(&id)?.id,
            None => {
                let order = self.data().habits.values().map(|h| h.order).fold(0.0, f64::max) + 1.0;
                let id = self.made();
                let created = Some(self.now());
                self.put(Habit { id: id.clone(), created, name: h.name.clone(), icon: h.icon.clone(), hue: h.hue, order, ..Habit::default() });
                id
            }
        };
        self.put(Hobby { habit: Some(habit), ..h });
        Ok(())
    }

    fn show_result(&mut self, id: &str, on: bool) -> Result<(), Refused> {
        let o = self.data().outcomes.get(id).filter(|o| o.trashed.is_none()).cloned().ok_or(Refused::Missing)?;
        let shown: Vec<Id> = blocks::on_main(self.data()).into_iter().map(|o| o.id.clone()).collect();
        if on && !shown.contains(&o.id) && shown.len() >= RESULTS_ON_MAIN {
            return Err(Refused::MainFull);
        }
        if !on {
            // Gỡ một cái xuống thì chỗ đó để trống, không cho kết quả cũ nào tự nhảy vào.
            let waiting = |x: &&Outcome| x.main.is_none() && x.id != o.id && !shown.contains(&x.id);
            let rest: Vec<Outcome> = blocks::results(self.data()).into_iter().filter(waiting).cloned().collect();
            for x in rest {
                self.put(Outcome { main: Some(false), ..x });
            }
        }
        self.put(Outcome { main: Some(on), ..o });
        Ok(())
    }
}

/// Bỏ dòng trống và gạch đầu dòng: mỗi dòng đã là một ý.
fn lines(text: &str) -> String {
    let bare = |l: &str| l.trim().trim_start_matches(['-', '*', '•']).trim_start().to_owned();
    // "**đậm**" ở đầu dòng không phải gạch đầu dòng.
    let one = |l: &str| if l.trim().starts_with("**") { l.trim().to_owned() } else { bare(l) };
    text.lines().map(one).filter(|l| !l.is_empty()).collect::<Vec<_>>().join("\n")
}
