//! 図のメッシュ。頂点を図の座標で持つ三角形の網であり、利用する側が自分で三角形に分けた塗り（曲線の飾りなど）を欄へ描くのに使う。
//! 頂点の位置は描くたびに視点で欄の位置へ写す。画像と同じく図の座標を占めるため、視点の拡大縮小と平行移動に従う。
//! 頂点の色とテクスチャの座標は、渡したメッシュのまま描く。

use crate::tree::input::drawing_area::coordinate_map::欄の座標の写し;
use crate::tree::input::drawing_area::figure_point::図の点;

/// 倍精度の小数を、egui が使う単精度の小数の最も近い値へ丸める。lint が `as` による変換を禁じているため、egui の数の変換を使う。
fn 単精度の小数へ丸める(値: f64) -> f32 {
    <f32 as egui::emath::Numeric>::from_f64(値)
}

/// 図のメッシュとは、頂点の位置を図の座標で持つ egui のメッシュのことである。
/// `Default` は、三角形を1つも持たない空のメッシュである。
#[derive(Default)]
pub struct 図のメッシュ {
    メッシュ: egui::Mesh,
}

impl 図のメッシュ {
    /// 頂点の位置を図の座標で書いたメッシュから作る。頂点の色・テクスチャ・三角形の頂点の番号は、描くときにそのまま使う。
    pub fn 生成する(メッシュ: egui::Mesh) -> Self {
        Self { メッシュ }
    }

    /// 頂点ごとに色を付けた三角形を1つ足す。三角形の中の色は、3つの頂点の色を混ぜて塗る。
    /// egui を名指さずに小さなメッシュを組むときに使う。
    pub fn 三角形を足す(mut self, 頂点: [(図の点, egui::Color32); 3]) -> Self {
        let 始めの番号 = u32::try_from(self.メッシュ.vertices.len()).unwrap_or(u32::MAX);
        for (点, 色) in 頂点 {
            let 位置 = egui::pos2(単精度の小数へ丸める(点.横()), 単精度の小数へ丸める(点.縦()));
            self.メッシュ.colored_vertex(位置, 色);
        }
        self.メッシュ.add_triangle(
            始めの番号,
            始めの番号.saturating_add(1),
            始めの番号.saturating_add(2),
        );
        self
    }

    pub(super) fn 描く(&self, 筆: &egui::Painter, 写し: &欄の座標の写し) {
        let mut 画面の位置のメッシュ = self.メッシュ.clone();
        for 頂点 in &mut 画面の位置のメッシュ.vertices {
            頂点.pos = 写し.図の点を画面の位置へ写す(図の点::生成する(
                f64::from(頂点.pos.x),
                f64::from(頂点.pos.y),
            ));
        }
        筆.add(egui::Shape::mesh(画面の位置のメッシュ));
    }
}
