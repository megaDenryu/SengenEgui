//! 並べ方が配るウインドウの番号と、メインのウインドウとの区別。番号は保存して読み戻しても変わらない。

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
    /// 利用者がタブをウインドウの外へドロップして開いたウインドウ。
    メインでない(ウインドウの番号),
}
