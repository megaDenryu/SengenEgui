//! ウインドウの見分け方と、メインでないウインドウの位置と大きさ。
//! メインでないウインドウの番号は並べ方が配り、利用する側は作らない。番号は保存して読み戻しても変わらない。
//! 位置は論理画素で持つが、表示倍率の違うモニターが並ぶと、論理画素の位置だけでは画面のどこかが決まらない。
//! そのため、位置を測ったウインドウの倍率が分かるときは一緒に持ち、ウインドウを開いた後に物理画素の位置へ置き直す。

use super::window_display::ウインドウの出し方;
use crate::measure::縦横の論理画素;

/// ウインドウの番号とは、パネルの並べ方がメインでないウインドウを開くたびに配る、ウインドウを見分ける番号のことである。
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize,
)]
#[serde(transparent)]
pub struct ウインドウの番号(u64);

impl ウインドウの番号 {
    /// 最初に配る番号。
    pub(crate) const 最初: Self = Self(0);

    /// この番号の次に配る番号。
    pub(crate) fn 次の番号(self) -> Self {
        Self(self.0.saturating_add(1))
    }

    /// egui がビューポートを見分ける識別子の材料にする値。
    pub(crate) fn ビューポートの識別子の材料(self) -> u64 {
        self.0
    }
}

/// ウインドウの識別子とは、メインのウインドウと、番号で見分けるメインでないウインドウの区別のことである。
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum ウインドウの識別子 {
    /// アプリを起動したときに開くウインドウ。
    メイン,
    /// 利用者がタブをウインドウの外へ落として開いたウインドウ。
    メインでない(ウインドウの番号),
}

/// ウインドウの位置と大きさとは、OS のウインドウの外側の左上の角の画面の上の位置と、中の大きさの組のことである。
/// どちらも論理画素で測る。外側とは、OS が描く題名の帯と縁を含めた範囲のことである。出し方が最大化なら、位置と大きさは最大化を解いたときに戻る所である。
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ウインドウの位置と大きさ {
    外側の左上: 縦横の論理画素,
    中の大きさ: 縦横の論理画素,
    #[serde(default)]
    出し方: ウインドウの出し方,
    #[serde(default)]
    位置を測った倍率: Option<f32>, // 外側の左上を測ったウインドウの、論理画素1つあたりの物理画素の数。分からなければ無い
}

impl ウインドウの位置と大きさ {
    /// 外側の左上の角の位置と、中の大きさから作る。
    pub const fn new(
        外側の左上: 縦横の論理画素, 中の大きさ: 縦横の論理画素
    ) -> Self {
        Self {
            外側の左上,
            中の大きさ,
            出し方: ウインドウの出し方::位置と大きさのとおり,
            位置を測った倍率: None,
        }
    }

    /// 出し方を置き換えた位置と大きさ。
    #[must_use]
    pub const fn with出し方(self, 出し方: ウインドウの出し方) -> Self {
        Self { 出し方, ..self }
    }

    /// 外側の左上を、論理画素1つあたり `倍率` の物理画素のウインドウで測ったことを添えた位置と大きさ。
    /// 倍率が正の有限の数でなければ、添えずに返す。
    #[must_use]
    pub fn with位置を測った倍率(self, 倍率: f32) -> Self {
        let 位置を測った倍率 = (倍率.is_finite() && 倍率 > 0.0).then_some(倍率);
        Self {
            位置を測った倍率,
            ..self
        }
    }

    /// 位置と大きさのとおりに出すか、最大化して出すか。
    pub const fn 出し方(self) -> ウインドウの出し方 {
        self.出し方
    }

    /// 外側の左上の、モニターの物理画素での位置。測った倍率が分からなければ None を返す。
    pub(crate) fn 外側の左上の物理画素(self) -> Option<egui::Pos2> {
        self.位置を測った倍率
            .map(|倍率| (self.外側の左上.eguiの位置へ渡す値().to_vec2() * 倍率).to_pos2())
    }

    /// 外側の左上の角の、画面の上の位置。
    pub const fn 外側の左上(self) -> 縦横の論理画素 {
        self.外側の左上
    }

    /// 題名の帯と縁を除いた、中の大きさ。
    pub const fn 中の大きさ(self) -> 縦横の論理画素 {
        self.中の大きさ
    }
}
