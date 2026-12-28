//! Chỗ đứng của mọi thứ trên desktop. Chỉ có phép tính, không đụng tới trình duyệt.
//!
//! Có hai loại tọa độ:
//! - **px thật** ([`Real`]): tính chung cho mọi màn hình. Màn hình nằm bên trái hay bên trên màn hình chính thì có số âm.
//!   Đây là thứ được cất vào máy.
//! - **px giao diện**: tính từ góc trên trái cửa sổ này, là đơn vị của CSS. Mỗi màn hình có độ phóng riêng.

use blitz_core::wire::{Corner, DeskInfo, Edge, Widget, WidgetGroup, WidgetKind};

pub type Real = (i32, i32);
type Point = (f64, f64);
/// Trái, trên, rộng, cao, px thật.
type Rect = [i32; 4];

/// Bề ngang của thanh widget, của một widget ghim, của một ghi chú chưa ai kéo cỡ, và của Zét cỡ vừa.
pub const BAR: f64 = 344.0;
pub const WIDE: f64 = 312.0;
pub const NOTE: f64 = 206.0;
pub const ZET: (f64, f64) = (102.0, 98.0);
/// Kéo nhỏ nhất thì ghi chú vẫn còn chỗ cho một dòng chữ, dấu x, và dòng việc nó đã thành.
const SMALL: Point = (130.0, 108.0);
/// Ô góc màn hình: giữ chuột trong đó thì thanh mở.
const HOT: f64 = 30.0;
/// Chuột phải ra khỏi thanh quá chừng này mới tính là đã rời.
const PAST: f64 = 16.0;
/// Thả sang màn hình khác thì giữ cách đáy của nó chừng này, px thật. Widget nào cũng được vẽ cao hơn mức đó, nên không ai
/// thấy khác, mà chỗ cất đi không rơi vào taskbar bên đó.
const LIFT: i32 = 150;
/// Thẻ con của widget đang thu nhỏ cao chừng này.
pub const MINI: f64 = 46.0;
/// Widget Hôm nay: phần không phải danh sách cộng một khoảng thở dưới đáy màn, và danh sách ngắn nhất trước khi thôi thu lại.
pub const TODAY: Point = (134.0, 132.0);
/// Bề ngang của thanh công cụ trên ghi chú, và chỗ nó cần phía trên.
const TOOLS: Point = (464.0, 84.0);
/// Zét chưa ai dời thì đứng cách mép phải chừng này.
const ZET_HOME: f64 = 56.0;
/// Thả Zét cách sàn chưa tới chừng này thì nó đứng hẳn xuống sàn.
const STEP: f64 = 28.0;
/// Từ Zét tới thứ nổi lên cạnh nó.
pub const AIR: f64 = 22.0;
/// Thứ nổi lên hay trượt ra thì cách mép màn hình chừng này.
pub const EDGE: f64 = 8.0;

/// Cái tai của thứ nép vào mép: dày bao nhiêu, và dài bao nhiêu ở mép dựng đứng, mép nằm ngang.
const THICK: f64 = 42.0;
const LONG: Point = (72.0, 86.0);
/// Hai cái tai cạnh nhau cách nhau chừng này.
const APART: f64 = 6.0;
/// Tai cách góc màn hình ít nhất chừng này, để chừa ô góc mở thanh widget.
const AWAY: f64 = 36.0;
/// Đang kéo mà chuột vào gần mép chừng này thì nép.
const CLOSE: f64 = 18.0;
/// Đã nép rồi thì chuột phải ra xa chừng này mới gỡ, để không chập chờn ở ranh giới.
const LOOSE: f64 = 64.0;

/// Cửa sổ này, nhìn từ giao diện.
#[derive(Clone, Debug, PartialEq)]
pub struct Stage {
    at: Real,
    size: (i32, i32),
    scale: f64,
    pub primary: bool,
    pub low: bool,
    /// Cửa sổ, nới ra mọi phía bằng bề dày taskbar, vì không biết taskbar nằm ở mép nào. Ở mép kia thì nới thừa: thứ của
    /// một màn đã rút mà rơi đúng vào dải thừa đó sẽ hiện ở cả hai màn. Hiếm, và còn hơn là mất.
    reach: Rect,
    /// Các màn hình khác, kể cả taskbar của chúng.
    others: Vec<Rect>,
}

/// Từ một điểm tới một khung còn bao xa. Ở trong khung thì bằng 0.
fn gap([l, t, w, h]: Rect, (x, y): Real) -> i32 {
    (l - x).max(x - (l + w - 1)).max(t - y).max(y - (t + h - 1)).max(0)
}

/// Điểm nằm ngay ngoài một mép của khung, ngang với `(x, y)`.
fn beyond([l, t, w, h]: Rect, edge: Edge, (x, y): Real) -> Real {
    match edge {
        Edge::Left => (l - 2, y),
        Edge::Right => (l + w + 1, y),
        Edge::Top => (x, t - 2),
        Edge::Bottom => (x, t + h + 1),
    }
}

/// Chỗ đứng để viết vào CSS.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Spot {
    Left(f64, f64),
    /// Tính từ mép phải.
    Right(f64, f64),
}

impl Spot {
    pub fn css(self) -> String {
        match self {
            Spot::Left(x, y) => format!("left: {x}px; top: {y}px"),
            Spot::Right(r, y) => format!("right: {r}px; top: {y}px"),
        }
    }

    /// Nhích lên cho đỉnh không thấp hơn `most`.
    pub fn at_most(self, most: f64) -> Spot {
        match self {
            Spot::Left(x, y) => Spot::Left(x, y.min(most).max(4.0)),
            Spot::Right(r, y) => Spot::Right(r, y.min(most).max(4.0)),
        }
    }

    pub fn top(self) -> f64 {
        let (Spot::Left(_, y) | Spot::Right(_, y)) = self;
        y
    }
}

/// Chỗ nép vào mép màn hình: cái tai nằm đâu, và khối lớn trượt ra ở đâu.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Nook {
    pub edge: Edge,
    /// Giữa cái tai, tính dọc theo mép.
    mid: f64,
    /// Cỡ của màn hình.
    screen: Point,
}

impl Nook {
    fn long(edge: Edge) -> f64 {
        if edge.is_side() { LONG.0 } else { LONG.1 }
    }

    /// Mép này dài bao nhiêu.
    fn length(&self) -> f64 {
        if self.edge.is_side() { self.screen.1 } else { self.screen.0 }
    }

    /// Khoảng mà giữa cái tai được nằm trong đó.
    fn range(&self) -> Point {
        let gap = AWAY + Nook::long(self.edge) / 2.0;
        (gap, (self.length() - gap).max(gap))
    }

    /// Khung của cái tai.
    pub fn tab_css(&self) -> String {
        let (from, long, edge) = (self.mid - Nook::long(self.edge) / 2.0, Nook::long(self.edge), self.edge.as_str());
        match self.edge.is_side() {
            true => format!("{edge}: 0; top: {from}px; width: {THICK}px; height: {long}px"),
            false => format!("{edge}: 0; left: {from}px; width: {long}px; height: {THICK}px"),
        }
    }

    /// Nép vào mép dựng đứng ở nửa dưới màn thì khối lớn thẳng đáy với cái tai rồi cao dần lên, để không rơi khỏi màn.
    fn grows_up(&self) -> bool {
        self.edge.is_side() && self.mid > self.length() / 2.0
    }

    /// Mép trái của khối rộng `wide` khi nép vào mép nằm ngang.
    fn left(&self, wide: f64) -> f64 {
        (self.mid - wide / 2.0).min(self.length() - wide - EDGE).max(EDGE).round()
    }

    /// Khung của khối lớn lúc trượt ra. Nó sát tận mép màn, vì chuột vừa ở cái tai: hở một khoảng là chuột rơi ra ngoài.
    pub fn out_css(&self, wide: f64) -> String {
        let (edge, half) = (self.edge.as_str(), LONG.0 / 2.0);
        match self.edge.is_side() {
            true if self.grows_up() => {
                format!("{edge}: 0; bottom: {}px; width: {wide}px; padding-{edge}: {EDGE}px", self.length() - self.mid - half)
            }
            true => format!("{edge}: 0; top: {}px; width: {wide}px; padding-{edge}: {EDGE}px", self.mid - half),
            false => format!("{edge}: 0; left: {}px; width: {wide}px; padding-{edge}: {EDGE}px", self.left(wide)),
        }
    }

    /// Đẩy khối lớn khuất hẳn sau mép. Quá thân nó một chút, vì ghi chú nghiêng thì góc còn thò ra.
    pub fn hide_css(&self) -> &'static str {
        match self.edge {
            Edge::Left => "translateX(-116%)",
            Edge::Right => "translateX(116%)",
            Edge::Top => "translateY(-116%)",
            Edge::Bottom => "translateY(116%)",
        }
    }

    /// Đẩy cái tai khuất sau mép, lúc khối lớn đang ở ngoài.
    pub fn duck_css(&self) -> &'static str {
        match self.edge {
            Edge::Left => "translateX(-100%)",
            Edge::Right => "translateX(100%)",
            Edge::Top => "translateY(-100%)",
            Edge::Bottom => "translateY(100%)",
        }
    }

    /// Góc trên trái của khối lớn cỡ `wide` x `tall`.
    pub fn corner(&self, (wide, tall): Point) -> Point {
        let (w, h) = self.screen;
        let y = if self.grows_up() { self.mid + LONG.0 / 2.0 - tall } else { self.mid - LONG.0 / 2.0 };
        match self.edge {
            Edge::Left => (EDGE, y),
            Edge::Right => (w - EDGE - wide, y),
            Edge::Top => (self.left(wide), EDGE),
            Edge::Bottom => (self.left(wide), h - EDGE - tall),
        }
    }

    /// Khối lớn được cao tới đâu.
    pub fn room(&self) -> f64 {
        match self.edge.is_side() {
            true if self.grows_up() => self.mid + LONG.0 / 2.0,
            true => self.length() - (self.mid - LONG.0 / 2.0),
            false => self.screen.1 - EDGE,
        }
    }

    /// Nhấc một cái tai lên rồi kéo ra xa: cầm vào khối lớn ở chỗ nào để nó hiện ra ngay bên mép, dưới con chuột.
    pub fn grip(&self, wide: f64) -> Point {
        match self.edge {
            Edge::Left => (LOOSE - EDGE, 24.0),
            Edge::Right => (wide - LOOSE + EDGE, 24.0),
            Edge::Top | Edge::Bottom => (wide / 2.0, 24.0),
        }
    }

    /// Chuột ở `p` thì lệch bao nhiêu so với giữa cái tai, dọc theo mép.
    pub fn slip(&self, p: Point) -> f64 {
        self.mid - along(self.edge, p)
    }
}

