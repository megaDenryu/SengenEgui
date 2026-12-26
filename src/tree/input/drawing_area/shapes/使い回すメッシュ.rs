//! まとめた図を三角形に分け、分けた結果を egui の一時記憶に置いて使い回す。
//! @external 分けた三角形は `分ける条件` だけから決まる。分ける処理は条件だけを読むので、条件が等しいあいだは、
//! 前の三角形が今の値と食い違うことが無い。ポインタを動かすだけの描画では条件も置き場所も変わらず、同じ `Arc` を置く。
//! egui の既製のメッシュは、置いた側が同じ `Arc` を返し続ければ、描画の下の層が使い回せる。
//! @external 分ける処理は egui の `Tessellator` であり、egui が図形を分けるときと同じ設定を使うので、見た目は変わらない。

use std::sync::Arc;

use egui::epaint::{TessellationOptions, Tessellator};

use super::まとめた図def::まとめた図;
use crate::measure::{縦横の論理画素, 論理画素};
use crate::tree::input::drawing_area::coordinate_map::欄の座標の写し;
use crate::tree::input::drawing_area::figure_scale::図の単位あたりの論理画素;
use crate::tree::input::drawing_area::view::二次元の視点;

/// 画素の条件とは、egui が図形を三角形に分けるときに読む、描く先の画素の設定のことである。
#[derive(Clone, Copy, PartialEq)]
struct 画素の条件 {
    論理画素あたりの物理画素数: f32,
    設定: TessellationOptions,
    字の下絵の大きさ: [usize; 2], // 小さい円の下絵の座標は、下絵の大きさで割って求める
}

/// 分ける条件とは、三角形に分けた結果を決める値の全部のことである。
#[derive(Clone, PartialEq)]
struct 分ける条件 {
    図: まとめた図,
    倍率: 図の単位あたりの論理画素,
    基準の原点: egui::Pos2, // 図の原点を置く画面の位置。平行移動で写せる図では常に (0, 0) で、移動は後で足す
    画素: 画素の条件,
}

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

impl 画素の条件 {
    fn eguiから読む(eguiの本体: &egui::Context) -> Self {
        Self {
            論理画素あたりの物理画素数: eguiの本体.pixels_per_point(),
            設定: eguiの本体.tessellation_options(|設定| *設定),
            字の下絵の大きさ: eguiの本体.fonts(|書体| 書体.texture_atlas().lock().size()),
        }
    }
}

impl 分けた結果 {
    fn from条件(条件: 分ける条件, eguiの本体: &egui::Context) -> Self {
        let 原点の欄での位置 = 縦横の論理画素::生成する(論理画素::ゼロ, 論理画素::ゼロ);
        let 写し = 欄の座標の写し::生成する(
            二次元の視点::生成する(原点の欄での位置, 条件.倍率),
            条件.基準の原点,
        );
        let mut 図形list = Vec::new();
        条件.図.eguiの図形へ(&写し, &mut 図形list);
        let 円の下絵 = eguiの本体.fonts(|書体| 書体.texture_atlas().lock().prepared_discs());
        let mut 分ける道具 = Tessellator::new(
            条件.画素.論理画素あたりの物理画素数,
            条件.画素.設定,
            条件.画素.字の下絵の大きさ,
            円の下絵,
        );
        let mut メッシュ = egui::Mesh::default();
        for 図形 in 図形list {
            分ける道具.tessellate_shape(図形, &mut メッシュ);
        }
        let 基準のメッシュ = Arc::new(メッシュ);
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
