//! 物理画素の幅と高さ。画面上の位置とは別の型で持つ。

use super::物理画素;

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

    pub(crate) fn from_egui(値: egui::Vec2) -> Self {
        Self::new(物理画素::from画素(値.x), 物理画素::from画素(値.y))
    }

    pub(crate) fn eguiへ渡す値(self) -> egui::Vec2 {
        egui::vec2(self.幅.osへ渡す値(), self.高さ.osへ渡す値())
    }
}
