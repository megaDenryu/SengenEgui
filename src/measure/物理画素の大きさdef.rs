//! 物理画素の幅と高さ。画面上の位置とは別の型で持つ。

use super::{拡大率, 物理画素, 縦横の論理画素};

/// 物理画素の大きさとは、OS の画面の画素で測った幅と高さの組のことである。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct 物理画素の大きさ {
    /// 横方向の長さ。
    pub 幅: 物理画素,
    /// 縦方向の長さ。
    pub 高さ: 物理画素,
}

impl 物理画素の大きさ {
    /// 幅と高さから作る。
    pub const fn new(幅: 物理画素, 高さ: 物理画素) -> Self {
        Self { 幅, 高さ }
    }

    /// 論理画素の幅と高さを、指定の論理画素あたりの物理画素数で換算する。
    pub fn from論理画素の大きさ(
        大きさ: 縦横の論理画素,
        論理画素あたりの物理画素数: 拡大率,
    ) -> Self {
        Self::eguiの大きさから作る(
            大きさ.eguiへ渡す値() * 論理画素あたりの物理画素数.eguiへ渡す値(),
        )
    }

    /// 指定の論理画素あたりの物理画素数で換算した、論理画素の幅と高さ。
    pub fn 論理画素の大きさ(
        self,
        論理画素あたりの物理画素数: 拡大率,
    ) -> 縦横の論理画素 {
        縦横の論理画素::eguiの大きさから作る(
            self.eguiへ渡す値() / 論理画素あたりの物理画素数.eguiへ渡す値(),
        )
    }

    pub(crate) fn eguiの大きさから作る(値: egui::Vec2) -> Self {
        Self::new(物理画素::from画素(値.x), 物理画素::from画素(値.y))
    }

    pub(crate) fn eguiへ渡す値(self) -> egui::Vec2 {
        egui::vec2(self.幅.osへ渡す値(), self.高さ.osへ渡す値())
    }

    pub(crate) fn 丸めた画素数が同じか(self, 相手: Self) -> bool {
        self.eguiへ渡す値().round() == 相手.eguiへ渡す値().round()
    }
}