/// Phần của một điểm chạy dọc theo mép.
fn along(edge: Edge, (x, y): Point) -> f64 {
    if edge.is_side() { y } else { x }
}

/// Nhiều cái tai trên cùng một mép thì dạt ra cho khỏi đè lên nhau, vẫn giữ đúng thứ tự người dùng đã đặt.
pub fn line_up(nooks: &mut [Nook]) {
    for edge in Edge::ALL {
        let mut row: Vec<&mut Nook> = nooks.iter_mut().filter(|n| n.edge == edge).collect();
        row.sort_by(|a, b| a.mid.total_cmp(&b.mid));
        let Some((least, most)) = row.first().map(|n| n.range()) else { continue };
        let step = Nook::long(edge) + APART;
        let mut next = least;
        for n in &mut row {
            n.mid = n.mid.max(next);
            next = n.mid + step;
        }
        // Dồn quá đáy thì đẩy ngược lên. Mép không đủ chỗ cho tất cả thì những cái trên cùng đành đè lên nhau.
        let mut last = most;
        for n in row.iter_mut().rev() {
            n.mid = n.mid.min(last).max(least);
            last = n.mid - step;
        }
    }
}

/// Thứ đang được kéo, theo px giao diện.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Haul {
    /// Con chuột.
    pub cursor: Point,
    /// Góc trên trái và cỡ của khối đang kéo. Khối tự thu ngắn khi xuống gần đáy màn thì đây là cỡ sau khi đã thu.
    pub corner: Point,
    pub size: Point,
    /// Đang nép vào mép nào, và chuột phải cách mép đó bao xa mới gỡ ra.
    pub held: Option<(Edge, f64)>,
}

/// Chỗ của một widget chưa ai dời: cách mép phải và mép trên bao nhiêu. `rows` là số dòng của widget Habit khi nó cũng
/// đang ở chỗ mặc định, để đồng hồ bên dưới không bị nó đè.
pub fn home(kind: WidgetKind, rows: usize) -> Point {
    match kind {
        WidgetKind::Habit => (364.0, 28.0),
        WidgetKind::Pomo => (364.0, 230.0 + rows.saturating_sub(1) as f64 * 116.0),
        // Cạnh hai cột widget nhỏ. Màn hẹp thì nó lùi vào trong màn.
        WidgetKind::Isle => (700.0, 28.0),
        WidgetKind::Now => (700.0, 10.0),
        _ if kind.group() == WidgetGroup::Main => (28.0, 28.0),
        // Bật vài cái liền nhau thì chúng lệch dần, để cái nào cũng còn thấy đầu đề mà kéo ra.
        _ => {
            let nth = WidgetKind::ALL.iter().position(|k| *k == kind).unwrap_or_default();
            (364.0 + (nth % 4) as f64 * 40.0, 40.0 + (nth % 9) as f64 * 52.0)
        }
    }
}

/// Bề ngang của một widget ghim. `fold` là đang thu nhỏ thành thẻ con.
pub fn wide(kind: WidgetKind, fold: bool) -> f64 {
    let (open, small) = match kind {
        WidgetKind::Now => (480.0, 260.0),
        WidgetKind::Resume => (350.0, 260.0),
        WidgetKind::Pile => (350.0, 260.0),
        WidgetKind::Three => (350.0, 190.0),
        WidgetKind::Free => (350.0, 220.0),
        WidgetKind::Flow => (330.0, 170.0),
        WidgetKind::Day => (520.0, 300.0),
        WidgetKind::Soon => (206.0, 206.0),
        WidgetKind::Days => (370.0, 256.0),
        WidgetKind::Pace => (360.0, 290.0),
        WidgetKind::Park => (410.0, 220.0),
        WidgetKind::Log => (390.0, 230.0),
        WidgetKind::Shelf => (420.0, 200.0),
        WidgetKind::Month => (330.0, 200.0),
        WidgetKind::Board => (350.0, 240.0),
        WidgetKind::Mate => (214.0, 214.0),
        WidgetKind::Sound => (350.0, 230.0),
        WidgetKind::Music => (380.0, 220.0),
        WidgetKind::Done => (340.0, 200.0),
        WidgetKind::Jar => (270.0, 220.0),
        WidgetKind::Old => (370.0, 260.0),
        WidgetKind::Close => (400.0, 220.0),
        WidgetKind::Year => (716.0, 268.0),
        WidgetKind::Weeks => (716.0, 268.0),
        WidgetKind::Photo => (260.0, 260.0),
        WidgetKind::Week => (380.0, 220.0),
        WidgetKind::Dice => (250.0, 220.0),
        WidgetKind::Flash => (330.0, 220.0),
        WidgetKind::Codes => (330.0, 220.0),
        WidgetKind::Isle => (super::isle::OUTER.0, 206.0),
        _ => (WIDE, WIDE),
    };
    if fold { small } else { open }
}

/// Như [`wide`], theo cài đặt đang có: dây ba tấm của Khung ảnh dài hơn khung một tấm.
pub fn wide_now(w: &Widget) -> f64 {
    let string = w.kind == WidgetKind::Photo && w.options.row && !w.fold;
    if string { 440.0 } else { wide(w.kind, w.fold) }
}

/// Widget mở ra cao chừng bao nhiêu, để đứng ở sát đáy màn thì cả khối nhích lên cho đủ chỗ. 0 là không cần nhích.
pub fn tall(kind: WidgetKind, fold: bool) -> f64 {
    if fold {
        return MINI;
    }
    match kind {
        WidgetKind::Now => 76.0,
        WidgetKind::Day | WidgetKind::Music => 120.0,
        WidgetKind::Soon | WidgetKind::Mate => 180.0,
        WidgetKind::Days | WidgetKind::Old => 230.0,
        WidgetKind::Dice => 270.0,
        WidgetKind::Resume | WidgetKind::Three | WidgetKind::Free | WidgetKind::Flow => 250.0,
        WidgetKind::Pace | WidgetKind::Park | WidgetKind::Shelf | WidgetKind::Pile | WidgetKind::Year => 290.0,
        WidgetKind::Log | WidgetKind::Board | WidgetKind::Sound | WidgetKind::Done | WidgetKind::Jar => 340.0,
        WidgetKind::Month | WidgetKind::Weeks | WidgetKind::Photo | WidgetKind::Codes => 390.0,
        WidgetKind::Close => 430.0,
        WidgetKind::Week | WidgetKind::Flash => 340.0,
        WidgetKind::Isle => super::isle::OUTER.1,
        _ => 0.0,
    }
}

impl Stage {
    /// `bars` là taskbar chiếm bao nhiêu bề ngang và bề dọc, so với phần còn lại của màn hình, ví dụ `(0.0, 0.05)`.
    pub fn new(info: &DeskInfo, bars: Point) -> Stage {
        let (at, size) = (info.at, (info.size.0 as i32, info.size.1 as i32));
        let scale = if info.scale > 0.0 { info.scale } else { 1.0 };
        // Trình duyệt làm tròn các số này tới một px giao diện, nên nới thêm chừng đó.
        let thick = |side: i32, bar: f64| if bar > 0.0 { (side as f64 * bar + scale).ceil() as i32 } else { 0 };
        let (x, y) = (thick(size.0, bars.0), thick(size.1, bars.1));
        Stage {
            at,
            size,
            scale,
            primary: info.primary,
            low: info.low,
            reach: [at.0 - x, at.1 - y, size.0 + 2 * x, size.1 + 2 * y],
            others: info.others.clone(),
        }
    }

    pub fn w(&self) -> f64 {
        self.size.0 as f64 / self.scale
    }

    pub fn h(&self) -> f64 {
        self.size.1 as f64 / self.scale
    }

    pub fn to_ui(&self, (x, y): Real) -> Point {
        ((x - self.at.0) as f64 / self.scale, (y - self.at.1) as f64 / self.scale)
    }

    pub fn to_real(&self, (x, y): Point) -> Real {
        (self.at.0 + (x * self.scale).round() as i32, self.at.1 + (y * self.scale).round() as i32)
    }

    /// Điểm này nằm trên một màn hình khác.
    fn elsewhere(&self, at: Real) -> bool {
        self.others.iter().any(|r| gap(*r, at) == 0)
    }

