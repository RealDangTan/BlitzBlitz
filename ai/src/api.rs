//! Gọi thẳng một máy chủ AI bằng API kiểu OpenAI: OpenRouter, Groq, Ollama trên máy này... (ADR 0007).
//!
//! Người dùng tự chọn đường này và tự dán khóa của mình, vì nó có thể mất tiền theo lượt.

use crate::Stop;
use crate::net::{Ask, Cut, Got, send};
use crate::tool::{Brain, PLACE, object_in};
use blitz_core::t;
use blitz_core::wire::{AiLogin, AiModel, ApiSet, Oops, Price, Trace, is_near, is_openrouter, origin};
use serde_json::{Value, json};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

const CHECK: Duration = Duration::from_secs(20);

pub struct Api {
    set: ApiSet,
    key: Option<String>,
    /// Số đô la máy chủ báo đã tính, cộng dồn từ lúc tạo ra.
    spent: Mutex<f64>,
    /// Những lần gọi model từ lúc tạo ra, cho bảng Tracing. Không bao giờ có khóa trong đó.
    seen: Mutex<Vec<Trace>>,
}

/// Một câu trả lời của máy chủ không dùng được.
struct Bad {
    status: u16,
    /// Lời của máy chủ, chưa tin được.
    why: String,
}

impl Api {
    pub fn new(set: &ApiSet, key: Option<String>) -> Self {
        Self { set: set.clone(), key, spent: Mutex::new(0.0), seen: Mutex::default() }
    }

