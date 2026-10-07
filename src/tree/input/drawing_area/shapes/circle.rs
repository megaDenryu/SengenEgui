//! 図の円。図の点を中心に、欄の論理画素で測った半径で描く円である。等高線の頂点の丸と、カーソルに付く輪に使う。
//! 半径は視点の拡大縮小で変えないため、拡大しても頂点の丸は同じ大きさに見える。

use super::線の描き方;
use crate::measure::論理画素;
use crate::tree::input::drawing_area::coordinate_map::欄の座標の写し;
use crate::tree::input::drawing_area::figure_point::図の点;

/// 図の円とは、中心の図の点と、欄の論理画素で測った半径と、塗りの色と、縁の描き方（無ければ縁を引かない）の組のことである。
pub struct 図の円 {
    中心: 図の点,
    半径: 論理画素,
    塗り: egui::Color32,
    縁: Option<線の描き方>,
}

impl 図の円 {
    /// 中心と半径と塗りの色から、縁の無い円を作る。縁だけの輪にするときは透明の色を渡して縁を付ける。
    pub fn 生成する(中心: 図の点, 半径: 論理画素, 塗り: egui::Color32) -> Self {
        Self {
            中心,
            半径,
            塗り,
            縁: None,
        }
    }

    /// 縁を引く描き方を付ける。縁は実線で引き、描き方の破線の指定は使わない。
    pub fn 縁を付ける(mut self, 描き方: 線の描き方) -> Self {
        self.縁 = Some(描き方);
        self
    }

    pub(super) fn 描く(&self, 筆: &egui::Painter, 写し: &欄の座標の写し) {
        let 縁 = self
            .縁
            .map_or(egui::Stroke::NONE, |描き方| 描き方.eguiの線());
        筆.circle(
            写し.図の点を画面の位置へ写す(self.中心),
            self.半径.eguiへ渡す値(),
            self.塗り,
            縁,
        );
    }
}
