//! Đọc trang ở link người dùng gửi cho Zét, thành chữ thường.
//!
//! Chỉ link người dùng tự gõ mới được đọc: AI không chọn được trang nào, nên chữ độc trong một trang không xui được app mở
//! trang khác để mang dữ liệu ra ngoài. Trang nằm trong máy hay trong mạng nhà thì không đọc, kể cả khi một trang ngoài
//! chuyển sang đó, vì chữ đọc được sẽ gửi cho AI.

use crate::Stop;
use crate::names::cut;
use crate::net::{Ask, Cut, Got, send};
use blitz_core::model::Pair;
use blitz_core::web;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, ToSocketAddrs};
use std::time::Duration;

/// Số chữ của một trang được gửi cho AI. README hay bài viết thường ngắn hơn.
const MOST: usize = 12_000;
/// Đọc tới đây là đủ, phần sau của trang bỏ đi.
const ENOUGH: usize = 1 << 20;
const LIMIT: Duration = Duration::from_secs(10);
const HOPS: usize = 5;

/// Các link trong một câu, theo thứ tự.
pub(crate) fn links(text: &str) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    for word in text.split_whitespace() {
        let word = word.trim_matches(|c: char| "<>\"'“”‘’([{,;!".contains(c));
        let low = word.to_ascii_lowercase();
        let full = ["https://", "http://"].into_iter().find_map(|s| low.find(s).map(|at| format!("{s}{}", &word[at + s.len()..])));
        // Gõ thiếu `https://` thì phải có đường dẫn mới coi là link, để "TP.HCM" hay "ghi-chu.md" không thành trang web.
        let short = || {
            let (_, at) = web::contact(&Pair { name: String::new(), text: word.to_owned() });
            at.filter(|a| word.contains('/') && a.starts_with("https://"))
        };
        let Some(link) = full.or_else(short) else { continue };
        let link = link.trim_end_matches(|c: char| ".,;:!?\"'”’>]}".contains(c));
        let link = if link.contains('(') { link } else { link.split(')').next().unwrap_or(link) };
        if host(link).is_some() && !out.iter().any(|l| l == link) {
            out.push(link.to_owned());
        }
    }
    out
}

/// Chữ của trang. Lỗi là một câu cho AI đọc, để nó nói lại với người dùng.
pub fn read(link: &str, stop: &Stop) -> Result<String, String> {
    let page = || open(link, stop, &is_outside);
    let text = match source(link) {
        Some(raw) => open(&raw, stop, &is_outside).or_else(|_| page()),
        None => page(),
    };
    text.map(|t| cut(&t, MOST))
}

/// Bản chữ gốc của một trang GitHub: README của repo, hoặc chính file đó.
fn source(link: &str) -> Option<String> {
    let path = link.strip_prefix("https://github.com/").or_else(|| link.strip_prefix("https://www.github.com/"))?;
    let parts: Vec<&str> = path.split(['?', '#']).next()?.split('/').filter(|p| !p.is_empty()).collect();
    let raw = |repo: &str, rest: &str| format!("https://raw.githubusercontent.com/{}/{}/{rest}", parts[0], repo.strip_suffix(".git").unwrap_or(repo));
    match parts[..] {
        [_, repo] => Some(raw(repo, "HEAD/README.md")),
        [_, repo, "tree", branch] => Some(raw(repo, &format!("{branch}/README.md"))),
        [_, repo, "blob", _, _, ..] => Some(raw(repo, &parts[3..].join("/"))),
        _ => None,
    }
}

/// `may` xét từng máy chủ trước khi nối tới, kể cả máy chủ mà trang trước chuyển sang.
fn open(link: &str, stop: &Stop, may: &dyn Fn(&str) -> bool) -> Result<String, String> {
    let mut at = link.split('#').next().unwrap_or_default().to_owned();
    for _ in 0..HOPS {
        if !host(&at).is_some_and(|h| may(&h)) {
            return Err("Địa chỉ này không phải một trang web công khai.".into());
        }
        let head = |k: &str, v: &str| (k.to_owned(), v.to_owned());
        let headers = vec![head("User-Agent", "Mozilla/5.0 (compatible)"), head("Accept", "text/html, text/*;q=0.9, application/json;q=0.8"), head("Accept-Language", "vi, en;q=0.8")];
        let got = send(Ask { url: at.clone(), headers, body: None, limit: LIMIT }, stop, &|b| b.len() > ENOUGH).map_err(|cut| match cut {
            Cut::Stopped => "Đã dừng.",
            Cut::Late => "Trang này trả lời lâu quá.",
            Cut::Offline => "Không nối được tới trang này.",
            Cut::TooBig => "Trang này nặng quá.",
        })?;
        match (got.status, got.header("location")) {
            (301 | 302 | 303 | 307 | 308, Some(to)) => at = joined(&at, to),
            (200, _) => return words(&got),
            (401 | 403, _) => return Err("Trang này cần đăng nhập, hoặc không cho đọc tự động.".into()),
            (404 | 410, _) => return Err("Không có trang này, hoặc nó để riêng tư.".into()),
            (code, _) => return Err(format!("Trang này đang lỗi, mã {code}.")),
        }
    }
    Err("Trang này cứ chuyển sang địa chỉ khác mãi.".into())
}

