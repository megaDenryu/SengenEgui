//! 図形の場所。描く層へ `Shape::Noop` を足して順を取っておき、後から図形を入れる。

use super::描かれた文字def::描かれた文字;
use crate::eguiの図形;

/// 図形の場所とは、描く層の中で、後から図形を入れるために取っておいた、描く順の位置のことである。
/// 部品の描き手と枠の描き手は、中身より下に図形を描くために、中身を描く前にこの場所を取る。
pub(crate) struct 図形の場所 {
    筆: egui::Painter,
    順: egui::layers::ShapeIdx,
}

impl 図形の場所 {
    pub(super) fn 不透明度を当てる(&mut self, 不透明度: f32) {
        self.筆.set_opacity(不透明度);
    }

    /// 筆の層へ `Noop` を足して、描く順の位置を取る。
    pub(crate) fn 取る(筆: egui::Painter) -> Self {
        let 順 = 筆.add(eguiの図形::Noop);
        Self { 筆, 順 }
    }

    /// 取っておいた位置へ、図形を入れる。図形は、場所を取った筆の切り抜きで切り抜かれる。
    pub(crate) fn 入れる(self, 図形list: Vec<eguiの図形>) {
        self.筆.set(self.順, eguiの図形::Vec(図形list));
    }

    /// @contract 場所を取った後に同じ層へ描かれた図形を、描かれた順に、多くて `個数` だけ返す。描かれた図形が足りなければ、短い並びになる。
    pub(crate) fn 直後に描かれた図形list(&self, 個数: usize) -> Vec<eguiの図形> {
        self.筆.ctx().graphics(|描画層map| {
            描画層map
                .get(self.筆.layer_id())
                .into_iter()
                .flat_map(|描画列| 描画列.all_entries().skip(self.順.0 + 1).take(個数))
                .map(|切り抜き範囲つきの図形| 切り抜き範囲つきの図形.shape.clone())
                .collect()
        })
    }

    /// 場所を取った（予約した）後に同じ層へ描かれた図形のうち、中身が空でない最初の文字列の図形を探し、その矩形と色を返す。
    /// egui が部品の文字を置いた後に呼ぶ。矩形は、egui が置いた文字の行の外接矩形である（文字の配置の矩形を、文字の図形の位置の分だけ平行移動したもの）。
    /// 色は、その文字の最初の字を egui が画面に出す色である（`実際に出る文字の色`）。
    /// 中身が空の文字の図形は、文字入力が空のときに egui が追加するものであり、探す対象にしない。
    pub(crate) fn find予約後に描かれた最初の文字列(
        &self,
    ) -> Option<描かれた文字> {
        self.筆.ctx().graphics(|描画層map| {
            描画層map
                .get(self.筆.layer_id())?
                .all_entries()
                .skip(self.順.0 + 1)
                .find_map(|切り抜き範囲つきの図形| {
                    find図形の中の最初の文字列(&切り抜き範囲つきの図形.shape)
                })
        })
    }
}

fn find図形の中の最初の文字列(図形: &eguiの図形) -> Option<描かれた文字> {
    match 図形 {
        eguiの図形::Text(文字) if !文字.galley.text().is_empty() => {
            Some(描かれた文字 {
                矩形: 文字.galley.rect.translate(文字.pos.to_vec2()),
                色: 実際に出る文字の色(文字),
            })
        }
        eguiの図形::Vec(図形list) => 図形list.iter().find_map(find図形の中の最初の文字列),
        _ => None,
    }
}

/// 文字の図形の、最初の字が画面に出る色。egui の描画は、`override_text_color` があればそれを字の頂点の色に使い、
/// 無ければ字の頂点の色を使い、その色が未指定の印（`Color32::PLACEHOLDER`）なら `fallback_color` を使う。
/// 字の頂点を持たない（空白だけの）文字は `None` である。図形は、描き先へ積まれた時点で、使えない部品の薄めが色へ書き込まれているので、ここで読む色は薄めた後の値である。`opacity_factor` は egui が使わない。
fn 実際に出る文字の色(文字: &egui::epaint::TextShape) -> Option<egui::Color32> {
    let 字の頂点の範囲を持つ行 = 文字
        .galley
        .rows
        .iter()
        .find(|行| !行.row.visuals.glyph_vertex_range.is_empty())?;
    let 字の頂点 = 字の頂点の範囲を持つ行
        .row
        .visuals
        .mesh
        .vertices
        .get(字の頂点の範囲を持つ行.row.visuals.glyph_vertex_range.start)?;
    Some(match 文字.override_text_color {
        Some(上書きの色) => 上書きの色,
        None if 字の頂点.color == egui::Color32::PLACEHOLDER => 文字.fallback_color,
        None => 字の頂点.color,
    })
}
