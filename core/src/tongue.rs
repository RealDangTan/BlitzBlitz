//! Những tiếng mà gói nghe trên máy hiểu được, và model của từng tiếng. Người dùng chọn tiếng nào thì app chỉ tải model của
//! tiếng đó, xem `ai/src/voice.rs`.
//!
//! Danh sách theo đúng kho model TinyASR ở commit mà `voice.rs` đã ghim. Đổi bản thì đổi cả hai nơi. Mã tiếng là mã ghi
//! trong chính các model, và cũng là mã mà bộ đoán tiếng trả lời.

use crate::vi;

/// Một file cần tải: tên khi đã mở nén, số byte và băm của bản nén.
#[derive(Debug, PartialEq, Eq)]
pub struct Model {
    pub file: &'static str,
    pub bytes: u64,
    pub sha256: &'static str,
    /// Mã và tên những tiếng nó nghe được. Vài file còn nghe được tiếng Anh hay tiếng Bengal, nhưng mỗi tiếng chỉ kể ở một nơi.
    pub tongues: &'static [(&'static str, &'static str)],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tongue {
    pub code: &'static str,
    /// Tên bằng tiếng Việt. Nơi hiện ra thì gọi `t!(name)`.
    pub name: &'static str,
    pub model: &'static Model,
}

/// Tiếng được chọn sẵn cho người mới.
pub const FIRST: &str = "en";

/// Đoán xem đang nói tiếng nào trong số đã chọn.
pub static GUESS: Model = Model { file: "tinylid.bin", bytes: 3_877_996, sha256: "40237963d6012b31ac8a62a3efe887f0a1a1a07ed6dd99bf0b3e48b739029876", tongues: &[] };
/// Tách tiếng người khỏi im lặng, nhạc và tiếng ồn.
pub static VAD: Model = Model { file: "silero_vad.onnx", bytes: 1_936_861, sha256: "4f4fd094f7d05a852d037c5c190c91fd2c0b87047f4f788da63ad7322e7fbc13", tongues: &[] };