    /// Cửa sổ này có phải là nơi vẽ thứ đứng ở `at` không. Màn hình chính nhận mọi thứ không nằm trên màn nào: thứ chưa có
    /// chỗ, và thứ từng nằm trên màn hình đã rút ra. Cắm lại thì chúng về chỗ cũ, vì chỗ đó vẫn được nhớ.
    pub fn owns(&self, at: Option<Real>) -> bool {
        at.map_or(self.primary, |at| !self.elsewhere(at) && (self.primary || gap(self.reach, at) == 0))
    }

    /// Kéo một thứ rộng `wide` về trong màn: góc trên trái luôn ở trong cửa sổ, vì đó là điểm quyết định cửa sổ nào vẽ
    /// nó. Mép phải và mép dưới được ra ngoài một phần, miễn là còn chỗ để cầm kéo vào.
    pub fn keep(&self, (x, y): Point, wide: f64) -> Point {
        let x = x.min(self.w() - wide / 2.0).max(0.0);
        let y = y.min(self.h() - 110.0).max(4.0);
        (x.round(), y.round())
    }

    /// Thẻ con vừa mở ra thành khối rộng `wide`: lùi vào cho cả khối nằm trong màn.
    pub fn whole(&self, at: Real, wide: f64) -> Real {
        let (x, y) = self.to_ui(at);
        self.to_real((x.min(self.w() - wide - EDGE).max(0.0), y))
    }

    /// Chỗ vẽ một widget. Đứng ở nửa phải thì tính từ mép phải.
    pub fn spot(&self, at: Option<Real>, (right, top): Point, wide: f64) -> Spot {
        match at {
            None => Spot::Right(right.min(self.w() - wide).max(0.0).round(), top.min(self.h() - 110.0).max(4.0)),
            Some(at) => {
                let (x, y) = self.keep(self.to_ui(at), wide);
                let right = self.w() - x - wide;
                if right < x { Spot::Right(right.round(), y) } else { Spot::Left(x, y) }
            }
        }
    }

    /// Chỗ cất đi khi thả. `cursor` là chuột, `corner` là góc trên trái của thứ đang kéo.
    ///
    /// Thả ở màn hình khác thì lấy luôn chỗ con chuột chứ không lấy `corner`, vì góc đó có thể còn nằm ở màn hình này hay
    /// ở khoảng không giữa các màn hình.
    pub fn drop_at(&self, cursor: Point, corner: Point, wide: f64) -> Real {
        let p = self.to_real(cursor);
        let near = self.others.iter().min_by_key(|r| gap(**r, p));
        match near.filter(|r| gap(**r, p) == 0 || gap(**r, p) < gap(self.reach, p)) {
            Some(&[l, t, w, h]) => (p.0.min(l + w - 1).max(l), p.1.min(t + h - LIFT).max(t)),
            None => self.to_real(self.keep(corner, wide)),
        }
    }

    // ---- Nép vào mép

    /// Con chuột cách một mép bao xa. Ra khỏi mép, xuống taskbar chẳng hạn, thì là số âm.
    fn to_edge(&self, edge: Edge, (x, y): Point) -> f64 {
        match edge {
            Edge::Left => x,
            Edge::Right => self.w() - x,
            Edge::Top => y,
            Edge::Bottom => self.h() - y,
        }
    }

    /// Ngay sau mép này, ngang chỗ con chuột, là một màn hình khác. Mép chung thì không giữ ai lại, vì kéo qua đó là để
    /// sang màn bên kia.
    fn shared(&self, edge: Edge, p: Point) -> bool {
        self.elsewhere(beyond(self.reach, edge, self.to_real(p)))
    }

    /// Thứ đang kéo mà thả ra lúc này thì nép vào mép nào. Có hai cách để nép: đưa chuột tới sát mép, hoặc đẩy quá nửa
    /// thân nó ra ngoài mép.
    pub fn catch(&self, d: &Haul) -> Option<Edge> {
        if self.elsewhere(self.to_real(d.cursor)) {
            return None;
        }
        let ((x, y), (wide, tall)) = (d.corner, d.size);
        let far = |edge| match edge {
            Edge::Left => x < -wide / 2.0,
            Edge::Right => x > self.w() - wide / 2.0,
            Edge::Top => y < -tall / 2.0,
            Edge::Bottom => y > self.h() - tall / 2.0,
        };
        let open = |edge: &Edge| !self.shared(*edge, d.cursor);
        let stays = |edge: Edge, loose: f64| self.to_edge(edge, d.cursor) < loose || far(edge);
        if let Some((edge, _)) = d.held.filter(|(edge, loose)| open(edge) && stays(*edge, *loose)) {
            return Some(edge);
        }
        let near = Edge::ALL.into_iter().filter(|e| open(e) && stays(*e, CLOSE));
        near.min_by(|a, b| self.to_edge(*a, d.cursor).total_cmp(&self.to_edge(*b, d.cursor)))
    }

    /// Cầm vào khối đang trượt ra ở `p` thì phải kéo ra xa mép tới đâu mới gỡ. Không cầm ở sát mép được, nên tính từ chỗ cầm.
    pub fn loose(&self, edge: Edge, p: Point) -> f64 {
        (self.to_edge(edge, p) + LOOSE / 2.0).max(LOOSE)
    }

    /// Khoảng gỡ của thứ vừa nép vào trong lúc kéo.
    pub fn hold(edge: Edge) -> (Edge, f64) {
        (edge, LOOSE)
    }

    /// Chỗ cất đi của thứ nép vào mép. Chiều kia lấy giữa màn hình, để màn đổi độ phân giải thì điểm này vẫn nằm trong nó.
    pub fn tuck_at(&self, nook: &Nook) -> Real {
        let (w, h, mid) = (self.w() / 2.0, self.h() / 2.0, nook.mid);
        self.to_real(if nook.edge.is_side() { (w, mid) } else { (mid, h) })
    }

    /// Chỗ nép ngang với chuột. `slip` là lúc cầm thì chuột lệch bao nhiêu so với giữa cái tai, xem [`Nook::slip`].
    pub fn nook_by(&self, edge: Edge, cursor: Point, slip: f64) -> Nook {
        self.nook(edge, along(edge, cursor) + slip)
    }

    /// Chỗ nép có giữa cái tai ở `mid`.
    fn nook(&self, edge: Edge, mid: f64) -> Nook {
        let mut nook = Nook { edge, mid, screen: (self.w(), self.h()) };
        let (least, most) = nook.range();
        nook.mid = mid.min(most).max(least).round();
        nook
    }

    /// Chỗ nép đã cất trong máy.
    pub fn nook_of(&self, edge: Edge, at: Real) -> Nook {
        self.nook(edge, along(edge, self.to_ui(at)))
    }

    /// Kéo sang màn hình khác rồi thả sát một mép ngoài của nó: nép vào mép đó. Mép giáp màn hình khác thì không.
    pub fn tuck_there(&self, cursor: Point) -> Option<(Edge, Real)> {
        let (x, y) = self.to_real(cursor);
        let there = *self.others.iter().find(|r| gap(**r, (x, y)) == 0)?;
        let [l, t, w, h] = there;
        let close = (CLOSE * self.scale) as i32;
        let far = |edge: Edge| match edge {
            Edge::Left => x - l,
            Edge::Right => l + w - 1 - x,
            Edge::Top => y - t,
            Edge::Bottom => t + h - 1 - y,
        };
        let open = |edge: &Edge| {
            let at = beyond(there, *edge, (x, y));
            !self.elsewhere(at) && gap(self.reach, at) > 0
        };
        let edge = Edge::ALL.into_iter().filter(|e| far(*e) < close && open(e)).min_by_key(|e| far(*e))?;
        Some((edge, if edge.is_side() { (l + w / 2, y) } else { (x, t + h / 2) }))
    }

    /// Chỗ mặc định của một widget ghim từ thanh của cửa sổ này. Màn hình chính thì để trống, cho nó tự tính theo mép phải.
    pub fn home_at(&self, (right, top): Point, wide: f64) -> Option<Real> {
        (!self.primary).then(|| self.to_real(self.keep((self.w() - right - wide, top), wide)))
    }

    /// Chỗ trống cho ghi chú thứ `n`, rộng `wide`, dán ra từ thanh: cạnh thanh, lệch dần để không đè khít lên nhau.
    pub fn free(&self, n: usize, corner: Corner, wide: f64) -> Point {
        let step = (n % 4) as f64;
        let x = BAR + 40.0 + step * 34.0;
        let x = if corner.is_right() { self.w() - x - wide } else { x };
        self.keep((x, 96.0 + step * 46.0), wide)
    }

    /// Chỗ cho thanh công cụ của ghi chú rộng `wide` có góc trên trái ở `(x, y)`.
    pub fn tools(&self, (x, y): Point, wide: f64) -> Tools {
        Tools { under: y < TOOLS.1, back: x + TOOLS.0 > self.w() && x + wide > TOOLS.0, low: self.h() - TOOLS.1 - y }
    }

    /// Đang kéo góc dưới phải của ghi chú có góc trên trái ở `(x, y)` tới cỡ này: không nhỏ quá mức đọc được, và góc đang
    /// cầm không ra khỏi màn.
    pub fn stretch(&self, (x, y): Point, (wide, tall): Point) -> Point {
        (wide.min(self.w() - EDGE - x).max(SMALL.0).round(), tall.min(self.h() - EDGE - y).max(SMALL.1).round())
    }

    /// Cỡ đã cất của một ghi chú, co lại cho vừa màn này. `room` là chỗ nó đứng cho cao tới đâu.
    pub fn fit(&self, (wide, tall): Point, room: f64) -> Point {
        (wide.min(self.w() - EDGE).max(SMALL.0), tall.min(room - EDGE).max(SMALL.1))
    }

    // ---- Thanh widget

