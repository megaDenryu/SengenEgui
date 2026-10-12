//! ウインドウの見分け方と、メインでないウインドウの位置と大きさ。
//! メインでないウインドウの番号は並べ方が配り、利用する側は作らない。番号は保存して読み戻しても変わらない。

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
/// どちらも論理画素で測る。外側とは、OS が描く題名の帯と縁を含めた範囲のことである。
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ウインドウの位置と大きさ {
    外側の左上: 縦横の論理画素,
    中の大きさ: 縦横の論理画素,
}

impl ウインドウの位置と大きさ {
    /// 外側の左上の角の位置と、中の大きさから作る。
    pub const fn new(
        外側の左上: 縦横の論理画素, 中の大きさ: 縦横の論理画素
    ) -> Self {
        Self {
            外側の左上,
            中の大きさ,
        }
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