/// Tên máy chủ và cổng, như `example.com:443`. Địa chỉ có kèm tên đăng nhập thì không nhận.
fn host(link: &str) -> Option<String> {
    let (scheme, rest) = link.split_once("://")?;
    let port = match scheme.to_ascii_lowercase().as_str() {
        "https" => 443,
        "http" => 80,
        _ => return None,
    };
    let host = rest.split(['/', '?', '#', '\\']).next()?;
    let clean = host.starts_with(|c: char| c.is_alphanumeric() || c == '[') && !host.contains('@');
    let has_port = host.rsplit_once(':').is_some_and(|(_, p)| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()));
    clean.then(|| if has_port { host.to_owned() } else { format!("{host}:{port}") })
}

/// Nơi một trang chuyển tới, có khi chỉ ghi phần đường dẫn.
fn joined(at: &str, to: &str) -> String {
    let to = to.trim().split('#').next().unwrap_or_default();
    if to.contains("://") {
        return to.to_owned();
    }
    let (scheme, rest) = at.split_once("://").unwrap_or(("https", at));
    if to.starts_with("//") {
        return format!("{scheme}:{to}");
    }
    let path = rest.split('?').next().unwrap_or(rest);
    let (host, path) = path.split_once('/').unwrap_or((path, ""));
    match to.starts_with('/') {
        true => format!("{scheme}://{host}{to}"),
        false => format!("{scheme}://{host}/{}{to}", path.rfind('/').map_or("", |i| &path[..=i])),
    }
}

/// Mọi địa chỉ của máy chủ này đều nằm ngoài internet.
fn is_outside(host: &str) -> bool {
    host.to_socket_addrs().is_ok_and(|all| {
        let all: Vec<IpAddr> = all.map(|a| a.ip()).collect();
        !all.is_empty() && all.into_iter().all(is_public)
    })
}

fn is_public(ip: IpAddr) -> bool {
    let v4 = |ip: Ipv4Addr| {
        let [a, b, ..] = ip.octets();
        let shared = a == 100 && (64..128).contains(&b) || a == 198 && (18..20).contains(&b);
        !(a == 0 || a >= 224 || shared || ip.is_loopback() || ip.is_private() || ip.is_link_local())
    };
    let v6 = |ip: Ipv6Addr| {
        let first = ip.segments()[0];
        // Chỉ 2000::/3 là địa chỉ ngoài internet. 64:ff9b, 2002 và 2001:0 gói một địa chỉ IPv4 bên trong.
        first & 0xe000 == 0x2000 && first != 0x2002 && !(first == 0x2001 && ip.segments()[1] == 0)
    };
    match ip {
        IpAddr::V4(ip) => v4(ip),
        IpAddr::V6(ip) => ip.to_ipv4_mapped().map_or_else(|| v6(ip), v4),
    }
}

fn words(got: &Got) -> Result<String, String> {
    let kind = got.header("content-type").unwrap_or("text/plain").to_ascii_lowercase();
    if !["text/", "json", "xml"].iter().any(|k| kind.contains(k)) {
        return Err("Link này là một file chứ không phải trang chữ.".into());
    }
    let body = String::from_utf8_lossy(&got.body);
    let text = if kind.contains("html") { plain(&body) } else { body.trim().to_owned() };
    if text.is_empty() { Err("Trang này không có chữ nào đọc được, có thể nó cần đăng nhập.".into()) } else { Ok(text) }
}

