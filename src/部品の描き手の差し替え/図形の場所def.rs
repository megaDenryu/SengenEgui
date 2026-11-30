//! 図形の場所。描く層へ `Shape::Noop` を足して順を取っておき、後から図形を入れる。

use crate::eguiの図形;

/// 図形の場所とは、描く層の中で、後から図形を入れるために取っておいた、描く順の位置のことである。
/// 部品の描き手と枠の描き手は、中身より下に図形を描くために、中身を描く前にこの場所を取る。
pub(crate) struct 図形の場所 {
    筆: egui::Painter,
    順: egui::layers::ShapeIdx,
}

impl 図形の場所 {
    /// 筆の層へ `Noop` を足して、描く順の位置を取る。
    pub(crate) fn 取る(筆: egui::Painter) -> Self {
        let 順 = 筆.add(eguiの図形::Noop);
        Self { 筆, 順 }
    }

    /// 取っておいた位置へ、図形を入れる。図形は、場所を取った筆の切り抜きで切り抜かれる。
    pub(crate) fn 入れる(self, 図形list: Vec<eguiの図形>) {
        self.筆.set(self.順, eguiの図形::Vec(図形list));
    }

    /// 場所を取った後に同じ層へ描かれた図形のうち、文字が空でない最初の文字の矩形を返す。
    /// egui が部品の文字を置いた後に呼ぶ。矩形は、egui が置いた文字の行の外接である（文字の図形の位置へ、文字の配置の矩形を足したもの）。
    /// 文字が空の文字の図形は、文字入力が空のときに egui が足すもので、数えない。
    pub(crate) fn 後に描かれた最初の文字の矩形(&self) -> Option<egui::Rect> {
        self.筆.ctx().graphics(|層の集まり| {
            層の集まり
                .get(self.筆.layer_id())?
                .all_entries()
                .skip(self.順.0 + 1)
                .find_map(|切り抜いた図形| {
                    図形の中の最初の文字の矩形(&切り抜いた図形.shape)
                })
        })
    }
}

fn 図形の中の最初の文字の矩形(図形: &eguiの図形) -> Option<egui::Rect> {
    match 図形 {
        eguiの図形::Text(文字) if !文字.galley.text().is_empty() => {
            Some(文字.galley.rect.translate(文字.pos.to_vec2()))
        }
        eguiの図形::Vec(図形list) => 図形list.iter().find_map(図形の中の最初の文字の矩形),
        _ => None,
    }
}