    /// Khoảng cách tới hai mép có góc nóng.
    fn to_corner(&self, corner: Corner, (x, y): Point) -> Point {
        let dx = if corner.is_right() { self.w() - x } else { x };
        let dy = if corner.is_bottom() { self.h() - y } else { y };
        (dx, dy)
    }

    /// Chuột đang ở ô góc. Nằm trên taskbar cạnh đó cũng tính, vì đó mới là góc thật của màn hình. Đã sang màn hình bên
    /// cạnh thì không.
    pub fn in_corner(&self, corner: Corner, p: Point) -> bool {
        let (dx, dy) = self.to_corner(corner, p);
        dx < HOT && dy < HOT && !self.elsewhere(self.to_real(p))
    }

    /// Chuột đang ở trên thanh.
    pub fn over_bar(&self, corner: Corner, p: Point) -> bool {
        (0.0..BAR).contains(&self.to_corner(corner, p).0) && !self.elsewhere(self.to_real(p))
    }

    /// Chuột đã rời hẳn khỏi thanh, kể cả khi nó sang màn hình bên cạnh. Xuống taskbar ngay dưới thanh thì chưa.
    pub fn left_bar(&self, corner: Corner, p: Point) -> bool {
        let dx = self.to_corner(corner, p).0;
        let past = dx < -PAST || p.1 < -PAST || p.1 > self.h() + PAST;
        dx > BAR + PAST || (past && self.elsewhere(self.to_real(p)))
    }

    // ---- Zét. Chỗ của nó là điểm giữa hai bàn chân: nó to hay nhỏ thì chân vẫn đứng đúng một chỗ.

    /// Chỗ đứng đã cất, hoặc góc phải dưới khi chưa ai dời.
    pub fn zet(&self, at: Option<Real>, size: Point) -> Point {
        let home = (self.w() - ZET_HOME - size.0 / 2.0, self.h());
        self.keep_zet(at.map_or(home, |(x, y)| self.to_ui((x, y + 1))), size)
    }

    /// Giữ Zét nằm trọn trong cửa sổ.
    pub fn keep_zet(&self, (x, y): Point, (wide, tall): Point) -> Point {
        let x = x.min(self.w() - wide / 2.0).max(wide / 2.0).round();
        (x, if y > self.h() - STEP { self.h() } else { y.max(tall).round() })
    }

    /// Đang đứng trên sàn, tức là ngay trên taskbar.
    pub fn on_floor(&self, (_, y): Point) -> bool {
        y >= self.h()
    }

    /// Chỗ cất đi. Lấy điểm cao hơn chân một px, để đứng trên sàn thì vẫn thuộc về màn hình này.
    fn zet_at(&self, feet: Point) -> Real {
        let (x, y) = self.to_real(feet);
        (x, y - 1)
    }

    /// Chỗ cất đi khi thả. Con chuột đã sang màn hình khác thì Zét sang theo; cửa sổ bên đó tự kéo nó vào trọn trong màn.
    pub fn drop_zet(&self, cursor: Point, feet: Point, size: Point) -> Real {
        let p = self.to_real(cursor);
        let near = self.others.iter().min_by_key(|r| gap(**r, p));
        match near.filter(|r| gap(**r, p) == 0 || gap(**r, p) < gap(self.reach, p)) {
            Some(&[l, t, w, h]) => {
                let (x, y) = self.zet_at(feet);
                (x.clamp(l, l + w - 1), y.clamp(t, t + h - 1))
            }
            None => self.zet_at(self.keep_zet(feet, size)),
        }
    }

    /// Chỗ cho một thứ rộng `wide`, cần cao `want`, nổi lên cạnh Zét: trên đầu nếu đủ chỗ, không thì phía nào rộng hơn.
    pub fn beside(&self, feet: Point, size: Point, (wide, want): Point) -> Beside {
        let above = feet.1 - size.1 - AIR - EDGE;
        let below = self.h() - feet.1 - AIR - EDGE;
        let under = above < want && below > above;
        let left = self.fit_x(feet.0 - wide / 2.0, wide);
        Beside { left, under, room: if under { below } else { above }, tail: tail(left + wide, feet.0).min(wide - 40.0) }
    }

    /// Chỗ cho một thứ rộng `wide` nằm ngang hàng với một khung đang nổi cạnh Zét, bên trái hoặc bên phải khung đó.
    pub fn next_to(&self, at: Beside, taken: f64, wide: f64) -> Beside {
        let left = at.left - wide - EDGE;
        let left = if left < EDGE { self.fit_x(at.left + taken + EDGE, wide) } else { left };
        Beside { left, tail: 0.0, ..at }
    }

    /// Chỗ cho câu Zét nói, rộng nhất 300 px: thường ở trên đầu và chìa sang trái, hết chỗ thì sang phía kia.
    pub fn say(&self, feet: Point, size: Point) -> Say {
        let (left, right) = (feet.0 - size.0 / 2.0, self.w() - feet.0 - size.0 / 2.0);
        let flip = left + size.0 + right.min(16.0 + EDGE) - EDGE < SAY.0;
        let off = (if flip { left } else { right } - EDGE).min(16.0);
        Say { flip, under: feet.1 - size.1 < SAY.1, off: -off, tail: (off + size.0 / 2.0 - 13.0).round() }
    }

    /// Menu mở ở con chuột: mép trái, mép trên. Không đủ chỗ phía dưới thì mở lên trên.
    pub fn menu(&self, (x, y): Point, (wide, tall): Point) -> Point {
        let y = if y + tall + EDGE > self.h() { y - tall } else { y };
        (self.fit_x(x, wide), y.min(self.h() - tall - EDGE).max(EDGE).round())
    }

    /// Mép trái gần `x` nhất mà thứ rộng `wide` vẫn nằm trọn trong màn.
    pub fn fit_x(&self, x: f64, wide: f64) -> f64 {
        x.min(self.w() - wide - EDGE).max(EDGE).round()
    }
}

/// Thanh công cụ của một ghi chú nằm ở đâu.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tools {
    /// Nằm dưới ghi chú, vì phía trên không còn chỗ.
    pub under: bool,
    /// Thẳng mép phải ghi chú, vì bên phải không còn chỗ.
    pub back: bool,
    /// Khi nằm dưới, đỉnh của nó thấp nhất được tới đâu, tính từ đỉnh ghi chú. Ghi chú cao gần hết màn thì nó đè lên giấy.
    pub low: f64,
}

/// Một thứ nổi lên cạnh Zét.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Beside {
    /// Mép trái, tính từ mép trái cửa sổ.
    pub left: f64,
    /// Nằm dưới chân Zét chứ không phải trên đầu.
    pub under: bool,
    /// Cao nhất được bao nhiêu.
    pub room: f64,
    /// Mũi nhọn cách mép phải bao nhiêu để chỉ đúng vào Zét.
    pub tail: f64,
}

/// Câu Zét nói rộng nhất bao nhiêu, và cần bao nhiêu chỗ trên đầu nó.
const SAY: Point = (308.0, 96.0);

/// Câu Zét nói nằm ở đâu so với Zét.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Say {
    /// Chìa sang phải, và mọi số đo tính từ mép trái.
    pub flip: bool,
    /// Nằm dưới chân.
    pub under: bool,
    /// Mép của câu cách mép của Zét bao nhiêu. Âm là chìa ra ngoài.
    pub off: f64,
    pub tail: f64,
}

/// Mũi nhọn rộng 18 px, tính từ bên trong đường viền 3 px.
fn tail(right: f64, zet: f64) -> f64 {
    (right - zet - 12.0).max(14.0)
}

/// Một thẻ đang hiện trong thanh: mép trên và mép dưới, px giao diện.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Card {
    pub kind: WidgetKind,
    pub top: f64,
    pub bottom: f64,
}

/// Hai thẻ cạnh nhau trong thanh cách nhau chừng này.
const BETWEEN: f64 = 10.0;

/// Kéo widget `kind` tới độ cao `y` của thanh rồi thả thì nó đứng trước widget nào (không có là xuống cuối), và vạch báo chỗ
/// nằm ở đâu. Vẫn là chỗ cũ thì không có vạch.
pub fn slot(cards: &[Card], kind: WidgetKind, y: f64) -> (Option<WidgetKind>, Option<f64>) {
    let at = cards.iter().position(|c| c.kind != kind && y < (c.top + c.bottom) / 2.0).unwrap_or(cards.len());
    let (above, below) = (cards[..at].last(), cards.get(at));
    let line = match (above, below) {
        (Some(c), _) if c.kind == kind => None,
        (_, Some(c)) => Some(c.top - BETWEEN / 2.0),
        (Some(c), None) => Some(c.bottom + BETWEEN / 2.0),
        (None, None) => None,
    };
    (below.map(|c| c.kind), line)
}

