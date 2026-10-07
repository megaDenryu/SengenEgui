//! 図の凸多角形。図の点の並びを頂点とする、塗りと縁を持つ多角形である。粗マスの塗りと枠に使う。
//! egui の塗りは凸多角形だけを正しく塗るため、凹んだ多角形は扱わず、名前で凸に限ることを示す。

use super::線の描き方;
use crate::tree::input::drawing_area::coordinate_map::欄の座標の写し;
use crate::tree::input::drawing_area::figure_point::{図の点, 図の矩形};

/// 図の凸多角形とは、凸多角形の頂点の並びと、塗りの色と、縁の描き方（無ければ縁を引かない）の組のことである。
pub struct 図の凸多角形 {
    頂点の並び: Vec<図の点>,
    塗り: egui::Color32,
    縁: Option<線の描き方>,
}

impl 図の凸多角形 {
    /// 頂点の並びと塗りの色から、縁の無い凸多角形を作る。頂点は時計回りでも反時計回りでもよい。塗らないときは透明の色を渡す。
    pub fn 生成する(頂点の並び: Vec<図の点>, 塗り: egui::Color32) -> Self {
        Self {
            頂点の並び,
            塗り,
            縁: None,
        }
    }

    /// 図の矩形を、塗りの色で塗る凸多角形にする。
    pub fn 矩形から作る(矩形: 図の矩形, 塗り: egui::Color32) -> Self {
        Self::生成する(
            vec![矩形.左上(), 矩形.右上(), 矩形.右下(), 矩形.左下()],
            塗り,
        )
    }

    /// 縁を引く描き方を付ける。破線の描き方を渡すと縁を破線で引く。
    pub fn 縁を付ける(mut self, 描き方: 線の描き方) -> Self {
        self.縁 = Some(描き方);
        self
    }

    pub(super) fn 描く(&self, 筆: &egui::Painter, 写し: &欄の座標の写し) {
        let 位置の並び: Vec<egui::Pos2> = self
            .頂点の並び
            .iter()
            .map(|点| 写し.図の点を画面の位置へ写す(*点))
            .collect();
        if 位置の並び.len() >= 3 {
            筆.add(egui::Shape::convex_polygon(
                位置の並び.clone(),
                self.塗り,
                egui::Stroke::NONE,
            ));
        }
        if let Some(縁) = self.縁 {
            let mut 図形一覧 = Vec::new();
            縁.位置を結ぶ(位置の並び, true, &mut 図形一覧);
            筆.extend(図形一覧);
        }
    }
}
