//! Một lượt hỏi máy chủ web, dừng được ngay cả khi máy chủ chưa trả lời.

use crate::Stop;
use std::io::Read;
use std::sync::mpsc::{RecvTimeoutError, SyncSender, sync_channel};
use std::thread;
use std::time::{Duration, Instant};
use ureq::tls::{RootCerts, TlsConfig, TlsProvider};

/// Câu trả lời thật chỉ vài KB tới vài MB. Quá mức này là có gì đó sai.
const MOST: usize = 8 << 20;
const CONNECT: Duration = Duration::from_secs(20);

pub(crate) struct Ask {
    pub url: String,
    pub headers: Vec<(String, String)>,
    /// `None` là GET.
    pub body: Option<Vec<u8>>,
    /// Cả lượt hỏi không lâu hơn chừng này.
    pub limit: Duration,
}

pub(crate) struct Got {
    pub status: u16,
    /// Tên viết thường.
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

impl Got {
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers.iter().find(|(k, _)| k == name).map(|(_, v)| v.as_str())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Cut {
    Stopped,
    Late,
    /// Không nối được, hoặc đứt giữa chừng.
    Offline,
    TooBig,
}

/// TLS và danh sách nơi cấp chứng chỉ có sẵn trên máy.
#[cfg(not(target_os = "android"))]
fn tls() -> TlsConfig {
    TlsConfig::builder().provider(TlsProvider::NativeTls).root_certs(RootCerts::PlatformVerifier).build()
}

/// Bộ TLS đi kèm app, cùng bộ mà phần đồng bộ dùng trên mọi máy.
#[cfg(target_os = "android")]
fn tls() -> TlsConfig {
    #[expect(deprecated, reason = "ring thiếu phần chống máy tính lượng tử, nhưng dựng được cho Android mà không cần cmake")]
    let provider = rustls::crypto::ring::default_provider();
    TlsConfig::builder()
        .provider(TlsProvider::Rustls)
        .root_certs(RootCerts::WebPki)
        .unversioned_rustls_crypto_provider(std::sync::Arc::new(provider))
        .build()
}

/// `hops` là số lần được chuyển sang địa chỉ khác. Địa chỉ bắt đầu bằng https thì không bao giờ rơi xuống http.
pub(crate) fn agent(url: &str, connect: Duration, silence: Duration, hops: u32) -> ureq::Agent {
    ureq::Agent::config_builder()
        .tls_config(tls())
        .https_only(url.starts_with("https://"))
        .http_status_as_error(false)
        .max_redirects(hops)
        .timeout_connect(Some(connect))
        .timeout_recv_response(Some(silence))
        .timeout_per_read(Some(silence))
        .build()
        .new_agent()
}

enum Piece {
    Head(u16, Vec<(String, String)>),
    Bytes(Vec<u8>),
    Cut(Cut),
}

/// Mạng nằm ở luồng riêng để bấm dừng là dừng ngay. `enough` nhìn phần đã nhận và nói đã đủ chưa, vì có máy chủ trả lời
/// xong mà vẫn giữ đường nối. Không đi theo lời chuyển sang địa chỉ khác, vì trong câu hỏi thường có khóa.
pub(crate) fn send(ask: Ask, stop: &Stop, enough: &dyn Fn(&[u8]) -> bool) -> Result<Got, Cut> {
    let end = Instant::now() + ask.limit;
    let (tx, rx) = sync_channel(16);
    thread::spawn(move || {
        if let Err(cut) = read(ask, &tx) {
            let _ = tx.send(Piece::Cut(cut));
        }
    });
    let mut head = None;
    let mut body: Vec<u8> = vec![];
    loop {
        if stop.is_on() {
            return Err(Cut::Stopped);
        }
        if Instant::now() > end {
            return Err(Cut::Late);
        }
        match rx.recv_timeout(Duration::from_millis(50)) {
            Err(RecvTimeoutError::Timeout) => continue,
            Err(RecvTimeoutError::Disconnected) => break,
            Ok(Piece::Head(status, headers)) => head = Some((status, headers)),
            Ok(Piece::Cut(cut)) => return Err(cut),
            Ok(Piece::Bytes(more)) => {
                body.extend(more);
                if body.len() > MOST {
                    return Err(Cut::TooBig);
                }
                if enough(&body) {
                    break;
                }
            }
        }
    }
    let (status, headers) = head.ok_or(Cut::Offline)?;
    Ok(Got { status, headers, body })
}

fn read(ask: Ask, tx: &SyncSender<Piece>) -> Result<(), Cut> {
    let agent = agent(&ask.url, CONNECT, ask.limit, 0);
    let cut = |e: ureq::Error| if matches!(e, ureq::Error::Timeout(_)) { Cut::Late } else { Cut::Offline };
    let response = match &ask.body {
        Some(body) => ask.headers.iter().fold(agent.post(&ask.url), |r, (k, v)| r.header(k, v)).send(&body[..]),
        None => ask.headers.iter().fold(agent.get(&ask.url), |r, (k, v)| r.header(k, v)).call(),
    }
    .map_err(cut)?;
    let headers = response.headers().iter().filter_map(|(k, v)| Some((k.as_str().to_owned(), v.to_str().ok()?.to_owned())));
    if tx.send(Piece::Head(response.status().as_u16(), headers.collect())).is_err() {
        return Ok(());
    }
    let mut body = response.into_body().into_reader();
    let mut block = vec![0; 64 << 10];
    loop {
        match body.read(&mut block).map_err(|_| Cut::Offline)? {
            0 => return Ok(()),
            n if tx.send(Piece::Bytes(block[..n].to_vec())).is_err() => return Ok(()),
            _ => {}
        }
    }
}

/// Máy chủ giả: mỗi lượt nối trả một câu trong `answers`, hết thì lặp lại câu cuối, và nhớ đã bị hỏi gì.
#[cfg(test)]
pub(crate) mod stand_in {
    use std::io::{BufRead, BufReader, Read, Write};
    use std::net::TcpListener;
    use std::sync::{Arc, Mutex};
    use std::thread;