#[rustfmt::skip]
pub static MODELS: [Model; 37] = [
    Model { file: "en-ru-uk.tzf", bytes: 33_400_935, sha256: "5215d4e6c90b9c119f1267862d83833ba5b6ea9c28c5df4ebefe4265e26f2f53", tongues: &[("en", vi!("Tiếng Anh")), ("ru", vi!("Tiếng Nga")), ("uk", vi!("Tiếng Ukraina"))] },
    Model { file: "vi.tzf", bytes: 36_794_068, sha256: "57435cb0ccc03aabd571b15fe550dcb5474f7abc75d4e7f541aaa7d5cf6d25fe", tongues: &[("vi", vi!("Tiếng Việt"))] },
    Model { file: "zh.tzf", bytes: 37_248_428, sha256: "533cd1ccf30fc6f4e0308dfa81f80f0323bacc51a927c1850a24e7a8e176bb59", tongues: &[("zh", vi!("Tiếng Trung"))] },
    Model { file: "yue.tzf", bytes: 39_728_127, sha256: "8e7cce5aed5c546930259bb7f0eb5073b72194c2a403775b5b30e00c32fec29e", tongues: &[("yue", vi!("Tiếng Quảng Đông"))] },
    Model { file: "ja.tzf", bytes: 38_764_152, sha256: "a45ae9ceefd835f445129186d305162ee40a2c7603b2c8bd762e4a51cbb303d7", tongues: &[("ja", vi!("Tiếng Nhật"))] },
    Model { file: "ko.tzf", bytes: 37_771_646, sha256: "90628502ceb88b0d06f7d47a0d01f2a2c5be7ff5df940050c8a58837396a24f0", tongues: &[("ko", vi!("Tiếng Hàn"))] },
    Model { file: "fr-de.tzf", bytes: 32_274_593, sha256: "bad824503ae2250abab9004e36e863746e540209e01200a2294314e185a6b226", tongues: &[("fr", vi!("Tiếng Pháp")), ("de", vi!("Tiếng Đức"))] },
    Model { file: "en-es-it-pt.tzf", bytes: 32_201_841, sha256: "7f2dcfcf16abd076769291aff538afa48ae08697c1ec69b90c7b9896f28b2e20", tongues: &[("es", vi!("Tiếng Tây Ban Nha")), ("it", vi!("Tiếng Ý")), ("pt", vi!("Tiếng Bồ Đào Nha"))] },
    Model { file: "id-ms.tzf", bytes: 31_307_736, sha256: "5f4dc3a9a59b4ffbac3dfcef3cbd487c1859cb3967f38c1400e7a85230ae7eac", tongues: &[("id", vi!("Tiếng Indonesia")), ("ms", vi!("Tiếng Mã Lai"))] },
    Model { file: "th-lo.tzf", bytes: 36_804_870, sha256: "0293cfe94a3a344c308365e348570427d6436f7bcc737da961d69eedc4c2b7d8", tongues: &[("th", vi!("Tiếng Thái")), ("lo", vi!("Tiếng Lào"))] },
    Model { file: "en-km.tzf", bytes: 30_127_841, sha256: "3c967ecf85208ef859f8610084df306b844f01a82f072aeda1413f960774d590", tongues: &[("km", vi!("Tiếng Khmer"))] },
    Model { file: "my.tzf", bytes: 35_838_550, sha256: "d0deec7b8c745e5f66424c3b98e745d300b0c5f881372a040216dfcbdffda7ce", tongues: &[("my", vi!("Tiếng Miến Điện"))] },
    Model { file: "hi-mr-ur.tzf", bytes: 31_845_582, sha256: "e3e961db0dfb0fc7508b70015280a1e7aae97d5a458840ca08b7d475e59a94ed", tongues: &[("hi", vi!("Tiếng Hindi")), ("mr", vi!("Tiếng Marathi")), ("ur", vi!("Tiếng Urdu"))] },
    Model { file: "bn.tzf", bytes: 35_834_382, sha256: "acf676cdf33b97072f83224a5af7af105f1a4d86d7e448b6a4afc5d387cba791", tongues: &[("bn", vi!("Tiếng Bengal"))] },
    Model { file: "gu-bn-pa-si-or-as.tzf", bytes: 38_290_793, sha256: "5199fb8981ed019731d7baa1b078043607814b9c10ee76f0ef741a4583d9c83d", tongues: &[("gu", vi!("Tiếng Gujarat")), ("pa", vi!("Tiếng Punjab")), ("si", vi!("Tiếng Sinhala")), ("or", vi!("Tiếng Odia")), ("as", vi!("Tiếng Assam"))] },
    Model { file: "ta-te-kn-ml.tzf", bytes: 38_749_394, sha256: "650a602c38c3472f0edc7aed79419fa059dc1b8887dc2e49e2333503add04853", tongues: &[("ta", vi!("Tiếng Tamil")), ("te", vi!("Tiếng Telugu")), ("kn", vi!("Tiếng Kannada")), ("ml", vi!("Tiếng Malayalam"))] },
    Model { file: "ar.tzf", bytes: 31_288_180, sha256: "ab77dcb6a17fd2b4b0d0ecf1534f6b1147ab28dbabcd6e5a4c4340bdd5eeb4e3", tongues: &[("ar", vi!("Tiếng Ả Rập"))] },
    Model { file: "fa.tzf", bytes: 35_815_690, sha256: "88dce8f9af55e337f325834222808017fe5764a35e5a8ac52375b4779808e71f", tongues: &[("fa", vi!("Tiếng Ba Tư"))] },
    Model { file: "he.tzf", bytes: 37_799_563, sha256: "dcda824d137c690816796803af6dfccaab82beb3a1d9387e446803b12aa2d365", tongues: &[("he", vi!("Tiếng Do Thái"))] },
    Model { file: "ku.tzf", bytes: 36_787_158, sha256: "142e1985f19571e75761fecd7d40d27d67f6c21090e4245cdebbb28205b08ae8", tongues: &[("ku", vi!("Tiếng Kurd"))] },
    Model { file: "tr-az.tzf", bytes: 31_313_496, sha256: "8c24de3262e4615cb0734a32be7ebf9e48eaddf60d9a9bfd4f95d16bb0691a78", tongues: &[("tr", vi!("Tiếng Thổ Nhĩ Kỳ")), ("az", vi!("Tiếng Azerbaijan"))] },
    Model { file: "pl-cs-sk.tzf", bytes: 31_813_763, sha256: "66ecf9a7b787e9dc77e8b1eb56357e38f309101ea8c531825b34961f8da891fd", tongues: &[("pl", vi!("Tiếng Ba Lan")), ("cs", vi!("Tiếng Séc")), ("sk", vi!("Tiếng Slovakia"))] },
    Model { file: "nl-sv-no-da-is-af.tzf", bytes: 38_278_216, sha256: "f3953e13b986071c11fc333ae6d9ca973fc0a67e9364fb5203e4ac7082e8d234", tongues: &[("nl", vi!("Tiếng Hà Lan")), ("sv", vi!("Tiếng Thụy Điển")), ("no", vi!("Tiếng Na Uy")), ("da", vi!("Tiếng Đan Mạch")), ("is", vi!("Tiếng Iceland")), ("af", vi!("Tiếng Afrikaans"))] },
    Model { file: "ro-sq.tzf", bytes: 36_809_390, sha256: "3ded1e7a2330cf38ebabbf1521d90f91ab6f3c32fbf01be009910fc190546d91", tongues: &[("ro", vi!("Tiếng Romania")), ("sq", vi!("Tiếng Albania"))] },
    Model { file: "hu-fi-et.tzf", bytes: 37_774_766, sha256: "1a9748a89206e1dd0d34111d36e9c26e6ce81118da9258287601adcaaebca353", tongues: &[("hu", vi!("Tiếng Hungary")), ("fi", vi!("Tiếng Phần Lan")), ("et", vi!("Tiếng Estonia"))] },
    Model { file: "el.tzf", bytes: 35_845_004, sha256: "d3f8672c1908d2bcc34c92ee33b32ea89deea0c0e94559b923d5b4a7f3cc2361", tongues: &[("el", vi!("Tiếng Hy Lạp"))] },
    Model { file: "bg-sr-hr-bs-sl-mk.tzf", bytes: 36_792_910, sha256: "5a0818f88129b4ca15a6e5684901329a056661d9b8b8025d69ac8bb242d9d189", tongues: &[("bg", vi!("Tiếng Bulgaria")), ("sr", vi!("Tiếng Serbia")), ("hr", vi!("Tiếng Croatia")), ("bs", vi!("Tiếng Bosnia")), ("sl", vi!("Tiếng Slovenia")), ("mk", vi!("Tiếng Macedonia"))] },
    Model { file: "lt-lv.tzf", bytes: 36_807_639, sha256: "908d833e27a77289c20ff114b9567e45836d33eb7b79af037df649906b7d6991", tongues: &[("lt", vi!("Tiếng Litva")), ("lv", vi!("Tiếng Latvia"))] },
    Model { file: "be.tzf", bytes: 36_771_925, sha256: "550c75a2e67f7d9a8f9a294a30d174ea3d4e6823035ce7905581f034c406f744", tongues: &[("be", vi!("Tiếng Belarus"))] },
    Model { file: "ka-hy.tzf", bytes: 36_813_389, sha256: "28977ea8f4dae34968e1bc8f717dc8c34773fdbad97e5991c4fa369e22e5d73b", tongues: &[("ka", vi!("Tiếng Gruzia")), ("hy", vi!("Tiếng Armenia"))] },
    Model { file: "kk-ky.tzf", bytes: 37_766_858, sha256: "9af0bc3bb49824d7c5e02a9f81118b19d5d8984af75479a8ab18e8e0ccc7bd12", tongues: &[("kk", vi!("Tiếng Kazakh")), ("ky", vi!("Tiếng Kyrgyz"))] },
    Model { file: "uz.tzf", bytes: 34_192_838, sha256: "28593eb4d94907077162a508c3953913e25ee1ae7e1c49888812e86e4a955546", tongues: &[("uz", vi!("Tiếng Uzbek"))] },
    Model { file: "tg.tzf", bytes: 36_742_394, sha256: "362f72d70df36b7c7dfeb78b440165d2c3035468dcb39eed0997aa371ebe2f69", tongues: &[("tg", vi!("Tiếng Tajik"))] },
    Model { file: "tk.tzf", bytes: 36_778_359, sha256: "17c8a03f92f6a80f3d20536fea81b685b8fe801f7b2226c767cf0f27fb27c967", tongues: &[("tk", vi!("Tiếng Turkmen"))] },
    Model { file: "tt-ba.tzf", bytes: 37_754_681, sha256: "3417ec872ce7cd9fff0935534a01d788d05b66d5c3e1b6c84f2b46d020442052", tongues: &[("tt", vi!("Tiếng Tatar")), ("ba", vi!("Tiếng Bashkir"))] },
    Model { file: "mn.tzf", bytes: 36_715_471, sha256: "4ad0c074a4996f2e7de27a96504b5967fb53dc218b1c701c7c7b34d87f50f295", tongues: &[("mn", vi!("Tiếng Mông Cổ"))] },
    Model { file: "am.tzf", bytes: 36_730_123, sha256: "51a75b6df8bdc1b1d220015c5a9849499dfe63b8e1c59b7e9d4fa5777f6bb827", tongues: &[("am", vi!("Tiếng Amhara"))] },
];