    pub fn spent(&self) -> f64 {
        *self.spent.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn traces(&self) -> Vec<Trace> {
        std::mem::take(&mut *self.seen.lock().unwrap_or_else(PoisonError::into_inner))
    }

    fn note(&self, model: &str, asked: &str, since: Instant, got: &Result<Result<Value, Bad>, Oops>) {
        let ms = u64::try_from(since.elapsed().as_millis()).unwrap_or(u64::MAX);
        let mut t = Trace { tool: self.set.name(), model: model.into(), ms, prompt: asked.into(), ..Trace::default() };
        match got {
            Ok(Ok(v)) => {
                let used = &v["usage"];
                t.model = v["model"].as_str().unwrap_or(model).into();
                t.tokens_in = used["prompt_tokens"].as_u64();
                t.tokens_out = used["completion_tokens"].as_u64();
                t.cached = used["prompt_tokens_details"]["cached_tokens"].as_u64();
                t.seconds = used["seconds"].as_f64();
                t.dollars = used["cost"].as_f64();
                t.reply = v["choices"][0]["message"]["content"].as_str().or(v["text"].as_str()).unwrap_or_default().into();
            }
            Ok(Err(bad)) => t.error = format!("HTTP {}: {}", bad.status, bad.why),
            Err(why) => t.error = why.0.clone(),
        }
        self.seen.lock().unwrap_or_else(PoisonError::into_inner).push(t);
    }

    fn call(&self, path: &str, body: Option<(&str, Vec<u8>)>, limit: Duration, stop: &Stop) -> Result<Got, Oops> {
        let (name, place) = (self.set.name(), t!(PLACE));
        if origin(&self.set.base).is_none() {
            return Err(Oops(t!("Địa chỉ API chưa đúng. Địa chỉ cần bắt đầu bằng https://, bạn sửa ở {place} nhé.", place)));
        }
        if self.key.is_none() && !is_near(&self.set.base) {
            return Err(Oops(t!("Chưa có khóa API của {name}. Bạn dán khóa ở {place} nhé.", name, place)));
        }
        let mut headers = vec![("Accept".to_owned(), "application/json".to_owned())];
        headers.extend(self.key.iter().map(|k| ("Authorization".to_owned(), format!("Bearer {k}"))));
        let body = body.map(|(kind, bytes)| {
            headers.push(("Content-Type".into(), kind.into()));
            bytes
        });
        send(Ask { url: format!("{}{path}", self.set.base), headers, body, limit }, stop, &|_| false).map_err(|cut| {
            Oops(match cut {
                Cut::Stopped => t!("Đã dừng.").into(),
                Cut::Late => t!("{name} trả lời lâu quá nên mình dừng lại rồi. Bạn thử lại, hoặc chọn model khác nhé.", name),
                Cut::Offline => t!("Không nối được tới {name}. Bạn kiểm tra mạng rồi thử lại nhé.", name),
                Cut::TooBig => t!("{name} trả lời dài bất thường nên mình bỏ. Bạn thử lại nhé.", name),
            })
        })
    }

    /// Đọc câu trả lời, và nhớ số tiền của lần gọi này. OpenRouter có khi trả mã 200 mà bên trong là lỗi.
    fn read(&self, got: &Got) -> Result<Value, Bad> {
        let v: Value = serde_json::from_slice(&got.body).unwrap_or_default();
        if let Some(cost) = v["usage"]["cost"].as_f64().filter(|c| *c > 0.0) {
            *self.spent.lock().unwrap_or_else(PoisonError::into_inner) += cost;
        }
        let wrong = &v["error"];
        if (200..300).contains(&got.status) && wrong.is_null() {
            return Ok(v);
        }
        let status = wrong["code"].as_u64().and_then(|c| u16::try_from(c).ok()).filter(|_| got.status < 300).unwrap_or(got.status);
        let why = wrong["message"].as_str().or(wrong.as_str()).or(v["message"].as_str()).unwrap_or_default();
        Err(Bad { status, why: why.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(160).collect() })
    }

    fn explain(&self, bad: Bad, model: &str) -> Oops {
        let (name, place, why) = (self.set.name(), t!(PLACE), bad.why);
        Oops(match bad.status {
            401 => t!("{name} không nhận khóa này. Bạn xem lại khóa ở {place} nhé.", name, place),
            402 => t!("Tài khoản {name} hết tiền. Bạn nạp thêm, hoặc chọn model miễn phí ở {place} nhé.", name, place),
            403 => t!("{name} không cho khóa này dùng {model}. Bạn chọn model khác ở {place} nhé.", name, model, place),
            404 => t!("{name} không có {model}. Bạn chọn model khác ở {place} nhé.", name, model, place),
            413 => t!("Đoạn này dài quá với {name}. Bạn thử ngắn hơn nhé.", name),
            429 => t!("{name} đang hết lượt cho {model}. Bạn thử lại sau, hoặc chọn model khác ở {place} nhé.", name, model, place),
            408 | 500..=599 => t!("{name} đang quá tải. Bạn thử lại sau một lát nhé.", name),
            _ if !why.is_empty() => t!("{name} báo lỗi: {why}", name, why),
            _ => t!("Mình chưa trả lời được. Bạn thử lại sau một lát nhé.").into(),
        })
    }

    /// Khóa có dùng được không. Hỏi thứ không tốn tiền.
    pub fn check(&self, stop: &Stop) -> AiLogin {
        if self.key.is_none() && !is_near(&self.set.base) {
            return AiLogin::Missing;
        }
        // Danh sách model của OpenRouter ai cũng xem được, nên không cho biết khóa đúng hay sai.
        let path = if is_openrouter(&self.set.base) { "/key" } else { "/models" };
        match self.call(path, None, CHECK, stop).map(|got| got.status) {
            Ok(200..=299) => AiLogin::In,
            Ok(401 | 403) => AiLogin::Out,
            _ => AiLogin::Unknown,
        }
    }

    /// Mọi model của máy chủ này, miễn phí đứng trước.
    pub fn models(&self, stop: &Stop) -> Result<Vec<AiModel>, Oops> {
        let got = self.call("/models", None, CHECK, stop)?;
        let v = self.read(&got).map_err(|bad| self.explain(bad, "/models"))?;
        let near = is_near(&self.set.base);
        let mut all: Vec<AiModel> = v["data"].as_array().into_iter().flatten().filter_map(|m| model(m, near)).collect();
        all.sort_by_cached_key(|m| (m.price != Price::Free, m.name.to_lowercase()));
        Ok(all)
    }

    /// Đổi một file WAV thành chữ, đúng như máy chủ nghe được. Không gửi `language`: để model tự nhận, vì người dùng nói
    /// lẫn nhiều tiếng trong một câu.
    pub(crate) fn hear(&self, wav: &[u8], limit: Duration, stop: &Stop) -> Result<String, Oops> {
        let model = &self.set.ear.id;
        if model.is_empty() {
            return Err(self.no_model());
        }
        // Dấu ngăn phải là chữ không thể gặp trong phần tiếng.
        let mark = format!("blitz-{}", blitz_core::id::derived(&[model, &wav.len().to_string()]));
        let mut body: Vec<u8> = vec![];
        for (name, value) in [("model", model.as_str()), ("response_format", "json")] {
            body.extend(format!("--{mark}\r\nContent-Disposition: form-data; name=\"{name}\"\r\n\r\n{value}\r\n").bytes());
        }
        body.extend(format!("--{mark}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"noi.wav\"\r\nContent-Type: audio/wav\r\n\r\n").bytes());
        body.extend(wav);
        body.extend(format!("\r\n--{mark}--\r\n").bytes());
        let kind = format!("multipart/form-data; boundary={mark}");
        let since = Instant::now();
        let got = self.call("/audio/transcriptions", Some((&kind, body)), limit, stop).map(|got| self.read(&got));
        self.note(model, "", since, &got);
        let v = got?.map_err(|bad| self.explain(bad, model))?;
        let text = v["text"].as_str().map(str::to_owned);
        text.ok_or_else(|| Oops(t!("Mình nghe chưa ra. Bạn nói lại giúp mình nhé.").into()))
    }

    fn no_model(&self) -> Oops {
        let (name, place) = (self.set.name(), t!(PLACE));
        Oops(t!("Chưa chọn model của {name}. Bạn chọn ở {place} nhé.", name, place))
    }
}

impl Brain for Api {
    fn ask_within(&self, prompt: &str, shape: &Value, limit: Duration, stop: &Stop) -> Result<Value, Oops> {
        let model = &self.set.model.id;
        if model.is_empty() {
            return Err(self.no_model());
        }
        // Mẫu nằm cả trong câu hỏi, vì nhiều model không biết `response_format`.
        let words = format!("{prompt}\n\nChỉ trả về đúng một object JSON theo JSON Schema dưới đây, không thêm chữ nào khác.\n{shape}\n");
        let mut body = json!({
            "model": model,
            "messages": [{"role": "user", "content": words}],
            "response_format": {"type": "json_schema", "json_schema": {"name": "tra_loi", "strict": true, "schema": shape}},
        });
        let ask = |body: &Value| {
            let since = Instant::now();
            let got = self.call("/chat/completions", Some(("application/json", body.to_string().into_bytes())), limit, stop);
            let answer = got.map(|got| self.read(&got));
            self.note(model, prompt, since, &answer);
            answer
        };
        let mut answer = ask(&body)?;
        if matches!(&answer, Err(bad) if matches!(bad.status, 400 | 404 | 422)) {
            if let Some(o) = body.as_object_mut() {
                o.remove("response_format");
            }
            answer = ask(&body)?;
        }
        let v = answer.map_err(|bad| self.explain(bad, model))?;
        let said = v["choices"][0]["message"]["content"].as_str().unwrap_or_default();
        // Vài model viết cả phần nghĩ ra trước câu trả lời.
        let said = said.rsplit_once("</think>").map_or(said, |(_, rest)| rest);
        object_in(said).map_err(|_| Oops(t!("{model} trả lời sai mẫu. Bạn thử lại, hoặc chọn model khác nhé.", model)))
    }
}

/// Một dòng trong danh sách model. Model chỉ vẽ hình hay đọc tiếng thì bỏ.
fn model(m: &Value, near: bool) -> Option<AiModel> {
    let id = m["id"].as_str().filter(|id| !id.is_empty())?;
    if m["architecture"]["output_modalities"].as_array().is_some_and(|all| !all.iter().any(|x| x == "text")) {
        return None;
    }
    // OpenRouter ghi giá của một token. Số âm nghĩa là giá tùy lúc.
    let each = |key: &str| match &m["pricing"][key] {
        Value::String(s) => s.parse::<f64>().ok(),
        other => other.as_f64(),
    };
    let price = match (each("prompt"), each("completion")) {
        (Some(a), Some(b)) if a == 0.0 && b == 0.0 && each("request").unwrap_or_default() == 0.0 => Price::Free,
        (Some(a), Some(b)) if a >= 0.0 && b >= 0.0 && a + b > 0.0 => Price::Tokens(a * 1e6, b * 1e6),
        _ if near => Price::Free,
        _ => Price::Unknown,
    };
    Some(AiModel { id: id.into(), name: m["name"].as_str().unwrap_or(id).into(), price })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::net::stand_in::{Server, serve};

    fn api(s: &Server) -> Api {
        let model = |id: &str| AiModel { id: id.into(), ..AiModel::default() };
        Api::new(&ApiSet { base: format!("{}/v1", s.url), model: model("nho/mot"), ear: model("nghe/mot"), hears: true }, Some("sk-thu".into()))
    }

    fn said(text: &str) -> String {
        json!({"choices": [{"message": {"content": text}}], "usage": {"cost": 0.25}}).to_string()
    }

    fn ask(api: &Api) -> Result<Value, Oops> {
        api.ask("Chào", &json!({"type": "object"}), &Stop::new())
    }

    #[test]
    fn an_answer_is_read_and_its_cost_is_remembered() {
        let s = serve(&[(200, "", &said("<think>{nghĩ}</think>```json\n{\"say\": \"chào\"}\n```"))]);
        let api = api(&s);
        assert_eq!(ask(&api), Ok(json!({"say": "chào"})));
        assert_eq!(ask(&api).map(|_| api.spent()), Ok(0.5));
        let heard = s.nth(0);
        assert!(heard.line.starts_with("POST /v1/chat/completions "));
        assert!(heard.head.contains("authorization: bearer sk-thu"));
        assert!(heard.body.contains("json_schema") && heard.body.contains("nho/mot"));
        let seen = api.traces();
        assert_eq!((seen.len(), seen[0].model.as_str(), seen[0].dollars, seen[0].prompt.as_str()), (2, "nho/mot", Some(0.25), "Chào"));
        assert!(api.traces().is_empty());
    }

    #[test]
    fn a_model_without_json_shapes_is_asked_again_in_plain_words() {
        let s = serve(&[(400, "", r#"{"error":{"message":"response_format is not supported"}}"#), (200, "", &said("{\"a\": 1}"))]);
        assert_eq!(ask(&api(&s)), Ok(json!({"a": 1})));
        assert!(!s.nth(1).body.contains("response_format") && s.nth(1).body.contains("JSON Schema"));
    }

    #[test]
    fn every_failure_says_what_to_do_and_is_asked_only_once() {
        for (status, body, word) in [
            (401, r#"{"error":{"message":"No auth"}}"#, "khóa"),
            (402, "{}", "hết tiền"),
            (429, "không phải JSON", "hết lượt"),
            (503, "", "quá tải"),
            (200, r#"{"error":{"code":402,"message":"Insufficient credits"}}"#, "hết tiền"),
            (418, r#"{"error":{"message":"ấm   trà"}}"#, "ấm trà"),
        ] {
            let s = serve(&[(status, "", body)]);
            let why = ask(&api(&s)).unwrap_err().0;
            assert!(why.contains(word), "{status}: {why}");
            assert_eq!(s.count(), 1);
        }
    }

    #[test]
    fn no_key_leaves_without_a_safe_address() {
        let ask = |base: &str, key: Option<&str>| ask(&Api::new(&ApiSet { base: base.into(), ..ApiSet::default() }, key.map(str::to_owned))).unwrap_err().0;
        assert!(ask("http://api.example.com/v1", Some("sk")).contains("https://"));
        assert!(ask("https://api.example.com/v1", None).contains("Chưa có khóa"));
    }

    #[test]
    fn models_are_listed_free_first_with_their_price() {
        let list = json!({"data": [
            {"id": "b/dat", "name": "Đắt", "pricing": {"prompt": "0.000003", "completion": "0.000015"}},
            {"id": "a/tuy", "name": "Tùy", "pricing": {"prompt": "-1", "completion": "-1"}},
            {"id": "c/ve", "architecture": {"output_modalities": ["image"]}},
            {"id": "z/free", "pricing": {"prompt": "0", "completion": "0"}},
            {"name": "không id"},
        ]});
        let read = |near: bool| list["data"].as_array().unwrap().iter().filter_map(|m| model(m, near)).map(|m| (m.id, m.price)).collect::<Vec<_>>();
        let tokens = Price::Tokens(3.0, 15.0);
        assert_eq!(read(false), [("b/dat".into(), tokens), ("a/tuy".into(), Price::Unknown), ("z/free".into(), Price::Free)]);
        assert_eq!(read(true)[1].1, Price::Free);
        let s = serve(&[(200, "", &list.to_string())]);
        assert_eq!(api(&s).models(&Stop::new()).unwrap()[0].price, Price::Free);
        assert!(s.nth(0).line.starts_with("GET /v1/models "));
    }

    #[test]
    fn a_recording_is_sent_as_a_file() {
        let s = serve(&[(200, "", r#"{"text":" Mai gọi Linh ","usage":{"seconds":3,"cost":0.00002}}"#)]);
        let api = api(&s);
        assert_eq!(api.hear(b"RIFFtieng", CHECK, &Stop::new()).unwrap(), " Mai gọi Linh ");
        assert!(api.spent() > 0.0);
        let heard = s.nth(0);
        assert!(heard.line.starts_with("POST /v1/audio/transcriptions ") && heard.head.contains("multipart/form-data; boundary=blitz-"));
        for part in ["name=\"model\"\r\n\r\nnghe/mot", "filename=\"noi.wav\"", "RIFFtieng"] {
            assert!(heard.body.contains(part), "{part}");
        }
        assert!(!heard.body.contains("name=\"language\""));
    }

    #[test]
    fn a_wrong_key_and_a_dead_server_look_different() {
        let look = |status: u16| api(&serve(&[(status, "", "{}")])).check(&Stop::new());
        assert_eq!([look(200), look(401), look(500)], [AiLogin::In, AiLogin::Out, AiLogin::Unknown]);
        assert_eq!(Api::new(&ApiSet::default(), None).check(&Stop::new()), AiLogin::Missing);
    }
}
