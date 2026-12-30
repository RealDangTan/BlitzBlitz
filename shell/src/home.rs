//! Dữ liệu đang mở: `Ledger` trong bộ nhớ và `Store` trên đĩa, luôn đi cùng nhau.

use blitz_core::t;
use blitz_core::act::{self, Action, Reply};
use blitz_core::cloud::{self, Gate};
use blitz_core::id::Ctx;
use blitz_core::ledger::{Change, Commit, Ledger, Stamp, Stored, Touched, Write};
use blitz_core::model::Media;
use blitz_core::wire::{AiKind, ChatSaved, Done, Local, Oops, Snapshot, Spent};
use blitz_core::{Clock, Data, Id, Kind, Lang, PREFS, lang};
use blitz_store::Store;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

const LOCAL: &str = "local";
const PATHS: &str = "paths";
const SPENT: &str = "spent";
const CHATS: &str = "chats";
/// Ô ngôn ngữ của [`blitz_core::Prefs`].
const LANG: &str = "lang";
/// Giữ nhiều nhất bấy nhiêu cuộc trò chuyện với Zét, cuộc lâu không đụng tới bị bỏ trước.
const CHATS_MAX: usize = 50;

pub struct Home {
    ledger: Ledger,
    pub store: Store,
    pub local: Local,
    /// Linked folder của từng Project trên máy này.
    pub paths: BTreeMap<Id, String>,
    rev: u64,
    /// Điều cần nói với người dùng ở lần mở cửa sổ đầu tiên.
    note: Option<String>,
}

/// Bây giờ, theo giờ của máy. Ngày bắt đầu lúc mấy giờ thì [`Home::clock`] thêm vào.
pub fn now() -> Clock {
    let now = chrono::Local::now();
    Clock::new(now.timestamp_millis(), now.offset().local_minus_utc() / 60)
}

pub fn seed() -> Result<u64, Oops> {
    getrandom::u64().map_err(|e| Oops(t!("Máy không cấp được số ngẫu nhiên: {e}", e)))
}

impl Home {
    /// Mở dữ liệu trong `dir`. File hỏng thì cất sang bên và lấy lại từ bản sao lưu mới nhất trong `backups`.
    pub fn open(dir: &Path, backups: &Path) -> Result<Home, Oops> {
        match Store::open(dir) {
            Ok(store) => Home::from(store),
            Err(blitz_store::Error::Broken) => {
                let kept = blitz_store::set_aside(dir, now())?;
                let mut home = Home::from(Store::open(dir)?)?;
                let newest = blitz_store::backups(backups)?.into_iter().next();
                let back = newest.map(|b| home.restore(&b.path, backups).map(|_| b.at));
                let kept = kept.file_name().unwrap_or_default().to_string_lossy().into_owned();
                home.note = Some(match back {
                    Some(Ok(_)) => t!("File dữ liệu bị hỏng nên app đã lấy lại bản sao lưu mới nhất. File cũ vẫn còn, tên là {kept}.", kept),
                    _ => t!("File dữ liệu bị hỏng và chưa có bản sao lưu nào. File cũ vẫn còn, tên là {kept}.", kept),
                });
                Ok(home)
            }
            Err(e) => Err(e.into()),
        }
    }

    fn from(store: Store) -> Result<Home, Oops> {
        let mut ledger = Ledger::new(store.device_id());
        ledger.load(store.load()?);
        let local = Home::local_of(&store)?;
        let paths = store.get(PATHS)?.unwrap_or_default();
        let mut home = Home { ledger, store, local, paths, rev: 1, note: None };
        lang::set(home.lang());
        home.act(Action::Roll)?;
        Ok(home)
    }

    /// Cài đặt riêng của máy này. Điện thoại không chạy được Codex hay Claude Code, nên ở đó AI luôn là API; chưa có khóa
    /// thì chưa có gì được gửi đi.
    fn local_of(store: &Store) -> Result<Local, Oops> {
        let mut local = store.get::<Local>(LOCAL)?.unwrap_or_default().upgraded();
        if cfg!(mobile) {
            local.ai = AiKind::Api;
        }
        Ok(local)
    }

    fn lang(&self) -> Lang {
        self.data().lang(self.local.first_lang)
    }

    pub fn data(&self) -> &Data {
        self.ledger.data()
    }

    pub fn ledger(&self) -> &Ledger {
        &self.ledger
    }