/// Mọi tiếng nghe được.
pub fn all() -> impl Iterator<Item = Tongue> {
    MODELS.iter().flat_map(|model| model.tongues.iter().map(move |&(code, name)| Tongue { code, name, model }))
}

/// Tiếng có mã này. Mã có thêm đuôi như `no-Nynorsk` thì tính theo phần đầu.
pub fn find(code: &str) -> Option<Tongue> {
    let plain = code.split(['-', '_']).next().unwrap_or(code);
    all().find(|t| t.code == plain)
}

/// Những file cần có để nghe các tiếng này. Hai tiếng chung một model thì chỉ tính một lần.
pub fn files(chosen: &[String]) -> Vec<&'static Model> {
    let mut files = vec![&GUESS, &VAD];
    for tongue in chosen.iter().filter_map(|code| find(code)) {
        if !files.contains(&tongue.model) {
            files.push(tongue.model);
        }
    }
    files
}

/// Tải các tiếng này về thì hết bao nhiêu byte.
pub fn weight(chosen: &[String]) -> u64 {
    files(chosen).iter().map(|m| m.bytes).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_tongue_is_listed_once_and_every_file_is_pinned() {
        let mut codes: Vec<_> = all().map(|t| t.code).collect();
        let many = codes.len();
        codes.sort_unstable();
        codes.dedup();
        assert_eq!(codes.len(), many);
        assert!(MODELS.iter().chain([&GUESS, &VAD]).all(|m| m.sha256.len() == 64 && m.bytes > 0));
        assert!(MODELS.iter().all(|m| m.file.ends_with(".tzf") && !m.tongues.is_empty()));
        assert!(find(FIRST).is_some());
    }

    #[test]
    fn two_tongues_of_one_model_are_downloaded_once() {
        let chosen = |codes: &[&str]| codes.iter().map(|c| String::from(*c)).collect::<Vec<_>>();
        assert_eq!(weight(&chosen(&["en"])), weight(&chosen(&["en", "ru"])));
        assert!(weight(&chosen(&["en", "vi"])) > weight(&chosen(&["en"])));
        // Mã lạ của bản app khác thì bỏ qua.
        assert_eq!(files(&chosen(&["xx"])).len(), 2);
        assert_eq!(find("no-Nynorsk").map(|t| t.code), Some("no"));
    }
}
