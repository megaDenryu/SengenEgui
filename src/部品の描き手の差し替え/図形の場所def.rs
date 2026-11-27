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
}
