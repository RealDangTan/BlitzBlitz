//! Chạy một chương trình khác mà không hiện cửa sổ, có thời hạn, và khi dừng thì dừng cả những chương trình nó mở.

use crate::Stop;
use std::io::{self, Read, Write};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{Receiver, channel};
use std::thread;
use std::time::{Duration, Instant};

#[derive(Debug)]
pub(crate) enum Broke {
    Stopped,
    Late,
    /// Không mở được chương trình.
    Failed,
}

pub(crate) struct Ran {
    /// Chỉ test đọc.
    #[cfg_attr(not(test), allow(dead_code))]
    pub code: Option<i32>,
    pub out: String,
    pub err: String,
}

/// Câu trả lời thật chỉ vài KB. Quá mức này là có gì đó sai, nên đọc bỏ phần thừa.
const MOST: usize = 8 << 20;

/// Đưa `input` qua stdin rồi chờ chương trình chạy xong.
pub(crate) fn run(mut cmd: Command, input: Vec<u8>, limit: Duration, stop: &Stop) -> Result<Ran, Broke> {
    cmd.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
    hide(&mut cmd);
    let mut child = cmd.spawn().map_err(|_| Broke::Failed)?;
    let tree = Tree::of(&child);
    if let Some(mut pipe) = child.stdin.take() {
        // Chương trình có thể kết thúc mà không đọc hết, khi đó ghi hỏng là bình thường.
        thread::spawn(move || drop(pipe.write_all(&input)));
    }
    let out = drain(child.stdout.take());
    let err = drain(child.stderr.take());

    let end = Instant::now() + limit;
    let done = loop {
        match child.try_wait() {
            Ok(Some(status)) => break Ok(status.code()),
            Ok(None) if stop.is_on() => break Err(Broke::Stopped),
            Ok(None) if Instant::now() >= end => break Err(Broke::Late),
            Ok(None) => thread::sleep(Duration::from_millis(20)),
            Err(_) => break Err(Broke::Failed),
        }
    };
    // Chương trình con còn sót lại sẽ giữ hai ống này mở mãi, nên dọn trước rồi mới đọc.
    tree.end(&mut child);
    let text = |rx: Receiver<Vec<u8>>| {
        String::from_utf8_lossy(&rx.recv_timeout(Duration::from_secs(3)).unwrap_or_default()).into_owned()
    };
    Ok(Ran { code: done?, out: text(out), err: text(err) })
}

fn drain(pipe: Option<impl Read + Send + 'static>) -> Receiver<Vec<u8>> {
    let (tx, rx) = channel();
    thread::spawn(move || {
        let Some(mut pipe) = pipe else { return };
        let mut kept = Vec::new();
        let _ = pipe.by_ref().take(MOST as u64).read_to_end(&mut kept);
        let _ = io::copy(&mut pipe, &mut io::sink());
        let _ = tx.send(kept);
    });
    rx
}

#[cfg(windows)]
pub(crate) fn hide(cmd: &mut Command) {
    use std::os::windows::process::CommandExt;
    cmd.creation_flags(windows_sys::Win32::System::Threading::CREATE_NO_WINDOW);
}

/// macOS và Linux không bật cửa sổ nào. Chương trình đứng đầu một nhóm riêng, để [`Tree`] dừng được cả nhóm.
#[cfg(not(windows))]
pub(crate) fn hide(cmd: &mut Command) {
    use std::os::unix::process::CommandExt;
    cmd.process_group(0);
    if let Some(path) = wide_path() {
        cmd.env("PATH", path);
    }
}

/// App mở từ Dock hay menu chỉ nhận một PATH rất ngắn, thiếu chỗ của Homebrew và npm.
#[cfg(not(windows))]
fn wide_path() -> Option<std::ffi::OsString> {
    let now = std::env::var_os("PATH").unwrap_or_default();
    let mut dirs: Vec<_> = std::env::split_paths(&now).collect();
    for dir in crate::tool::unix_dirs() {
        if !dirs.contains(&dir) {
            dirs.push(dir);
        }
    }
    std::env::join_paths(dirs).ok()
}

/// Một chương trình cùng mọi chương trình nó mở. `codex` cài bằng npm là cmd → node → codex.exe, nên chỉ
/// dừng cái đầu thì hai cái sau vẫn chạy và vẫn tốn lượt của người dùng.
#[cfg(windows)]
pub(crate) struct Tree(windows_sys::Win32::Foundation::HANDLE);