    pub fn clock(&self) -> Clock {
        now().starting_at(self.data().prefs().day_start)
    }

    pub fn snapshot(&mut self) -> Snapshot {
        Snapshot {
            device: self.ledger.device().into(),
            stored: self.ledger.all_stored().collect(),
            local: self.local.clone(),
            paths: self.paths.clone().into_iter().collect(),
            rev: self.rev,
            note: self.note.take(),
        }
    }

    pub fn act(&mut self, action: Action) -> Result<Done, Oops> {
        let mut ctx = Ctx::new(self.clock(), seed()?);
        let (commit, reply) = act::run(&mut self.ledger, &mut ctx, action)?;
        self.keep(commit, reply)
    }

    pub fn undo(&mut self, batch: &str) -> Result<Done, Oops> {
        let changes = self.store.batch(batch)?;
        let mut ctx = Ctx::new(self.clock(), seed()?);
        let commit = act::undo(&mut self.ledger, &mut ctx, &changes);
        self.keep(commit, Reply::default())
    }

    fn keep(&mut self, commit: Commit, reply: Reply) -> Result<Done, Oops> {
        // Thứ vừa được mở đường lên cloud thì vào hộp gửi trong cùng một lần cất.
        let more = cloud::freed(&self.ledger, &commit.changes);
        let saved = if more.is_empty() {
            self.store.save(&commit)
        } else {
            self.store.save(&Commit { changes: commit.changes.iter().cloned().chain(more).collect(), ..Commit::default() })
        };
        self.after(saved, commit, reply)
    }

    /// Đĩa không nhận thì bộ nhớ quay về đúng những gì đang có trên đĩa: app không được giữ thứ sẽ mất khi tắt.
    fn after(&mut self, saved: blitz_store::Result<()>, commit: Commit, reply: Reply) -> Result<Done, Oops> {
        if let Err(e) = saved {
            let mut ledger = Ledger::new(self.store.device_id());
            ledger.load(self.store.load()?);
            self.ledger = ledger;
            return Err(e.into());
        }
        self.rev += 1;
        lang::set(self.lang());
        Ok(Done { rev: self.rev, touched: commit.touched, reply })
    }

    /// Gộp thay đổi từ máy khác, cất cùng chỗ đã đọc tới.
    pub fn receive(&mut self, changes: Vec<Change>, seq: i64) -> Result<Done, Oops> {
        let now = self.clock().now;
        let commit = self.ledger.merge(now, changes);
        // Máy khác vừa đưa một board lên cloud thì những gì máy này đã sửa trên board đó cũng được gửi. Cất chúng trước:
        // tắt máy giữa chừng thì server gửi lại lần đổi này và mọi thứ chạy lại từ đầu.
        let more = Commit { changes: cloud::freed(&self.ledger, &commit.changes), ..Commit::default() };
        let saved = self.store.save(&more).and_then(|()| self.store.receive(&commit, seq));
        let done = self.after(saved, commit, Reply::default())?;
        self.renew(done)
    }

    /// Máy này sắp nối vào dữ liệu của máy khác. Từ đây ngôn ngữ của nó chỉ là tạm: máy kia để tiếng nào thì theo tiếng đó,
    /// và không bao giờ đổi tiếng của máy kia.
    pub fn lend_lang(&mut self) -> Result<(), Oops> {
        if let Some(at) = self.ledger.loosen(Kind::Prefs, PREFS, LANG) {
            self.store.restamp(Kind::Prefs, PREFS, LANG, Some(&at))?;
        }
        Ok(())
    }

    /// Máy này tự mở phòng, nên ngôn ngữ đang dùng là của nó, kể cả khi trước đó đã thử nối vào máy khác mà không được.
    pub fn own_lang(&mut self) -> Result<(), Oops> {
        let now = self.clock().now;
        if let Some(at) = self.ledger.firm(now, Kind::Prefs, PREFS, LANG) {
            self.store.restamp(Kind::Prefs, PREFS, LANG, Some(&at))?;
        }
        Ok(())
    }

    /// Đã nhận hết dữ liệu của máy kia mà không thấy ô ngôn ngữ: máy đó đang dùng tiếng mặc định, nên máy này cũng vậy.
    pub fn settle_lang(&mut self) -> Result<Option<Done>, Oops> {
        let Some(touched) = self.ledger.drop_loose(Kind::Prefs, PREFS, LANG) else { return Ok(None) };
        let saved = self.store.restamp(Kind::Prefs, PREFS, LANG, None);
        self.after(saved, Commit { touched: vec![touched], ..Commit::default() }, Reply::default()).map(Some)
    }

