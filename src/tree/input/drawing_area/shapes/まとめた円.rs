//! 図のまとめた円。同じ半径と色の円をたくさん置き、分けた三角形を使い回す図形である。

use super::点list::図の点List;
use crate::measure::論理画素;
use crate::tree::input::drawing_area::coordinate_map::欄の座標の写し;

/// 図のまとめた円とは、中心の点の並びと、欄の論理画素で測った半径と、塗りの色の組のことである。縁は引かない。
/// 見た目は、同じ点を1つずつ `図の円` で置いた場合と同じである。三角形への分割の使い回しは `図のまとめた線` と同じである。
#[derive(Clone, Debug, PartialEq)]
pub struct 図のまとめた円 {
    中心list: 図の点List,
    半径: 論理画素,
    塗り: egui::Color32,
}

impl 図のまとめた円 {
    /// 中心の点の並びと半径と塗りの色から作る。
    pub fn new(中心list: 図の点List, 半径: 論理画素, 塗り: egui::Color32) -> Self {
        Self {
            中心list,
            半径,
            塗り,
        }
    }

    pub(super) fn eguiの図形へ(
        &self,
        写し: &欄の座標の写し,
        足す先: &mut Vec<egui::Shape>,
    ) {
        let 半径 = self.半径.eguiへ渡す値();
        足す先.extend(self.中心list.iter().map(|点| {
            egui::Shape::circle_filled(写し.図の点を画面の位置へ写す(点), 半径, self.塗り)
        }));
    }
}
