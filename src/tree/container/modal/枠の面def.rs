//! @contract モーダルの枠は、浮かぶ物を置ける領域の中央に置く。

use crate::layer::重なりの層;

// @contract モーダルの枠の面とは、モーダルの枠を置く egui の `Area` を、識別子で指す値のことである。
#[derive(Clone, Copy)]
pub(super) struct モーダルの枠の面(pub(super) egui::Id);

impl モーダルの枠の面 {
    pub(super) fn read覚えた大きさ(
        self,
        eguiの本体: &egui::Context,
    ) -> Option<egui::Vec2> {
        egui::AreaState::load(eguiの本体, self.0).and_then(|面| 面.size)
    }

    // @coupled egui の `Modal` の既定の面から置き場所だけを替える。egui を上げるときは、既定の面の指定と突き合わせる。
    pub(super) fn to中央に置くarea(self, 中央: egui::Pos2) -> egui::Area {
        egui::Area::new(self.0)
            .kind(egui::UiKind::Modal)
            .sense(egui::Sense::hover())
            .pivot(egui::Align2::CENTER_CENTER)
            .fixed_pos(中央)
            .order(重なりの層::開いたメニューとモーダル.eguiへ渡す順位())
            .interactable(true)
    }
}