    /// Các thay đổi chờ gửi, cũ trước. Thứ chỉ ở máy này thì ra khỏi hộp luôn; khi được đưa lên cloud nó vào lại.
    pub fn outbox(&mut self, limit: usize) -> Result<Vec<Change>, Oops> {
        loop {
            let all = self.store.outbox(limit)?;
            if all.is_empty() {
                return Ok(all);
            }
            let gate = Gate::new(&self.ledger);
            let (go, stay): (Vec<Change>, Vec<Change>) = all.into_iter().partition(|c| gate.lets(c));
            if !stay.is_empty() {
                self.store.mark_sent(&stay.into_iter().map(|c| c.at).collect::<Vec<Stamp>>())?;
            }
            if !go.is_empty() {
                return Ok(go);
            }
        }
    }

    /// Mọi ô được gửi, để đưa lên một phòng mới.
    pub fn everything(&self) -> Vec<Stored> {
        let gate = Gate::new(&self.ledger);
        self.ledger.all_stored().map(|s| gate.cut(s)).filter(|s| !s.fields.is_empty()).collect()
    }

    /// Lấy lại một bản sao lưu, như một lần đổi bình thường nên hoàn tác được.
    pub fn restore(&mut self, from: &Path, keep_in: &Path) -> Result<Done, Oops> {
        let clock = self.clock();
        let batch = Ctx::new(clock, seed()?).id();
        let commit = self.store.restore(&mut self.ledger, from, keep_in, clock, batch.clone())?;
        self.store.save(&Commit { changes: cloud::freed(&self.ledger, &commit.changes), ..Commit::default() })?;
        self.local = Home::local_of(&self.store)?;
        self.paths = self.store.get(PATHS)?.unwrap_or_default();
        self.rev += 1;
        self.renew(Done { rev: self.rev, touched: commit.touched, reply: Reply { batch, ..Reply::default() } })
    }

    /// Bản sao lưu cũ và máy chưa cập nhật còn mang ghi chú kiểu cũ, mà các màn chỉ vẽ kiểu mới: đổi chúng ngay.
    fn renew(&mut self, done: Done) -> Result<Done, Oops> {
        if self.data().memos.values().all(|m| !m.src.is_empty()) {
            return Ok(done);
        }
        let more = self.act(Action::Roll)?;
        Ok(Done { rev: more.rev, touched: done.touched.into_iter().chain(more.touched).collect(), reply: done.reply })
    }

    /// Cất một ảnh đã thu gọn, hoặc một file, và tạo bản ghi cho nó. Cùng nội dung thì cùng một id.
    pub fn add_media(&mut self, name: &str, packed: &blitz_files::Packed) -> Result<(Id, Done), Oops> {
        let id = self.store.media_put(&packed.bytes, &packed.ext)?;
        let clock = self.clock();
        let media = Media {
            id: id.clone(),
            created: Some(clock.now),
            name: name.into(),
            mime: packed.mime.into(),
            bytes: packed.bytes.len() as u64,
            w: packed.w,
            h: packed.h,
        };
        let batch = Ctx::new(clock, seed()?).id();
        let commit = self.ledger.commit(clock.now, batch, vec![Write::put(media)]);
        Ok((id, self.keep(commit, Reply::default())?))
    }

    /// Báo lại một bản ghi không đổi, khi thứ đi kèm nó (như file ảnh) vừa đổi.
    pub fn again(&mut self, kind: Kind, id: &str) -> Done {
        self.rev += 1;
        let now = self.data().get(kind, id);
        let touched = now.is_some().then(|| Touched { kind, id: id.into(), now });
        Done { rev: self.rev, touched: touched.into_iter().collect(), reply: Reply::default() }
    }

    pub fn set_local(&mut self, local: Local) -> Result<(), Oops> {
        self.store.set(LOCAL, &local)?;
        self.local = local;
        lang::set(self.lang());
        Ok(())
    }

    /// Tiền API của tháng này. Sang tháng mới thì đếm lại từ 0.
    pub fn spent(&self) -> Spent {
        let month = self.clock().today().format("%Y-%m").to_string();
        let old = self.store.get::<Spent>(SPENT).ok().flatten().unwrap_or_default();
        if old.month == month { old } else { Spent { month, ..Spent::default() } }
    }

