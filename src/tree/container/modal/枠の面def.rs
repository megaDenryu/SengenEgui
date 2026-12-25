//! @contract モーダルの枠の面は、モーダルの枠を置く egui の `Area` を組み、egui が覚えた大きさを読む。置く位置は `モーダルの枠を置く回` が決める。

use crate::layer::重なりの層;

// @contract モーダルの枠の面とは、モーダルの枠を置く egui の `Area` を、識別子で指す値のことである。
#[derive(Clone, Copy)]
pub(super) struct モーダルの枠の面(pub(super) egui::Id);

impl モーダルの枠の面 {
    pub(super) fn read覚えた大きさ(
        self, eguiの本体: &egui::Context
    ) -> Option<egui::Vec2> {
        egui::AreaState::load(eguiの本体, self.0).and_then(|面| 面.size)
    }

    // @coupled egui の `Modal` の既定の面から置き場所だけを替える。egui を上げるときは、既定の面の指定と突き合わせる。
    pub(super) fn to位置を指定したarea(
        self,
        合わせる点: egui::Align2,
        位置: egui::Pos2,
    ) -> egui::Area {
        egui::Area::new(self.0)
            .kind(egui::UiKind::Modal)
            .sense(egui::Sense::hover())
            .pivot(合わせる点)
            .fixed_pos(位置)
            .order(重なりの層::開いたメニューとモーダル.eguiへ渡す順位())
            .interactable(true)
    }
}