#[cfg(windows)]
impl Tree {
    pub fn of(child: &Child) -> Self {
        use std::os::windows::io::AsRawHandle;
        use windows_sys::Win32::System::JobObjects::*;
        // SAFETY: `job` và `child` còn sống trong suốt các lời gọi, và `info` đúng kích thước của loại được nêu.
        // Hỏng ở bước nào thì `end` vẫn dừng được chương trình chính.
        unsafe {
            let job = CreateJobObjectW(std::ptr::null(), std::ptr::null());
            let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
            // App tắt ngang thì job đóng theo, và không để lại chương trình nào chạy ngầm.
            info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
            let size = size_of_val(&info) as u32;
            SetInformationJobObject(job, JobObjectExtendedLimitInformation, (&raw const info).cast(), size);
            AssignProcessToJobObject(job, child.as_raw_handle().cast());
            Tree(job)
        }
    }

    pub fn end(self, child: &mut Child) {
        // SAFETY: job này do `of` tạo ra và chỉ được đóng một lần ở đây.
        unsafe {
            windows_sys::Win32::System::JobObjects::TerminateJobObject(self.0, 1);
            windows_sys::Win32::Foundation::CloseHandle(self.0);
        }
        let _ = child.kill();
        let _ = child.wait();
    }
}

/// Số của nhóm tiến trình mà [`hide`] đã mở.
#[cfg(not(windows))]
pub(crate) struct Tree(i32);

#[cfg(not(windows))]
impl Tree {
    pub fn of(child: &Child) -> Self {
        Tree(child.id() as i32)
    }

    pub fn end(self, child: &mut Child) {
        // SAFETY: `kill` không đụng tới bộ nhớ. Số nhóm lấy từ một chương trình do app mở với nhóm riêng, nên lớn hơn 0 và
        // không phải nhóm của chính app.
        unsafe { libc::kill(-self.0, libc::SIGKILL) };
        let _ = child.kill();
        let _ = child.wait();
    }
}

#[cfg(all(test, not(target_os = "android")))]
mod tests {
    use super::*;
    use std::path::PathBuf;

    /// Một chương trình nhỏ, viết cho Windows và cho các hệ còn lại.
    #[cfg(windows)]
    fn script(name: &str, body: &str, _: &str) -> (PathBuf, Command) {
        let dir = crate::temp(&format!("run {name}"));
        let file = dir.join("it.cmd");
        std::fs::write(&file, format!("@echo off\r\n{body}\r\n")).unwrap();
        let mut cmd = Command::new(&file);
        cmd.current_dir(&dir);
        (dir, cmd)
    }

    #[cfg(not(windows))]
    fn script(name: &str, _: &str, body: &str) -> (PathBuf, Command) {
        let dir = crate::temp(&format!("run {name}"));
        let mut cmd = Command::new("/bin/sh");
        cmd.args(["-c", body]).current_dir(&dir);
        (dir, cmd)
    }

    #[test]
    fn input_goes_through_stdin_and_the_exit_code_comes_back() {
        let (_, cmd) = script("stdin", "findstr /n \".*\"\r\necho hỏng 1>&2\r\nexit /b 7", "sed 's/^/1:/'; echo hỏng >&2; exit 7");
        let ran = run(cmd, "một\nhai\n".into(), Duration::from_secs(20), &Stop::new()).unwrap();
        assert_eq!(ran.code, Some(7));
        assert_eq!(ran.out.lines().collect::<Vec<_>>(), if cfg!(windows) { ["1:một", "2:hai"] } else { ["1:một", "1:hai"] });
        assert!(ran.err.contains("hỏng"));
    }

    #[test]
    fn a_program_that_never_ends_is_cut_off() {
        let (_, cmd) = script("late", "ping -n 60 127.0.0.1 >nul", "sleep 60");
        let start = Instant::now();
        let ran = run(cmd, vec![], Duration::from_millis(300), &Stop::new());
        assert!(matches!(ran, Err(Broke::Late)));
        assert!(start.elapsed() < Duration::from_secs(10));
    }

    #[test]
    fn stopping_also_stops_the_programs_it_opened() {
        let (dir, cmd) = script(
            "tree",
            "start /b cmd /c \"ping -n 4 127.0.0.1 >nul & echo sống > dau.txt\"\r\nping -n 60 127.0.0.1 >nul",
            "(sleep 3; echo sống > dau.txt) & sleep 60",
        );
        let stop = Stop::new();
        let button = stop.clone();
        thread::spawn(move || {
            thread::sleep(Duration::from_millis(1200));
            button.stop();
        });
        assert!(matches!(run(cmd, vec![], Duration::from_secs(60), &stop), Err(Broke::Stopped)));
        thread::sleep(Duration::from_secs(4));
        assert!(!dir.join("dau.txt").exists());
    }
}