    /// Ghi thêm một lần gọi API: số đô la, và số giây đã nghe.
    pub fn paid(&self, dollars: f64, heard: f64) -> Result<(), Oops> {
        if dollars <= 0.0 && heard <= 0.0 {
            return Ok(());
        }
        let old = self.spent();
        Ok(self.store.set(SPENT, &Spent { dollars: old.dollars + dollars, heard: old.heard + heard, ..old })?)
    }

    /// Các cuộc trò chuyện đã cất, cuộc vừa nói đứng trước.
    pub fn chats(&self) -> Vec<ChatSaved> {
        self.store.get(CHATS).ok().flatten().unwrap_or_default()
    }

    /// Cất một cuộc trò chuyện, thay bản cũ cùng id.
    pub fn keep_chat(&self, chat: ChatSaved) -> Result<(), Oops> {
        let mut all: Vec<ChatSaved> = self.store.get(CHATS)?.unwrap_or_default();
        all.retain(|c| c.id != chat.id);
        all.insert(0, chat);
        all.truncate(CHATS_MAX);
        Ok(self.store.set(CHATS, &all)?)
    }

    pub fn forget_chat(&self, id: &str) -> Result<(), Oops> {
        let mut all: Vec<ChatSaved> = self.store.get(CHATS)?.unwrap_or_default();
        all.retain(|c| c.id != id);
        Ok(self.store.set(CHATS, &all)?)
    }

    /// Nối hoặc bỏ nối Linked folder của một Project trên máy này.
    pub fn link(&mut self, project: &str, path: Option<String>) -> Result<(), Oops> {
        let mut paths = self.paths.clone();
        match path {
            Some(p) => paths.insert(project.into(), p),
            None => paths.remove(project),
        };
        self.store.set(PATHS, &paths)?;
        self.paths = paths;
        Ok(())
    }