/// Góc nóng nằm ở đâu, và hình một phần tư vòng tròn xanh ở đó: vị trí, bo góc, gốc phóng to.
pub fn corner_look(corner: Corner) -> (&'static str, &'static str, &'static str) {
    match corner {
        Corner::Tl => ("left: 0; top: 0", "0 0 58px 0", "0 0"),
        Corner::Tr => ("right: 0; top: 0", "0 0 0 58px", "100% 0"),
        Corner::Bl => ("left: 0; bottom: 0", "0 58px 0 0", "0 100%"),
        Corner::Br => ("right: 0; bottom: 0", "58px 0 0 0", "100% 100%"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BAR48: i32 = 48;

    /// Một màn hình: cả khung của nó, và độ phóng. Taskbar 48 px nằm ở đáy.
    type Screen = (Rect, f64);

    /// Laptop 1920x1080 phóng 150% ở giữa, một màn 2560x1440 phóng 125% bên trái và cao hơn, một màn 1080x1920 dựng đứng
    /// phóng 100% bên phải. Màn đầu tiên là màn hình chính.
    const MAIN: Screen = ([0, 0, 1920, 1080], 1.5);
    const LEFT: Screen = ([-2560, -300, 2560, 1440], 1.25);
    const RIGHT: Screen = ([1920, -500, 1080, 1920], 1.0);

    /// Mỗi màn hình đang cắm có một cửa sổ, như phần nền xếp.
    fn plug<const N: usize>(screens: [Screen; N]) -> [Stage; N] {
        std::array::from_fn(|i| {
            let ([l, t, w, h], scale) = screens[i];
            let others = screens.iter().enumerate().filter(|(j, _)| *j != i).map(|(_, s)| s.0).collect();
            let size = (w as u32, (h - BAR48) as u32);
            let info = DeskInfo { primary: i == 0, at: (l, t), size, scale, low: false, others };
            Stage::new(&info, (0.0, BAR48 as f64 / size.1 as f64))
        })
    }

    fn desk() -> [Stage; 3] {
        plug([MAIN, LEFT, RIGHT])
    }

    /// Một màn hình duy nhất, `size` là vùng làm việc.
    fn stage((w, h): (i32, i32), scale: f64) -> Stage {
        let [s] = plug([([0, 0, w, h + BAR48], scale)]);
        s
    }

    fn drawn_by(screens: &[Stage], at: Real) -> Vec<usize> {
        screens.iter().enumerate().filter(|(_, s)| s.owns(Some(at))).map(|(i, _)| i).collect()
    }

    fn owner(at: Real) -> Vec<usize> {
        drawn_by(&desk(), at)
    }

    #[test]
    fn new_widgets_never_land_right_on_top_of_each_other() {
        let new: Vec<_> = WidgetKind::ALL.into_iter().filter(|k| k.group() != WidgetGroup::Main && !k.is_fixed()).collect();
        for (i, a) in new.iter().enumerate() {
            for b in &new[i + 1..] {
                let ((x1, y1), (x2, y2)) = (home(*a, 1), home(*b, 1));
                assert!((x1 - x2).abs() >= 30.0 || (y1 - y2).abs() >= 44.0, "{a:?} đè lên {b:?}");
            }
        }
    }

    #[test]
    fn a_folded_card_opens_fully_inside_the_screen() {
        let [main] = plug([MAIN]);
        // Thẻ con nằm sát mép phải của màn rộng 1280 px giao diện.
        let at = main.to_real((1100.0, 300.0));
        let (x, y) = main.to_ui(main.whole(at, wide(WidgetKind::Sound, false)));
        assert!(x + wide(WidgetKind::Sound, false) <= main.w() && x > 800.0);
        assert_eq!(y, 300.0);
        // Còn đủ chỗ thì đứng yên.
        let at = main.to_real((200.0, 300.0));
        assert_eq!(main.whole(at, 350.0), at);
    }

    #[test]
    fn a_folded_widget_is_never_wider_than_the_open_one() {
        for kind in WidgetKind::ALL {
            assert!(wide(kind, true) <= wide(kind, false), "{kind:?}");
            assert!(tall(kind, true) == MINI);
        }
    }

    #[test]
    fn a_spot_survives_the_trip_to_real_pixels_and_back() {
        for s in desk() {
            for p in [(0.0, 4.0), (17.0, 33.0), (123.0, 456.0), (301.0, 577.0)] {
                assert_eq!(s.keep(s.to_ui(s.to_real(p)), 206.0), p, "{s:?}");
            }
        }
    }

    #[test]
    fn every_point_of_the_desktop_belongs_to_exactly_one_window() {
        assert_eq!(owner((0, 0)), [0]);
        assert_eq!(owner((-1, 0)), [1]);
        assert_eq!(owner((-2560, -300)), [1]);
        assert_eq!(owner((1919, 500)), [0]);
        assert_eq!(owner((1920, 500)), [2]);
        assert_eq!(owner((2999, -500)), [2]);
        // Trên taskbar vẫn là màn hình đó, tới tận hàng px cuối cùng.
        assert_eq!(owner((-100, 1130)), [1]);
        assert_eq!(owner((-100, 1139)), [1]);
        assert_eq!(owner((2500, 1419)), [2]);
        // Ngoài mọi màn hình thì màn chính nhận.
        assert_eq!(owner((-4000, 0)), [0]);
        assert_eq!(owner((500, -10)), [0]);
        assert_eq!(owner((9000, 9000)), [0]);
    }

    #[test]
    fn unplugging_one_of_three_screens_sends_its_things_to_the_primary() {
        // Rút màn dựng đứng bên phải, còn hai màn: thứ của nó về màn chính, thứ của màn bên trái ở yên.
        let two = plug([MAIN, LEFT]);
        for at in [(1920, 500), (2500, 100), (2990, -500), (2100, 1200)] {
            assert_eq!((owner(at), drawn_by(&two, at)), (vec![2], vec![0]), "{at:?}");
            let (x, y) = two[0].keep(two[0].to_ui(at), WIDE);
            assert!((0.0..two[0].w()).contains(&x) && (0.0..two[0].h()).contains(&y), "{at:?}");
        }
        for at in [(-2560, -300), (-1, 0), (-1300, 700), (-100, 1130)] {
            assert_eq!((owner(at), drawn_by(&two, at)), (vec![1], vec![1]), "{at:?}");
        }
        // Rút màn bên trái, tọa độ âm.
        let two = plug([MAIN, RIGHT]);
        for at in [(-2560, -300), (-1300, 700), (-60, 1000)] {
            assert_eq!(drawn_by(&two, at), [0], "{at:?}");
        }
        assert_eq!(drawn_by(&two, (2500, 100)), [1]);
        // Rút nốt, rồi cắm lại cả ba: ai về chỗ nấy, vì chỗ cất đi không bị sửa.
        assert_eq!(drawn_by(&plug([MAIN]), (-1300, 700)), [0]);
        assert_eq!(owner((-1300, 700)), [1]);
    }

    #[test]
    fn a_grid_over_the_whole_desktop_is_drawn_once_whatever_is_plugged_in() {
        let all = |screens: &[Stage]| {
            for x in (-2600..3100).step_by(37) {
                for y in (-520..1460).step_by(29) {
                    let home = [MAIN, LEFT, RIGHT].iter().any(|s| gap(s.0, (x, y)) == 0);
                    let by = drawn_by(screens, (x, y));
                    assert!(!by.is_empty() && (!home || by.len() == 1), "{:?} {by:?}", (x, y));
                }
            }
        };
        all(&desk());
        all(&plug([MAIN, LEFT]));
        all(&plug([MAIN, RIGHT]));
        all(&plug([MAIN]));
    }

    #[test]
    fn a_taskbar_on_top_of_a_second_screen_still_belongs_to_it() {
        // Vùng làm việc của màn bên trái bắt đầu dưới taskbar 60 px.
        let info = DeskInfo { at: (-2560, -240), size: (2560, 1380), scale: 1.25, others: vec![MAIN.0], ..DeskInfo::default() };
        let left = Stage::new(&info, (0.0, 60.0 / 1380.0));
        let main = DeskInfo { primary: true, size: (1920, 1032), scale: 1.5, others: vec![LEFT.0], ..DeskInfo::default() };
        let main = Stage::new(&main, (0.0, 48.0 / 1032.0));
        let at = main.drop_at((-600.0, -200.0), (-700.0, -220.0), WIDE);
        assert_eq!(at, (-900, -300));
        assert!(left.owns(Some(at)) && !main.owns(Some(at)));
    }

    #[test]
    fn a_widget_nobody_moved_stands_on_the_primary_screen_by_its_right_edge() {
        let [main, left, _] = desk();
        assert!(main.owns(None) && !left.owns(None));
        assert_eq!(main.spot(None, home(WidgetKind::Today, 1), WIDE), Spot::Right(28.0, 28.0));
        assert_eq!(main.spot(None, home(WidgetKind::Pomo, 1), WIDE), Spot::Right(364.0, 230.0));
        // Habit có hai dòng thì đồng hồ xuống thấp hơn.
        assert_eq!(home(WidgetKind::Pomo, 2).1, 346.0);
    }

    #[test]
    fn default_spots_stay_inside_a_small_screen() {
        // Laptop 1920x1080, phóng 125%, chữ Windows 120%, và cửa sổ nhỏ nhất mà app còn chạy.
        for (size, scale) in [((1920, 1032), 1.5), ((1000, 620), 1.0)] {
            let s = stage(size, scale);
            for (kind, tall) in [(WidgetKind::Today, 262.0), (WidgetKind::Habit, 176.0), (WidgetKind::Pomo, 140.0)] {
                let Spot::Right(right, y) = s.spot(None, home(kind, 1), WIDE) else { panic!("{kind:?}") };
                assert!(right + WIDE <= s.w() && y + tall <= s.h(), "{kind:?} {size:?}");
            }
        }
    }

    #[test]
    fn a_widget_in_the_right_half_is_measured_from_the_right() {
        let s = stage((1440, 900), 1.0);
        assert_eq!(s.spot(Some((1042, 118)), (0.0, 0.0), WIDE), Spot::Right(86.0, 118.0));
        assert_eq!(s.spot(Some((176, 74)), (0.0, 0.0), WIDE), Spot::Left(176.0, 74.0));
        assert_eq!(Spot::Right(86.0, 118.0).css(), "right: 86px; top: 118px");
        // Mở bảng chọn ở sát đáy thì cả khối nhích lên, còn chỗ thì đứng yên.
        assert_eq!(Spot::Right(86.0, 700.0).at_most(500.0), Spot::Right(86.0, 500.0));
        assert_eq!(Spot::Left(86.0, 118.0).at_most(500.0), Spot::Left(86.0, 118.0));
    }

    #[test]
    fn dragging_cannot_push_a_widget_out_of_reach() {
        let s = stage((1920, 1032), 1.5);
        assert_eq!(s.keep((-500.0, -500.0), WIDE), (0.0, 4.0));
        assert_eq!(s.keep((5000.0, 5000.0), WIDE), (1280.0 - 156.0, 688.0 - 110.0));
    }

    #[test]
    fn a_smaller_screen_pulls_everything_back_in() {
        // Ghim ở góc dưới màn 2560x1440, rồi máy chỉ còn màn laptop.
        let s = stage((1920, 1032), 1.5);
        for at in [(2400, 1300), (-2000, -200), (1900, 1070)] {
            assert!(s.owns(Some(at)));
            let (x, y) = s.keep(s.to_ui(at), NOTE);
            assert!((0.0..s.w()).contains(&x) && (0.0..s.h()).contains(&y), "{at:?}");
        }
    }

    #[test]
    fn dropping_on_the_same_screen_keeps_the_grip() {
        let [_, left, _] = desk();
        // Cầm cách góc 100, 20 px giao diện, thả giữa màn hình bên trái.
        let at = left.drop_at((900.0, 400.0), (800.0, 380.0), WIDE);
        assert_eq!(at, (-2560 + 1000, -300 + 475));
        assert_eq!(left.to_ui(at), (800.0, 380.0));
    }

    #[test]
    fn dropping_on_another_screen_always_lands_inside_it() {
        let [main, left, right] = desk();
        // Từ màn chính kéo sang trái, thả sát mép phải của màn bên trái. Góc của widget đáng ra nằm xa hơn về bên trái.
        let at = main.drop_at((-10.0, 200.0), (-130.0, 176.0), WIDE);
        assert_eq!((at, owner(at)), ((-15, 300), vec![1]));
        // Thả sát mép trái của màn bên trái: góc của widget sẽ rơi ra ngoài mọi màn hình nếu tính theo chỗ cầm.
        let at = main.drop_at((-1700.0, 200.0), (-1820.0, 176.0), WIDE);
        assert_eq!(owner(at), [1]);
        // Từ màn chính sang phải: góc của widget còn ở màn chính, con chuột thì đã sang màn bên kia.
        let at = main.drop_at((1300.0, 100.0), (1180.0, 76.0), WIDE);
        assert_eq!((at, owner(at)), ((1950, 150), vec![2]));
        // Quăng xuống tận đáy màn bên trái: chỗ cất đi vẫn cao hơn taskbar của nó, và chỗ nhìn thấy thì như nhau.
        let at = main.drop_at((-600.0, 759.0), (-700.0, 740.0), WIDE);
        assert_eq!((at, owner(at)), ((-900, 990), vec![1]));
        assert_eq!(left.keep(left.to_ui(at), WIDE).1, left.keep(left.to_ui((-900, 1139)), WIDE).1);
        // Làm tròn lệch ra ngoài mép một chút thì vẫn về đúng màn có con chuột.
        assert_eq!(owner(main.drop_at((-1707.4, 200.0), (-1800.0, 180.0), WIDE)), [1]);
        // Từ màn bên trái về màn chính.
        let at = left.drop_at((2100.0, 500.0), (1980.0, 476.0), NOTE);
        assert_eq!((at, owner(at)), ((65, 325), vec![0]));
        // Màn nhận vẽ nó trọn chỗ cầm, dù con chuột sát mép phải.
        let (x, _) = right.keep(right.to_ui((2990, 0)), WIDE);
        assert_eq!(x, 1080.0 - 156.0);
    }

    #[test]
    fn dropping_on_the_taskbar_does_not_lose_the_widget() {
        let [main, ..] = desk();
        let at = main.drop_at((600.0, 700.0), (500.0, 690.0), WIDE);
        assert_eq!(owner(at), [0]);
        assert_eq!(main.to_ui(at).1, 578.0);
    }

    #[test]
    fn pinning_from_the_bar_of_a_second_screen_stays_on_that_screen() {
        let [main, left, right] = desk();
        assert_eq!(main.home_at((28.0, 28.0), WIDE), None);
        assert_eq!(owner(left.home_at((28.0, 28.0), WIDE).unwrap()), [1]);
        // Màn dựng đứng hẹp vẫn đủ chỗ.
        assert_eq!(owner(right.home_at((364.0, 230.0), WIDE).unwrap()), [2]);
    }

    #[test]
    fn notes_from_the_bar_land_beside_it_on_either_side() {
        let s = stage((1440, 900), 1.0);
        assert_eq!(s.free(0, Corner::Tl, NOTE), (384.0, 96.0));
        assert_eq!(s.free(5, Corner::Tl, NOTE), (418.0, 142.0));
        assert_eq!(s.free(0, Corner::Br, NOTE), (1440.0 - 384.0 - NOTE, 96.0));
        // Tờ đã kéo rộng ra cũng không đè lên thanh.
        assert_eq!(s.free(0, Corner::Br, 400.0), (1440.0 - 384.0 - 400.0, 96.0));
    }

    #[test]
    fn the_hot_corner_is_a_small_square_in_the_chosen_corner() {
        let s = stage((1920, 1032), 1.5);
        assert!(s.in_corner(Corner::Tl, (0.0, 0.0)) && s.in_corner(Corner::Tl, (29.0, 29.0)));
        assert!(!s.in_corner(Corner::Tl, (30.0, 5.0)));
        // Chuột lao qua góc sang màn hình bên trái thì không phải là đang giữ ở góc.
        let [main, ..] = desk();
        assert!(main.in_corner(Corner::Tl, (0.0, 5.0)) && !main.in_corner(Corner::Tl, (-1.0, 5.0)));
        assert!(!main.in_corner(Corner::Tl, (-900.0, 5.0)) && !main.in_corner(Corner::Tr, (1300.0, 5.0)));
        assert!(s.in_corner(Corner::Tr, (1279.0, 3.0)) && !s.in_corner(Corner::Tr, (3.0, 3.0)));
        // Góc dưới: cửa sổ dừng trên taskbar, con chuột thì chạm được đáy màn hình.
        assert!(s.in_corner(Corner::Bl, (0.0, 719.0)) && !s.in_corner(Corner::Bl, (0.0, 640.0)));
    }

    #[test]
    fn the_bar_is_left_only_past_its_edge() {
        let [main, ..] = desk();
        assert!(!main.left_bar(Corner::Tl, (360.0, 300.0)) && main.left_bar(Corner::Tl, (361.0, 300.0)));
        assert!(!main.left_bar(Corner::Tr, (1280.0 - 350.0, 300.0)) && main.left_bar(Corner::Tr, (900.0, 300.0)));
        // Sang màn hình bên trái cũng là rời thanh.
        assert!(main.left_bar(Corner::Tl, (-40.0, 300.0)));
        // Xuống taskbar ngay dưới thanh thì chưa.
        assert!(!main.left_bar(Corner::Tl, (100.0, 710.0)));
        // Có màn hình ngay bên dưới thì xuống đó là rời.
        let [top, _] = plug([MAIN, ([0, 1080, 1920, 1080], 1.0)]);
        assert!(top.left_bar(Corner::Tl, (100.0, 760.0)) && !top.left_bar(Corner::Tl, (100.0, 710.0)));
        assert!(main.over_bar(Corner::Tl, (343.0, 300.0)) && !main.over_bar(Corner::Tl, (-5.0, 300.0)));
    }

    #[test]
    fn a_widget_lands_where_the_line_shows() {
        use WidgetKind::{Habit, Isle, Pomo, Today};
        // Thẻ Pomodoro cao gấp mấy lần hai thẻ kia.
        let cards = [(Isle, 60.0, 160.0), (Pomo, 170.0, 570.0), (Today, 580.0, 680.0)].map(|(kind, top, bottom)| Card { kind, top, bottom });
        let at = |kind, y| slot(&cards, kind, y);
        // Kéo thẻ dưới cùng lên.
        assert_eq!([at(Today, 360.0), at(Today, 120.0), at(Today, -40.0)], [(Some(Pomo), Some(165.0)), (Some(Pomo), Some(165.0)), (Some(Isle), Some(55.0))]);
        // Quanh chỗ cũ thì không có vạch, và thả ra không đổi gì.
        assert_eq!([at(Today, 640.0), at(Today, 380.0)], [(None, None); 2]);
        assert_eq!([at(Pomo, 120.0), at(Pomo, 620.0)], [(Some(Today), None); 2]);
        // Kéo thẻ trên cùng xuống cuối.
        assert_eq!([at(Isle, 380.0), at(Isle, 900.0)], [(Some(Today), Some(575.0)), (None, Some(685.0))]);
        // Thứ từ ngoài desktop kéo vào, kể cả khi thanh đang trống.
        assert_eq!((at(Habit, 90.0), slot(&[], Habit, 90.0)), ((Some(Isle), Some(55.0)), (None, None)));
    }

    #[test]
    fn zet_stands_anywhere_and_comes_back_to_the_same_spot() {
        for s in desk() {
            // Chưa ai dời thì ở góc phải dưới, trên sàn.
            let home = s.zet(None, ZET);
            assert!(s.on_floor(home) && home.0 + ZET.0 / 2.0 < s.w(), "{home:?}");
            for feet in [home, (51.0, s.h()), (300.0, 98.0), (420.0, 333.0)] {
                let at = s.zet_at(feet);
                assert!(s.owns(Some(at)), "{at:?}");
                assert_eq!(s.zet(Some(at), ZET), feet);
            }
        }
    }

    #[test]
    fn zet_cannot_be_dragged_out_of_sight() {
        let s = stage((1920, 1032), 1.5);
        assert_eq!(s.keep_zet((-90.0, -90.0), ZET), (51.0, 98.0));
        assert_eq!(s.keep_zet((9000.0, 9000.0), ZET), (1229.0, 688.0));
        // Gần sàn thì đứng xuống sàn, cao hơn thì ở yên.
        assert!(s.on_floor(s.keep_zet((400.0, 665.0), ZET)));
        assert!(!s.on_floor(s.keep_zet((400.0, 655.0), ZET)));
        // Màn hình nhỏ lại thì Zét vẫn về trong tầm.
        assert_eq!(s.zet(Some((-2000, 0)), ZET), (51.0, 98.0));
    }

    #[test]
    fn zet_follows_the_mouse_to_another_screen() {
        let [main, left, right] = desk();
        let at = main.drop_zet((600.0, 400.0), (610.0, 430.0), ZET);
        assert_eq!((owner(at), main.zet(Some(at), ZET)), (vec![0], (610.0, 430.0)));
        // Con chuột đã sang màn bên trái mà chân thì chưa.
        let at = main.drop_zet((-10.0, 400.0), (20.0, 430.0), ZET);
        assert_eq!(owner(at), [1]);
        assert_eq!(left.zet(Some(at), ZET).0, left.w() - 51.0);
        // Thả lên taskbar của màn bên phải thì đứng trên sàn bên đó.
        let at = main.drop_zet((1400.0, 930.0), (1400.0, 960.0), ZET);
        assert_eq!(owner(at), [2]);
        assert!(right.on_floor(right.zet(Some(at), ZET)));
    }

    #[test]
    fn what_zet_shows_opens_on_the_side_with_room() {
        let s = stage((1440, 900), 1.0);
        let card = (288.0, 120.0);
        let b = s.beside((700.0, 900.0), ZET, card);
        assert_eq!((b.left, b.under, b.tail), (556.0, false, 132.0));
        // Sát mép phải thì khung lùi vào, mũi nhọn vẫn chỉ vào Zét.
        let b = s.beside(s.zet(None, ZET), ZET, card);
        assert_eq!((b.left + 288.0, b.tail), (1432.0, 87.0));
        // Sát mép trên thì nằm dưới chân.
        let b = s.beside((51.0, 98.0), ZET, card);
        assert_eq!((b.left, b.under), (8.0, true));
        // Danh sách dài hơn mọi phía thì lấy phía rộng hơn.
        let b = s.beside((700.0, 400.0), ZET, (320.0, 600.0));
        assert_eq!((b.under, b.room), (true, 470.0));
    }

    #[test]
    fn a_reminder_sits_beside_the_open_inbox() {
        let s = stage((1440, 900), 1.0);
        let inbox = s.beside(s.zet(None, ZET), ZET, (328.0, 440.0));
        let card = s.next_to(inbox, 328.0, 300.0);
        assert_eq!((card.left + 300.0 + EDGE, card.under, card.tail), (inbox.left, inbox.under, 0.0));
        // Hết chỗ bên trái thì sang bên phải.
        let inbox = s.beside((60.0, 900.0), ZET, (328.0, 440.0));
        assert_eq!(s.next_to(inbox, 328.0, 300.0).left, 344.0);
    }

    #[test]
    fn what_zet_says_never_leaves_the_screen() {
        let s = stage((1440, 900), 1.0);
        assert_eq!(s.say((900.0, 900.0), ZET), Say { flip: false, under: false, off: -16.0, tail: 54.0 });
        // Sát mép phải thì câu lùi vào.
        assert_eq!(s.say((1389.0, 900.0), ZET), Say { flip: false, under: false, off: 8.0, tail: 30.0 });
        assert_eq!(s.say((51.0, 900.0), ZET), Say { flip: true, under: false, off: 8.0, tail: 30.0 });
        assert!(s.say((700.0, 120.0), ZET).under);
    }

    #[test]
    fn the_menu_stays_inside_the_screen() {
        let s = stage((1440, 900), 1.0);
        assert_eq!(s.menu((200.0, 100.0), (220.0, 340.0)), (200.0, 100.0));
        assert_eq!(s.menu((1430.0, 880.0), (220.0, 340.0)), (1212.0, 540.0));
        // Màn thấp, không phía nào đủ.
        assert_eq!(stage((1000, 500), 1.0).menu((10.0, 250.0), (220.0, 340.0)), (10.0, 8.0));
    }

    #[test]
    fn note_tools_flip_when_there_is_no_room() {
        let s = stage((1280, 690), 1.0);
        let side = |at| {
            let t = s.tools(at, NOTE);
            (t.under, t.back)
        };
        assert_eq!(side((200.0, 300.0)), (false, false));
        assert_eq!(side((200.0, 10.0)), (true, false));
        assert_eq!(side((1000.0, 300.0)), (false, true));
        // Tờ giấy cao kín màn thì thanh công cụ vẫn nằm trọn trong màn.
        assert_eq!(10.0 + s.tools((200.0, 10.0), NOTE).low + TOOLS.1, s.h());
        // Màn hẹp: thẳng mép phải mà lòi ra bên trái thì thôi, trừ khi tờ giấy đủ rộng.
        let s = stage((600, 690), 1.0);
        assert!(!s.tools((200.0, 300.0), NOTE).back && s.tools((200.0, 300.0), 380.0).back);
    }

    #[test]
    fn a_note_stretches_between_readable_and_the_edge_of_the_screen() {
        let s = stage((1440, 900), 1.0);
        assert_eq!(s.stretch((400.0, 100.0), (320.4, 240.6)), (320.0, 241.0));
        assert_eq!(s.stretch((400.0, 100.0), (-50.0, 3.0)), SMALL);
        assert_eq!(s.stretch((400.0, 100.0), (5000.0, 5000.0)), (1032.0, 792.0));
        // Đang ló nửa tờ ra ngoài mép phải thì vẫn còn cỡ nhỏ nhất.
        assert_eq!(s.stretch((1400.0, 100.0), (206.0, 150.0)), (SMALL.0, 150.0));
        // Kéo hết cỡ rồi thả ra thì đứng yên: không bị co lại, không bị đẩy đi chỗ khác.
        for corner in [(0.0, 4.0), (400.0, 100.0), (1300.0, 700.0)] {
            let size = s.stretch(corner, (5000.0, 5000.0));
            assert_eq!((s.fit(size, s.h()), s.keep(corner, size.0)), (size, corner));
        }
    }

    #[test]
    fn a_stretched_note_shrinks_to_a_smaller_screen() {
        let small = stage((1920, 1032), 1.5);
        assert_eq!(small.fit((1600.0, 1200.0), small.h()), (1272.0, 680.0));
        assert_eq!(small.fit((320.0, 240.0), small.h()), (320.0, 240.0));
        // Nép vào mép thì khối trượt ra cũng không cao hơn chỗ của nó.
        for edge in Edge::ALL {
            for mid in [0.0, 300.0, 5000.0] {
                let nook = small.nook(edge, mid);
                let size = small.fit((900.0, 1200.0), nook.room());
                let (x, y) = nook.corner(size);
                assert!(x >= 0.0 && y >= 0.0 && x + size.0 <= small.w() && y + size.1 <= small.h(), "{edge:?} {mid} {x} {y}");
            }
        }
    }

    // ---- Nép vào mép

    /// Kéo một widget cầm ở (120, 24), chuột đang ở `cursor`.
    fn drag(cursor: Point) -> Haul {
        Haul { cursor, corner: (cursor.0 - 120.0, cursor.1 - 24.0), size: (WIDE, 200.0), held: None }
    }

    #[test]
    fn a_widget_dragged_close_to_any_edge_is_caught_there() {
        let s = stage((1440, 900), 1.0);
        for (at, edge) in [
            ((10.0, 400.0), Some(Edge::Left)),
            ((1430.0, 400.0), Some(Edge::Right)),
            ((700.0, 5.0), Some(Edge::Top)),
            ((700.0, 890.0), Some(Edge::Bottom)),
            // Xuống tận taskbar vẫn là mép dưới.
            ((700.0, 930.0), Some(Edge::Bottom)),
            ((40.0, 400.0), None),
            ((700.0, 300.0), None),
            // Ở góc thì theo mép gần hơn.
            ((12.0, 4.0), Some(Edge::Top)),
        ] {
            assert_eq!(s.catch(&drag(at)), edge, "{at:?}");
        }
    }

    #[test]
    fn pushing_more_than_half_of_it_past_the_edge_also_counts() {
        let s = stage((1440, 900), 1.0);
        // Cầm ở đầu bên trái của khối nên chuột còn cách mép phải khá xa.
        let push = |x: f64, y: f64| Haul { cursor: (x + 20.0, y + 24.0), corner: (x, y), ..drag((0.0, 0.0)) };
        assert_eq!(s.catch(&push(1300.0, 300.0)), Some(Edge::Right));
        assert_eq!(s.catch(&push(1280.0, 300.0)), None);
        assert_eq!(s.catch(&push(600.0, 810.0)), Some(Edge::Bottom));
        assert_eq!(s.catch(&push(600.0, 790.0)), None);
        // Danh sách Hôm nay dài mấy cũng thu lại khi xuống thấp, nên nửa dưới màn hình vẫn đặt được.
        let today = |y: f64| Haul { size: (WIDE, TODAY.0 + TODAY.1), ..push(600.0, y) };
        assert_eq!(s.catch(&today(572.0)), None);
        assert_eq!(s.catch(&today(760.0)), None);
        assert_eq!(s.catch(&today(780.0)), Some(Edge::Bottom));
    }

    #[test]
    fn a_caught_widget_does_not_flicker_at_the_boundary() {
        let s = stage((1440, 900), 1.0);
        let held = |x: f64, y: f64| Haul { held: Some(Stage::hold(Edge::Left)), ..drag((x, y)) };
        assert_eq!(s.catch(&held(50.0, 400.0)), Some(Edge::Left));
        assert_eq!(s.catch(&held(70.0, 400.0)), None);
        // Men theo mép lên tới góc vẫn ở mép cũ, đi tiếp dọc mép trên thì mới đổi.
        assert_eq!(s.catch(&held(8.0, 3.0)), Some(Edge::Left));
        assert_eq!(s.catch(&held(90.0, 3.0)), Some(Edge::Top));
    }

    #[test]
    fn a_slid_out_widget_must_be_pulled_away_from_where_it_was_gripped() {
        let s = stage((1440, 900), 1.0);
        // Cầm vào giữa khối đang trượt ra, cách mép trái 180 px.
        let loose = s.loose(Edge::Left, (180.0, 400.0));
        let held = |x: f64, y: f64| Haul { held: Some((Edge::Left, loose)), ..drag((x, y)) };
        assert_eq!(s.catch(&held(185.0, 520.0)), Some(Edge::Left));
        assert_eq!(s.catch(&held(230.0, 400.0)), None);
        // Cầm vào cái tai thì khoảng gỡ như thường.
        assert_eq!((Edge::Left, s.loose(Edge::Left, (20.0, 400.0))), Stage::hold(Edge::Left));
    }

    #[test]
    fn a_shared_edge_lets_a_widget_pass_but_the_free_part_of_it_catches() {
        let [main, left, right] = desk();
        // Mép trái và phải của màn chính đều giáp màn khác.
        assert_eq!(main.catch(&drag((3.0, 300.0))), None);
        assert_eq!(main.catch(&drag((1278.0, 300.0))), None);
        assert_eq!(main.catch(&drag((600.0, 5.0))), Some(Edge::Top));
        // Đã qua hẳn màn bên cạnh.
        assert_eq!(main.catch(&drag((-20.0, 300.0))), None);
        assert_eq!(main.catch(&Haul { held: Some(Stage::hold(Edge::Top)), ..drag((-20.0, 5.0)) }), None);
        // Màn bên trái cao hơn màn chính: phần mép phải nhô lên trên thì không giáp ai. Dưới đó thì có.
        assert_eq!(left.catch(&drag((2044.0, 100.0))), Some(Edge::Right));
        assert_eq!(left.catch(&drag((2044.0, 500.0))), None);
        assert_eq!(right.catch(&drag((1076.0, 700.0))), Some(Edge::Right));
        // Hai màn chồng lên nhau, taskbar nằm giữa: mép dưới của màn trên vẫn là mép chung.
        let [top, bottom] = plug([MAIN, ([0, 1080, 1920, 1080], 1.0)]);
        assert_eq!(top.catch(&drag((600.0, 685.0))), None);
        assert_eq!(bottom.catch(&drag((600.0, 5.0))), None);
        assert_eq!(bottom.catch(&drag((600.0, 1028.0))), Some(Edge::Bottom));
    }

    #[test]
    fn a_tucked_spot_belongs_to_its_screen_and_reads_back() {
        for (i, s) in desk().iter().enumerate() {
            for edge in Edge::ALL {
                for mid in [0.0, 200.0, 333.0, 9000.0] {
                    let at = s.tuck_at(&s.nook(edge, mid));
                    assert_eq!(owner(at), [i], "{edge:?} {mid}");
                    assert!((s.nook_of(edge, at).mid - s.nook(edge, mid).mid).abs() <= 1.0, "{edge:?} {mid}");
                }
            }
        }
    }

    #[test]
    fn a_tab_stays_reachable_when_the_screen_shrinks_or_goes_away() {
        // Nép ở đáy mép phải của màn dựng đứng, rồi rút nó ra: màn chính nhận, vẫn mép phải, trong tầm với.
        let [_, _, right] = desk();
        let at = right.tuck_at(&right.nook(Edge::Right, 1800.0));
        let [main] = plug([MAIN]);
        assert!(main.owns(Some(at)));
        assert_eq!(main.nook_of(Edge::Right, at).tab_css(), "right: 0; top: 580px; width: 42px; height: 72px");
        // Cắm lại thì về đúng chỗ cũ.
        assert_eq!(owner(at), [2]);
        // Cùng một màn mà đổi độ phân giải.
        let big = stage((2560, 1392), 1.0);
        let small = stage((1280, 672), 1.0);
        for edge in Edge::ALL {
            let at = big.tuck_at(&big.nook(edge, 2400.0));
            assert!(small.owns(Some(at)));
            let nook = small.nook_of(edge, at);
            assert_eq!(nook.mid, nook.range().1, "{edge:?}");
        }
    }

    #[test]
    fn a_tab_never_covers_the_hot_corners() {
        let s = stage((1920, 1032), 1.5);
        for edge in Edge::ALL {
            for mid in [-50.0, 5000.0] {
                let n = s.nook(edge, mid);
                let (from, to) = (n.mid - Nook::long(edge) / 2.0, n.mid + Nook::long(edge) / 2.0);
                assert!(from >= HOT && to <= n.length() - HOT, "{edge:?}");
            }
        }
    }

    #[test]
    fn the_widget_slides_out_over_its_own_tab_and_inside_the_screen() {
        let s = stage((1440, 900), 1.0);
        for edge in Edge::ALL {
            for mid in [0.0, 300.0, 449.0, 451.0, 700.0, 5000.0] {
                let n = s.nook(edge, mid);
                let (x, y) = n.corner((WIDE, 200.0));
                assert!(x >= 0.0 && y >= 0.0 && x + WIDE <= 1440.0 && y + 200.0 <= 900.0, "{edge:?} {mid} {x} {y}");
                let (from, to) = if edge.is_side() { (y, y + 200.0) } else { (x, x + WIDE) };
                assert!(from <= n.mid - 36.0 && to >= n.mid + 36.0, "{edge:?} {mid}: chuột rơi ra ngoài khối vừa trượt ra");
                assert!(n.room() >= 450.0, "{edge:?} {mid}");
            }
        }
        assert_eq!(s.nook(Edge::Left, 200.0).out_css(WIDE), "left: 0; top: 164px; width: 312px; padding-left: 8px");
        assert_eq!(s.nook(Edge::Right, 700.0).out_css(WIDE), "right: 0; bottom: 164px; width: 312px; padding-right: 8px");
        assert_eq!(s.nook(Edge::Top, 100.0).out_css(WIDE), "top: 0; left: 8px; width: 312px; padding-top: 8px");
    }

    #[test]
    fn a_tab_pulled_away_brings_the_widget_out_under_the_cursor() {
        let s = stage((1440, 900), 1.0);
        for edge in Edge::ALL {
            let grip = s.nook(edge, 400.0).grip(WIDE);
            assert!((0.0..WIDE).contains(&grip.0));
        }
        // Vừa đủ xa để gỡ thì khối đứng cách mép đúng một khoảng thở.
        assert_eq!(LOOSE - s.nook(Edge::Left, 400.0).grip(WIDE).0, EDGE);
    }

    #[test]
    fn tabs_on_the_same_edge_make_room_for_each_other() {
        let s = stage((1440, 900), 1.0);
        let mids = |list: &[(Edge, f64)]| {
            let mut row: Vec<Nook> = list.iter().map(|(e, m)| s.nook(*e, *m)).collect();
            line_up(&mut row);
            row.iter().map(|n| n.mid).collect::<Vec<_>>()
        };
        assert_eq!(mids(&[(Edge::Left, 300.0), (Edge::Left, 310.0), (Edge::Right, 300.0)]), [300.0, 378.0, 300.0]);
        // Đủ chỗ thì không ai phải dời.
        assert_eq!(mids(&[(Edge::Left, 500.0), (Edge::Left, 300.0)]), [500.0, 300.0]);
        // Dồn ở đáy thì cái trên nhường lên.
        assert_eq!(mids(&[(Edge::Left, 9000.0), (Edge::Left, 820.0)]), [828.0, 750.0]);
        // Quá đông thì vẫn không ai lọt ra ngoài.
        for mid in mids(&[(Edge::Top, 700.0); 30]) {
            assert!((79.0..=1361.0).contains(&mid));
        }
    }

    #[test]
    fn dropping_at_the_outer_edge_of_another_screen_tucks_it_there() {
        let [main, ..] = desk();
        // Mép trái ngoài cùng của màn bên trái, cách 10 px giao diện.
        let far = main.to_ui((-2550, 400));
        let (edge, at) = main.tuck_there(far).unwrap();
        assert_eq!((edge, at, owner(at)), (Edge::Left, (-1280, 400), vec![1]));
        // Vừa qua mép chung thì không, giữa màn cũng không.
        assert_eq!(main.tuck_there((-5.0, 200.0)), None);
        assert_eq!(main.tuck_there((-800.0, 200.0)), None);
        assert_eq!(main.tuck_there((600.0, 2.0)), None);
        // Đáy của màn dựng đứng.
        let (edge, at) = main.tuck_there(main.to_ui((2400, 1415))).unwrap();
        assert_eq!((edge, owner(at)), (Edge::Bottom, vec![2]));
    }
}
