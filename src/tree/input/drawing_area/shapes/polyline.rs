//! 図の折れ線。図の点の並びを順に結ぶ線であり、閉じれば最後の点から最初の点へも結ぶ。等高線と描いている途中の線に使う。

use super::線の描き方;
use crate::tree::input::drawing_area::coordinate_map::欄の座標の写し;
use crate::tree::input::drawing_area::figure_point::図の点;

/// 図の折れ線とは、図の点の並びと、閉じるかと、線の描き方の組のことである。点が2つ未満なら何も描かない。
pub struct 図の折れ線 {
    頂点の並び: Vec<図の点>,
    閉じる: bool,
    描き方: 線の描き方,
}

impl 図の折れ線 {
    /// 点の並びを順に結ぶ、閉じていない折れ線を作る。
    pub fn 生成する(頂点の並び: Vec<図の点>, 描き方: 線の描き方) -> Self {
        Self {
            頂点の並び,
            閉じる: false,
            描き方,
        }
    }

    /// 最後の点から最初の点へも結ぶ、閉じた折れ線にする。
    pub fn 閉じる(mut self) -> Self {
        self.閉じる = true;
        self
    }

    pub(super) fn 描く(&self, 筆: &egui::Painter, 写し: &欄の座標の写し) {
        let 位置の並び = self
            .頂点の並び
            .iter()
            .map(|点| 写し.図の点を画面の位置へ写す(*点))
            .collect();
        let mut 図形一覧 = Vec::new();
        self.描き方
            .位置を結ぶ(位置の並び, self.閉じる, &mut 図形一覧);
        筆.extend(図形一覧);
    }
}