/// Thẻ không chứa nội dung của trang.
const HIDDEN: [&str; 11] = ["head", "script", "style", "noscript", "svg", "template", "iframe", "nav", "footer", "button", "select"];
/// Thẻ mà sau nó là một dòng mới.
const LINES: [&str; 20] =
    ["p", "div", "br", "li", "ul", "ol", "tr", "table", "section", "article", "header", "h1", "h2", "h3", "h4", "h5", "h6", "pre", "blockquote", "dt"];

/// Chữ đọc được của một trang HTML, mỗi đoạn một dòng.
fn plain(html: &str) -> String {
    let title = inside(html, "title").map(tidy).unwrap_or_default();
    let body = inside(html, "main").map(tidy).filter(|t| !t.is_empty()).unwrap_or_else(|| tidy(html));
    format!("{title}\n{body}").trim().to_owned()
}

/// Phần nằm trong thẻ `name` đầu tiên.
fn inside<'a>(html: &'a str, name: &str) -> Option<&'a str> {
    let (_, from) = html.match_indices('<').map(|(i, _)| tag(&html[i..])).find_map(|t| t.filter(|t| t.0 == name).map(|t| (t.0, t.2)))?;
    Some(&from[..closing(from, name).map_or(from.len(), |(at, _)| at)])
}

/// Thẻ mở đầu `s`: tên, có phải thẻ đóng không, và phần sau nó.
fn tag(s: &str) -> Option<(String, bool, &str)> {
    let (inner, rest) = s.strip_prefix('<')?.split_once('>')?;
    let name: String = inner.trim_start_matches('/').chars().take_while(char::is_ascii_alphanumeric).collect();
    let real = !name.is_empty() || inner.starts_with('!') || inner.starts_with('?');
    real.then(|| (name.to_ascii_lowercase(), inner.starts_with('/'), rest))
}

/// Chỗ đóng thẻ `name`, và phần sau chỗ đó.
fn closing<'a>(html: &'a str, name: &str) -> Option<(usize, &'a str)> {
    html.match_indices("</").find_map(|(i, _)| tag(&html[i..]).filter(|t| t.0 == name).map(|t| (i, t.2)))
}

fn tidy(html: &str) -> String {
    let (mut out, mut rest) = (String::new(), html);
    while let Some(at) = rest.find('<') {
        out.extend(rest[..at].chars().map(|c| if c.is_whitespace() { ' ' } else { c }));
        rest = &rest[at..];
        if let Some(note) = rest.strip_prefix("<!--") {
            rest = note.split_once("-->").map_or("", |(_, after)| after);
            continue;
        }
        let Some((name, shut, after)) = tag(rest) else {
            out.push('<');
            rest = &rest[1..];
            continue;
        };
        rest = after;
        if !shut && HIDDEN.contains(&name.as_str()) {
            // Thẻ quên đóng thì cứ đọc tiếp, còn hơn mất cả phần sau của trang.
            rest = closing(rest, &name).map_or(rest, |(_, after)| after);
        } else if LINES.contains(&name.as_str()) {
            out.push('\n');
        }
    }
    out.extend(rest.chars().map(|c| if c.is_whitespace() { ' ' } else { c }));
    let lines = out.lines().map(|l| decoded(l).split_whitespace().collect::<Vec<_>>().join(" "));
    lines.filter(|l| !l.is_empty()).collect::<Vec<_>>().join("\n")
}

