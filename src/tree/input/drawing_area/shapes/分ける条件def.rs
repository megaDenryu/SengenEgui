//! 分ける条件。まとめた図を三角形に分けた結果を決める値の全部と、その値だけから分ける処理である。
//! @external 分ける処理は条件だけを読むので、条件が等しいあいだは、前の三角形が今の値と食い違うことが無い。
//! @external 分ける処理は egui の `Tessellator` であり、egui が図形を分けるときと同じ設定を使うので、見た目は変わらない。基準の原点から移すときは単精度で足すので、図の座標と倍率の積が100万を超える所では、0.1画素ほどずれうる。

use egui::epaint::{TessellationOptions, Tessellator};

use super::まとめた図def::まとめた図;
use crate::measure::{縦横の論理画素, 論理画素};
use crate::tree::input::drawing_area::coordinate_map::欄の座標の写し;
use crate::tree::input::drawing_area::figure_scale::図の単位あたりの論理画素;
use crate::tree::input::drawing_area::view::二次元の視点;

/// 画素の条件とは、egui が図形を三角形に分けるときに読む、描く先の画素の設定のことである。
#[derive(Clone, Copy, PartialEq)]
pub(super) struct 画素の条件 {
    論理画素あたりの物理画素数: f32,
    設定: TessellationOptions,
    字の下絵の大きさ: [usize; 2], // 小さい円の下絵の座標は、下絵の大きさで割って求める
}

/// 分ける条件とは、三角形に分けた結果を決める値の全部のことである。
#[derive(Clone, PartialEq)]
pub(super) struct 分ける条件 {
    pub(super) 図: まとめた図,
    pub(super) 倍率: 図の単位あたりの論理画素,
    pub(super) 基準の原点: egui::Pos2, // 図の原点を置く画面の位置。平行移動で写せる図では常に (0, 0) で、移動は後で足す
    pub(super) 画素: 画素の条件,
}

impl 画素の条件 {
    pub(super) fn eguiから読む(eguiの本体: &egui::Context) -> Self {
        Self {
            論理画素あたりの物理画素数: eguiの本体.pixels_per_point(),
            設定: eguiの本体.tessellation_options(|設定| *設定),
            字の下絵の大きさ: eguiの本体.fonts(|書体| 書体.texture_atlas().lock().size()),
        }
    }
}

impl 分ける条件 {
    pub(super) fn 分ける(&self, eguiの本体: &egui::Context) -> egui::Mesh {
        let 原点の欄での位置 = 縦横の論理画素::生成する(論理画素::ゼロ, 論理画素::ゼロ);
        let 写し = 欄の座標の写し::生成する(
            二次元の視点::生成する(原点の欄での位置, self.倍率),
            self.基準の原点,
        );
        let mut 図形list = Vec::new();
        self.図.eguiの図形へ(&写し, &mut 図形list);
        let 円の下絵 = eguiの本体.fonts(|書体| 書体.texture_atlas().lock().prepared_discs());
        let mut 分ける道具 = Tessellator::new(
            self.画素.論理画素あたりの物理画素数,
            self.画素.設定,
            self.画素.字の下絵の大きさ,
            円の下絵,
        );
        let mut メッシュ = egui::Mesh::default();
        for 図形 in 図形list {
            分ける道具.tessellate_shape(図形, &mut メッシュ);
        }
        メッシュ
    }
}
