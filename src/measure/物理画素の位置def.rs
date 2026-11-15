//! 仮想デスクトップ上の物理画素の位置。大きさと取り違えないため、別の型で持つ。

use super::{拡大率, 物理画素, 縦横の論理画素};

/// 物理画素の位置とは、OS の仮想デスクトップの原点から測った横と縦の座標の組のことである。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct 物理画素の位置 {
    /// 横方向の座標。
    pub 横: 物理画素,
    /// 縦方向の座標。
    pub 縦: 物理画素,
}

impl 物理画素の位置 {
    /// 横と縦の座標から作る。
    pub const fn new(横: 物理画素, 縦: 物理画素) -> Self {
        Self { 横, 縦 }
    }

    pub(crate) fn eguiの位置から作る(値: egui::Pos2) -> Self {
        Self::new(物理画素::from画素(値.x), 物理画素::from画素(値.y))
    }

    pub(crate) fn eguiへ渡す値(self) -> egui::Pos2 {
        egui::pos2(self.横.osへ渡す値(), self.縦.osへ渡す値())
    }

    // 論理画素の位置とは、この物理画素の点を指定の表示倍率で表した座標のことである。
    pub(crate) fn 論理画素の位置(
        self,
        論理画素あたりの物理画素数: 拡大率,
    ) -> 縦横の論理画素 {
        縦横の論理画素::eguiの大きさから作る(
            self.eguiへ渡す値().to_vec2() / 論理画素あたりの物理画素数.eguiへ渡す値(),
        )
    }
}