/// `&amp;` thành `&`, `&#7879;` thành `ệ`.
fn decoded(s: &str) -> String {
    let mut parts = s.split('&');
    let mut out = parts.next().unwrap_or_default().to_owned();
    for part in parts {
        let found = part.split_once(';').and_then(|(name, after)| {
            let code = |n: &str| match n.strip_prefix(['x', 'X']) {
                Some(hex) => u32::from_str_radix(hex, 16).ok(),
                None => n.parse().ok(),
            };
            let c = match name {
                "amp" => '&',
                "lt" => '<',
                "gt" => '>',
                "quot" => '"',
                "apos" => '\'',
                "nbsp" => ' ',
                _ => name.strip_prefix('#').and_then(code).and_then(char::from_u32)?,
            };
            Some((c, after))
        });
        match found {
            Some((c, after)) => {
                out.push(c);
                out.push_str(after);
            }
            None => {
                out.push('&');
                out.push_str(part);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufRead, BufReader, Write};
    use std::net::TcpListener;

    #[test]
    fn links_are_found_the_way_people_type_them() {
        assert_eq!(links("https://github.com/a/b đọc readme từ repo này"), ["https://github.com/a/b"]);
        assert_eq!(links("xem (https://a.com/x), [bài](http://b.com/y). HTTPS://C.com/z!"), ["https://a.com/x", "http://b.com/y", "https://C.com/z"]);
        assert_eq!(links("medium.com/@an và https://vi.wikipedia.org/wiki/A_(B)"), ["https://medium.com/@an", "https://vi.wikipedia.org/wiki/A_(B)"]);
        assert!(links("ở TP.HCM, sửa ghi-chu.md, 1/2 ngày, file:///C:/a https://an:mat-khau@a.com/").is_empty());
    }

    #[test]
    fn a_github_link_leads_to_the_words_themselves() {
        let raw = |l: &str| source(l).unwrap_or_default().replace("https://raw.githubusercontent.com/", "");
        assert_eq!(raw("https://github.com/a/b"), "a/b/HEAD/README.md");
        assert_eq!(raw("https://github.com/a/b.git/?tab=readme"), "a/b/HEAD/README.md");
        assert_eq!(raw("https://github.com/a/b/tree/dev"), "a/b/dev/README.md");
        assert_eq!(raw("https://github.com/a/b/blob/main/docs/x.md#dau"), "a/b/main/docs/x.md");
        assert!(source("https://github.com/a/b/issues/3").is_none() && source("https://example.com/a/b").is_none());
    }

    #[test]
    fn a_page_becomes_plain_words() {
        let html = "<!doctype html><html><head><title>Bếp &amp; Trưa</title><style>p{color:red}</style></head><body><nav>Menu</nav>\
            <main><h1>Xin\n  chào</h1><!-- ẩn --><script>if (a < b) alert('x')</script><p>2 < 3, vi&#7879;t <b>đậm</b></p></main><footer>c</footer>";
        assert_eq!(plain(html), "Bếp & Trưa\nXin chào\n2 < 3, việt đậm");
        assert_eq!(plain("<head><p>Không đóng<p>thẻ"), "Không đóng\nthẻ");
    }

    #[test]
    fn only_the_open_internet_is_read() {
        let public = |ip: &str| is_public(ip.parse().unwrap());
        assert!(["140.82.112.3", "2606:4700::1111"].iter().all(|ip| public(ip)));
        let home = ["127.0.0.1", "10.0.0.5", "192.168.1.1", "172.16.0.1", "169.254.169.254", "100.64.0.1", "0.0.0.0", "::1", "fe80::1", "fd00::1", "::ffff:127.0.0.1", "64:ff9b::7f00:1", "2002:7f00:1::"];
        assert_eq!(home.iter().filter(|ip| public(ip)).count(), 0);
        for link in ["http://localhost:47820/mcp", "http://127.0.0.1/", "http://[::1]/", "file:///C:/a.txt"] {
            assert!(read(link, &Stop::new()).unwrap_err().contains("công khai"), "{link}");
        }
    }

    #[test]
    fn a_moved_page_is_followed_and_each_stop_is_checked() {
        let server = TcpListener::bind("127.0.0.1:0").unwrap();
        let at = format!("http://{}", server.local_addr().unwrap());
        std::thread::spawn(move || {
            for stream in server.incoming() {
                let mut stream = stream.unwrap();
                let mut lines = BufReader::new(stream.try_clone().unwrap()).lines().map_while(Result::ok);
                let first = lines.next().unwrap_or_default();
                lines.take_while(|l| !l.is_empty()).for_each(drop);
                let (head, body) = match first.split(' ').nth(1).unwrap_or_default() {
                    "/cu/a" => ("302 Found\r\nLocation: b", ""),
                    "/cu/b" => ("200 OK\r\nContent-Type: text/html; charset=utf-8", "<p>Tới nơi</p>"),
                    "/ra" => ("301 Moved\r\nLocation: http://10.0.0.1/", ""),
                    "/anh" => ("200 OK\r\nContent-Type: image/png", "x"),
                    _ => ("404 Not Found", ""),
                };
                let _ = write!(stream, "HTTP/1.1 {head}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
            }
        });
        let here = |host: &str| host.starts_with("127.0.0.1:");
        let go = |path: &str| open(&format!("{at}{path}"), &Stop::new(), &here);
        assert_eq!(go("/cu/a").unwrap(), "Tới nơi");
        assert!(go("/ra").unwrap_err().contains("công khai"));
        assert!(go("/anh").unwrap_err().contains("file"));
        assert!(go("/mat").unwrap_err().contains("Không có trang này"));
    }
}
