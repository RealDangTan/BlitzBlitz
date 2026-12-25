//! Mã hóa đầu cuối: mọi khóa suy ra từ khóa bí mật chung, server chỉ thấy băm và bản mã.

use blitz_core::t;
use crate::pair::{Secret, random};
use blitz_core::ledger::Change;
use blitz_core::wire::Oops;
use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use chacha20poly1305::{XChaCha20Poly1305, XNonce};
use data_encoding::BASE64URL_NOPAD as B64;
use hkdf::Hkdf;
use hmac::{Hmac, Mac};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

const NONCE: usize = 24;
/// Bản mã dài hơn bản rõ chừng này.
pub const EXTRA: usize = NONCE + 16;

pub struct Keys {
    /// Khóa đưa cho server để vào phòng.
    pub auth: String,
    /// Mã phòng, là băm của `auth`: server tự kiểm được mà không phải nhớ khóa nào.
    pub room: String,
    cipher: XChaCha20Poly1305,
    names: [u8; 32],
}

/// Bản mã này là của thứ gì. Dán nhầm sang chỗ khác thì không mở được.
#[derive(Clone, Copy)]
pub enum Tag<'a> {
    Cell { key: &'a str, at: &'a str },
    Me { seat: &'a str },
    Live,
    Part { id: &'a [u8; 32], part: u16, parts: u16 },
}

impl Tag<'_> {
    fn bytes(self) -> Vec<u8> {
        match self {
            Tag::Cell { key, at } => format!("cell/{key}/{at}").into_bytes(),
            Tag::Me { seat } => format!("me/{seat}").into_bytes(),
            Tag::Live => b"live".to_vec(),
            Tag::Part { id, part, parts } => {
                [b"part/".as_slice(), id, &part.to_be_bytes(), &parts.to_be_bytes()].concat()
            }
        }
    }
}

impl Keys {
    pub fn new(secret: &Secret) -> Keys {
        let hkdf = Hkdf::<Sha256>::new(Some(b"blitzblitz/v1"), &secret.0);
        let derive = |what: &str| {
            let mut key = [0; 32];
            hkdf.expand(what.as_bytes(), &mut key).expect("32 byte luôn hợp lệ");
            key
        };
        let auth = B64.encode(&derive("auth"));
        Keys {
            room: B64.encode(&Sha256::digest(&auth)),
            auth,
            cipher: XChaCha20Poly1305::new(&derive("data").into()),
            names: derive("names"),
        }
    }

    /// Tên của một ô trên server.
    pub fn cell(&self, c: &Change) -> String {
        B64.encode(&self.blind("cell", &[c.kind.as_str(), &c.id, &c.field])[..16])
    }

    /// Tên của một ảnh trên server.
    pub fn media(&self, id: &str) -> [u8; 32] {
        self.blind("media", &[id])
    }

    fn blind(&self, what: &str, parts: &[&str]) -> [u8; 32] {
        let mut mac = <Hmac<Sha256> as KeyInit>::new_from_slice(&self.names).expect("khóa dài bao nhiêu cũng được");
        mac.update(what.as_bytes());
        for p in parts {
            // Ghi độ dài trước để ("a", "bc") và ("ab", "c") không trùng nhau.
            mac.update(&(p.len() as u64).to_be_bytes());
            mac.update(p.as_bytes());
        }
        mac.finalize().into_bytes().into()
    }

    pub fn seal(&self, tag: Tag, plain: &[u8]) -> Result<Vec<u8>, Oops> {
        let nonce: [u8; NONCE] = random()?;
        let sealed = self
            .cipher
            .encrypt(&XNonce::from(nonce), Payload { msg: plain, aad: &tag.bytes() })
            .map_err(|_| Oops(t!("Không mã hóa được dữ liệu để gửi.").into()))?;
        Ok([nonce.as_slice(), &sealed].concat())
    }

    /// `None` khi bản mã bị sửa, dán nhầm chỗ, hoặc dùng khóa khác.
    pub fn open(&self, tag: Tag, sealed: &[u8]) -> Option<Vec<u8>> {
        let (nonce, body) = sealed.split_first_chunk::<NONCE>()?;
        self.cipher.decrypt(&XNonce::from(*nonce), Payload { msg: body, aad: &tag.bytes() }).ok()
    }

    pub fn seal_json(&self, tag: Tag, value: &impl Serialize) -> Result<String, Oops> {
        let plain = serde_json::to_vec(value).map_err(|e| Oops(t!("Không đóng gói được dữ liệu để gửi: {e}", e)))?;
        Ok(B64.encode(&self.seal(tag, &plain)?))
    }

    pub fn open_json<T: for<'a> Deserialize<'a>>(&self, tag: Tag, sealed: &str) -> Option<T> {
        serde_json::from_slice(&self.open(tag, &B64.decode(sealed.as_bytes()).ok()?)?).ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use blitz_core::Kind;

    fn keys(n: u8) -> Keys {
        Keys::new(&Secret([n; 32]))
    }

    fn change(id: &str, field: &str) -> Change {
        Change {
            at: "0000000000001-00000-pc".into(),
            kind: Kind::Task,
            id: id.into(),
            field: field.into(),
            value: "Gọi mẹ".into(),
            prev: Default::default(),
            batch: "b".into(),
        }
    }

    #[test]
    fn only_the_same_secret_opens_what_was_sealed() {
        let sealed = keys(1).seal(Tag::Live, b"xin chao").unwrap();
        assert_eq!(keys(1).open(Tag::Live, &sealed).as_deref(), Some(b"xin chao".as_slice()));
        assert_eq!(keys(2).open(Tag::Live, &sealed), None);
        assert_eq!(sealed.len(), 8 + EXTRA);
    }

    #[test]
    fn a_sealed_value_cannot_be_changed_or_moved_to_another_cell_or_time() {
        let k = keys(1);
        let tag = Tag::Cell { key: "a", at: "1" };
        let sealed = k.seal(tag, b"x").unwrap();
        assert!(k.open(tag, &sealed).is_some());
        assert!(k.open(Tag::Cell { key: "b", at: "1" }, &sealed).is_none());
        assert!(k.open(Tag::Cell { key: "a", at: "2" }, &sealed).is_none());
        for i in 0..sealed.len() {
            let mut bent = sealed.clone();
            bent[i] ^= 1;
            assert!(k.open(tag, &bent).is_none(), "byte {i}");
        }
        assert!(k.open(tag, &[]).is_none());
    }

    #[test]
    fn names_on_the_server_are_stable_distinct_and_say_nothing() {
        let k = keys(1);
        assert_eq!(k.cell(&change("t1", "title")), keys(1).cell(&change("t1", "title")));
        assert_ne!(k.cell(&change("t1", "title")), k.cell(&change("t", "1title")));
        assert_ne!(k.cell(&change("t1", "title")), keys(2).cell(&change("t1", "title")));
        assert_eq!(k.cell(&change("t1", "title")).len(), 22);
        assert_eq!((k.auth.len(), k.room.len()), (43, 43));
        assert_ne!(k.auth, k.room);
    }
}