    #[derive(Clone, Debug, Default)]
    pub struct Heard {
        /// Dòng đầu, như `POST /v1/models HTTP/1.1`.
        pub line: String,
        /// Các header, viết thường.
        pub head: String,
        pub body: String,
    }

    pub struct Server {
        pub url: String,
        pub heard: Arc<Mutex<Vec<Heard>>>,
    }

    impl Server {
        pub fn nth(&self, n: usize) -> Heard {
            self.heard.lock().unwrap()[n].clone()
        }

        pub fn count(&self) -> usize {
            self.heard.lock().unwrap().len()
        }
    }

    /// Mỗi câu trả lời là mã, header thêm vào, và nội dung.
    pub fn serve(answers: &[(u16, &str, &str)]) -> Server {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let heard = Arc::new(Mutex::new(vec![]));
        let answers: Vec<(u16, String, String)> = answers.iter().map(|(s, h, b)| (*s, h.to_string(), b.to_string())).collect();
        let log = heard.clone();
        thread::spawn(move || {
            for (n, stream) in listener.incoming().enumerate() {
                let mut stream = stream.unwrap();
                let mut from = BufReader::new(stream.try_clone().unwrap());
                let mut one = Heard::default();
                from.read_line(&mut one.line).unwrap();
                let mut long = 0;
                loop {
                    let mut line = String::new();
                    from.read_line(&mut line).unwrap();
                    let line = line.trim().to_lowercase();
                    if line.is_empty() {
                        break;
                    }
                    if let Some(n) = line.strip_prefix("content-length:") {
                        long = n.trim().parse().unwrap();
                    }
                    one.head += &format!("{line}\n");
                }
                let mut body = vec![0; long];
                from.read_exact(&mut body).unwrap();
                one.body = String::from_utf8_lossy(&body).into_owned();
                log.lock().unwrap().push(one);
                let (status, more, body) = &answers[n.min(answers.len() - 1)];
                let _ = write!(stream, "HTTP/1.1 {status} X\r\n{more}Content-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
            }
        });
        Server { url, heard }
    }
}

#[cfg(test)]
mod tests {
    use super::stand_in::serve;
    use super::*;
    use std::net::TcpListener;

    fn ask(url: &str) -> Ask {
        Ask { url: url.into(), headers: vec![], body: Some(b"{}".to_vec()), limit: Duration::from_secs(10) }
    }

    #[test]
    fn an_error_page_is_an_answer_and_a_redirect_is_not_followed() {
        let s = serve(&[(404, "X-Le: A\r\n", "không có")]);
        let got = send(Ask { headers: vec![("X-Khoa".into(), "abc".into())], ..ask(&s.url) }, &Stop::new(), &|_| false).unwrap();
        assert_eq!((got.status, got.body.as_slice(), got.header("x-le")), (404, "không có".as_bytes(), Some("A")));
        assert!(s.nth(0).head.contains("x-khoa: abc") && s.nth(0).body == "{}");

        let other = serve(&[(200, "", "")]);
        let to = format!("Location: {}\r\n", other.url);
        let s = serve(&[(302, to.as_str(), "")]);
        assert_eq!(send(ask(&s.url), &Stop::new(), &|_| false).unwrap().status, 302);
        assert_eq!(other.count(), 0);
    }

    #[test]
    fn a_silent_server_can_be_stopped_at_once() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let stop = Stop::new();
        let button = stop.clone();
        thread::spawn(move || {
            thread::sleep(Duration::from_millis(200));
            button.stop();
        });
        let start = Instant::now();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let got = send(ask(&url), &stop, &|_| false);
        assert_eq!(got.err(), Some(Cut::Stopped));
        assert!(start.elapsed() < Duration::from_secs(3));
    }

    #[test]
    fn nobody_there_is_offline() {
        let url = format!("http://{}", TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap());
        assert_eq!(send(ask(&url), &Stop::new(), &|_| false).err(), Some(Cut::Offline));
    }
}
