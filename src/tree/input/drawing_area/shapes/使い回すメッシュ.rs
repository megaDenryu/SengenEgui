//! まとめた図を三角形に分け、分けた結果を egui の一時記憶に置いて使い回す。
//! ポインタを動かすだけの描画では分ける条件も置き場所も変わらず、同じ `Arc` のメッシュを置く。
//! @coupled egui の既製のメッシュは、置く側が同じ `Arc` を返し続ければ、描画の下の層が使い回せる。

use std::sync::Arc;

use super::まとめた図def::まとめた図;
use super::分ける条件def::{分ける条件, 画素の条件};
use crate::tree::input::drawing_area::coordinate_map::欄の座標の写し;

#[derive(Clone)]
struct 分けた結果 {
    条件: 分ける条件,
    基準のメッシュ: Arc<egui::Mesh>,
    移動: egui::Vec2,
    置くメッシュ: Arc<egui::Mesh>,
}

/// 前の描画の結果が使えればそれを、使えなければ分け直して、欄の筆へ置く。
pub(super) fn 使い回して描く(
    図: まとめた図,
    筆: &egui::Painter,
    写し: &欄の座標の写し,
    識別子: egui::Id,
) {
    let eguiの本体 = 筆.ctx();
    let 原点 = 写し.原点の画面の位置();
    let 基準の原点 = if 図.平行移動で写せるか() {
        egui::Pos2::ZERO
    } else {
        原点
    };
    let 条件 = 分ける条件 {
        図,
        倍率: 写し.倍率(),
        基準の原点,
        画素: 画素の条件::eguiから読む(eguiの本体),
    };
    let 移動 = 原点 - 基準の原点;
    let 前の結果 = eguiの本体
        .data(|記憶| 記憶.get_temp::<分けた結果>(識別子))
        .filter(|前| 前.条件 == 条件);
    let 結果 = match 前の結果 {
        Some(前) if 前.移動 == 移動 => 前,
        Some(前) => 前.with移動(移動),
        None => 分けた結果::from条件(条件, eguiの本体).with移動(移動),
    };
    筆.add(egui::Shape::Mesh(Arc::clone(&結果.置くメッシュ)));
    eguiの本体.data_mut(|記憶| 記憶.insert_temp(識別子, 結果));
}

impl 分けた結果 {
    fn from条件(条件: 分ける条件, eguiの本体: &egui::Context) -> Self {
        let 基準のメッシュ = Arc::new(条件.分ける(eguiの本体));
        Self {
            条件,
            置くメッシュ: Arc::clone(&基準のメッシュ),
            基準のメッシュ,
            移動: egui::Vec2::ZERO,
        }
    }

    fn with移動(self, 移動: egui::Vec2) -> Self {
        let 置くメッシュ = if 移動 == egui::Vec2::ZERO {
            Arc::clone(&self.基準のメッシュ)
        } else {
            let mut 移したメッシュ = (*self.基準のメッシュ).clone();
            移したメッシュ.translate(移動);
            Arc::new(移したメッシュ)
        };
        Self {
            移動,
            置くメッシュ,
            ..self
        }
    }
}