    /// Thư mục gốc của một Project, hoặc câu nói vì sao chưa có.
    pub fn root(&self, project: &str) -> Result<PathBuf, Oops> {
        let path = self.paths.get(project).ok_or_else(|| Oops(t!("Project này chưa nối với thư mục nào trên máy.").into()))?;
        Ok(path.into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use blitz_core::act::Draft;

    fn dir(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("blitz-shell-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn add(home: &mut Home, title: &str) -> Done {
        home.act(Action::Add(Draft { title: title.into(), ..Draft::default() })).unwrap()
    }

    #[test]
    fn what_is_done_survives_a_restart_and_can_be_undone() {
        let d = dir("lai");
        let mut home = Home::open(&d, &d.join("backups")).unwrap();
        let batch = add(&mut home, "Mua sữa").reply.batch;
        assert!(add(&mut home, "Đọc sách").rev > 1);
        drop(home);
        let mut home = Home::open(&d, &d.join("backups")).unwrap();
        assert_eq!(home.data().tasks.len(), 2);
        home.undo(&batch).unwrap();
        assert!(home.data().tasks.values().all(|t| t.title == "Đọc sách"));
        drop(home);
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn a_language_picked_before_anyone_is_welcomed_survives_a_restart() {
        let d = dir("tieng");
        let mut home = Home::open(&d, &d.join("backups")).unwrap();
        assert_eq!(home.lang(), Lang::En);
        home.set_local(Local { first_lang: Lang::Vi, ..home.local.clone() }).unwrap();
        drop(home);
        let home = Home::open(&d, &d.join("backups")).unwrap();
        assert_eq!(home.lang(), Lang::Vi);
        drop(home);
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn a_machine_that_joins_takes_the_language_of_the_other_and_never_changes_it() {
        let d = dir("theo-tieng");
        let open = |name: &str| Home::open(&d.join(name), &d.join(name).join("backups")).unwrap();
        let greeted = |name: &str, lang: Option<Lang>| {
            let mut home = open(name);
            let hello = Action::Welcome { name: "An".into(), face: "meo".into(), hue: blitz_core::Hue::Sky, photo: None, samples: false, lang };
            home.act(hello).unwrap();
            home
        };
        let all = |home: &Home| home.everything().into_iter().flat_map(Stored::changes).collect::<Vec<Change>>();
        let (vi, en) = (Some(Lang::Vi), Some(Lang::En));
        // `None` là PC đã dùng app từ trước khi có lựa chọn này, nên không có ô ngôn ngữ nào.
        for (i, (theirs, mine, want)) in [(None, en, Lang::Vi), (vi, en, Lang::Vi), (en, vi, Lang::En), (en, en, Lang::En)].into_iter().enumerate() {
            let mut pc = greeted(&format!("pc-{i}"), theirs);
            let name = format!("may-{i}");
            let mut new = greeted(&name, mine);
            let before = new.lang();
            new.lend_lang().unwrap();
            // Tắt app khi chưa kịp nối thì vẫn dùng tiếng cũ, và vẫn nhớ đó chỉ là tạm.
            drop(new);
            let mut new = open(&name);
            assert_eq!(new.lang(), before);
            new.receive(all(&pc), 1).unwrap();
            new.settle_lang().unwrap();
            assert_eq!(new.lang(), want, "máy mới, lượt {i}");
            pc.receive(all(&new), 1).unwrap();
            pc.receive(new.outbox(1_000).unwrap(), 2).unwrap();
            assert_eq!(pc.lang(), want, "PC, lượt {i}");
            drop(new);
            assert_eq!(open(&name).lang(), want, "mở lại, lượt {i}");
        }

        // Thử nối không được rồi tự mở phòng: tiếng đang dùng đi theo dữ liệu của máy này.
        let mut first = greeted("dau", en);
        first.lend_lang().unwrap();
        first.own_lang().unwrap();
        assert!(first.settle_lang().unwrap().is_none());
        let mut second = greeted("sau", None);
        second.lend_lang().unwrap();
        second.receive(all(&first), 1).unwrap();
        second.settle_lang().unwrap();
        assert_eq!((first.lang(), second.lang()), (Lang::En, Lang::En));
        drop((first, second));
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn a_broken_file_is_kept_and_the_newest_backup_comes_back() {
        let d = dir("hong");
        let backups = d.join("backups");
        let mut home = Home::open(&d, &backups).unwrap();
        add(&mut home, "Đừng mất");
        blitz_store::backup(&d, &backups, now()).unwrap();
        drop(home);
        for f in std::fs::read_dir(&d).unwrap().flatten().filter(|f| f.path().is_file()) {
            std::fs::write(f.path(), "không phải dữ liệu, chỉ là chữ".repeat(300)).unwrap();
        }
        let mut home = Home::open(&d, &backups).unwrap();
        assert!(home.data().tasks.values().any(|t| t.title == "Đừng mất"));
        assert!(home.snapshot().note.unwrap().contains("lấy lại bản sao lưu"));
        assert!(home.snapshot().note.is_none(), "chỉ nói một lần");
        drop(home);
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn old_notes_from_a_backup_or_another_device_become_tasks_at_once() {
        use blitz_core::{Form, Memo, Record};
        let d = dir("ghi-chu");
        let backups = d.join("backups");
        let mut home = Home::open(&d, &backups).unwrap();
        let old = |id: &str| Record::from(Memo { id: id.into(), created: Some(1), text: "Mật khẩu wifi".into(), ..Memo::default() });
        let commit = home.ledger.commit(now().now, Id::new(), vec![Write::Put(old("cu").into())]);
        home.store.save(&commit).unwrap();
        let saved = blitz_store::backup(&d, &backups, now()).unwrap();
        home.act(Action::Roll).unwrap();
        assert_eq!(home.data().tasks["cu"].form, Form::Note);
        let done = home.restore(&saved.path, &backups).unwrap();
        assert_eq!((home.data().tasks["cu"].title.as_str(), home.data().memos.len()), ("Mật khẩu wifi", 0));
        assert!(done.rev == home.rev && done.touched.iter().any(|t| t.id == "cu" && t.now.is_some()));
        let mut far = Ledger::new("máy khác");
        let sent = far.commit(now().now, Id::new(), vec![Write::Put(old("xa").into())]);
        home.receive(sent.changes, 1).unwrap();
        assert_eq!(home.data().tasks["xa"].form, Form::Note);
        drop(home);
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn a_board_waits_on_this_machine_until_it_is_put_on_the_cloud() {
        use blitz_core::{Board, BoardFolder, BoardItem};
        let d = dir("cloud");
        let mut home = Home::open(&d, &d.join("backups")).unwrap();
        let folder = BoardFolder { id: "f".into(), name: "Quán".into(), ..BoardFolder::default() };
        let board = Board { id: "b".into(), folder: "f".into(), name: "Poster".into(), ..Board::default() };
        let note = BoardItem { id: "i".into(), board: "b".into(), text: "Mua giấy".into(), ..BoardItem::default() };
        home.act(Action::Save(vec![folder.into(), board.into(), note.into()])).unwrap();
        add(&mut home, "Mua sữa");
        let boards = |all: &[Change]| all.iter().filter(|c| matches!(c.kind, Kind::BoardFolder | Kind::Board | Kind::BoardItem)).count();
        let sent = home.outbox(1_000).unwrap();
        assert!(boards(&sent) == 0 && sent.iter().any(|c| c.kind == Kind::Task));
        home.store.mark_sent(&sent.into_iter().map(|c| c.at).collect::<Vec<_>>()).unwrap();
        assert!(home.outbox(1_000).unwrap().is_empty());
        assert!(home.everything().iter().all(|s| s.kind != Kind::Board));

        // Đưa lên thì máy kia dựng lại được đúng board đó, và từ đó mỗi lần sửa đều được gửi.
        home.act(Action::Cloud { kind: Kind::Board, id: "b".into(), on: true }).unwrap();
        let sent = home.outbox(1_000).unwrap();
        let mut phone = Ledger::new("dien thoai");
        phone.merge(now().now, sent.clone());
        assert_eq!((&phone.data().boards, &phone.data().board_folders), (&home.data().boards, &home.data().board_folders));
        assert_eq!(phone.data().board_items["i"].text, "Mua giấy");
        home.store.mark_sent(&sent.into_iter().map(|c| c.at).collect::<Vec<_>>()).unwrap();
        let more = BoardItem { text: "Mua giấy A3".into(), ..home.data().board_items["i"].clone() };
        home.act(Action::Save(vec![more.clone().into()])).unwrap();
        assert_eq!(boards(&home.outbox(1_000).unwrap()), 1);

        // Tắt đi thì máy kia chỉ nhận đúng tin đó, kể cả lần sửa còn nằm trong hộp cũng ở lại.
        home.act(Action::Cloud { kind: Kind::Board, id: "b".into(), on: false }).unwrap();
        home.act(Action::Save(vec![BoardItem { text: "Riêng".into(), ..more }.into()])).unwrap();
        let sent = home.outbox(1_000).unwrap();
        assert_eq!(sent.iter().map(|c| c.field.as_str()).collect::<Vec<_>>(), ["cloud"]);
        drop(home);
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn money_spent_adds_up_within_the_month() {
        let d = dir("tien");
        let home = Home::open(&d, &d.join("backups")).unwrap();
        home.paid(0.0, 0.0).unwrap();
        assert_eq!((home.spent().dollars, home.spent().month.len()), (0.0, 7));
        home.paid(0.25, 30.0).unwrap();
        home.paid(0.5, 0.0).unwrap();
        assert_eq!((home.spent().dollars, home.spent().heard), (0.75, 30.0));
        home.store.set(SPENT, &Spent { month: "2020-01".into(), dollars: 9.0, heard: 9.0 }).unwrap();
        assert_eq!(home.spent().dollars, 0.0);
        drop(home);
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn chats_are_kept_newest_first_and_only_the_latest_stay() {
        let d = dir("chat");
        let home = Home::open(&d, &d.join("backups")).unwrap();
        let chat = |id: &str, title: &str| ChatSaved { id: id.into(), title: title.into(), ..ChatSaved::default() };
        for n in 0..CHATS_MAX + 2 {
            home.keep_chat(chat(&n.to_string(), "cũ")).unwrap();
        }
        home.keep_chat(chat("5", "nói tiếp")).unwrap();
        let all = home.chats();
        assert_eq!((all.len(), all[0].id.as_str(), all[0].title.as_str()), (CHATS_MAX, "5", "nói tiếp"));
        assert!(!all.iter().any(|c| c.id == "0"));
        home.forget_chat("5").unwrap();
        assert!(home.chats().iter().all(|c| c.id != "5"));
        drop(home);
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn a_picture_gets_a_record_so_it_is_not_swept_away() {
        let d = dir("anh");
        let mut home = Home::open(&d, &d.join("backups")).unwrap();
        let packed = blitz_files::Packed { bytes: vec![1, 2, 3], mime: "image/png", ext: "png".into(), w: 1, h: 1 };
        let (id, _) = home.add_media("a.png", &packed).unwrap();
        assert_eq!(home.data().media[&id].mime, "image/png");
        assert!(home.store.media_path(&id).is_some());
        drop(home);
        std::fs::remove_dir_all(&d).unwrap();
    }
}
