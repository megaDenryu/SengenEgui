//! タブのドラッグの記憶。木は毎フレーム組み直すため、egui の一時記憶へ部品の識別子ごとに置く。
//! egui の一時記憶はすべてのビューポートで共有されるため、あるウインドウで始めたドラッグを、別のウインドウの描画からも読める。
//! 点はウインドウの間で比べられる画面の点で持つ（screen_place.rs）。

use super::screen_place::{ビューポートの置き場所, 画面の点};
use crate::panel_layout::ウインドウの識別子;

/// タブのドラッグとは、利用者がドラッグしているタブのパネルと、ドラッグを始めたウインドウとその置き場所と、元の枠の大きさと、最後に分かったポインタの画面の点の組のことである。
#[derive(Clone)]
pub(super) struct タブのドラッグ<P> {
    pub(super) パネル: P,
    pub(super) 元のウインドウ: ウインドウの識別子,
    pub(super) 元の置き場所: ビューポートの置き場所,
    pub(super) 元の枠の大きさ: egui::Vec2,
    pub(super) 画面の点: 画面の点,
}

impl<P: Clone + Send + Sync + 'static> タブのドラッグ<P> {
    fn 記憶の識別子(部品の識別子: egui::Id) -> egui::Id {
        部品の識別子.with("タブのドラッグ")
    }

    pub(super) fn 一時記憶から読む(
        eguiの本体: &egui::Context,
        部品の識別子: egui::Id,
    ) -> Option<Self> {
        eguiの本体.data(|記憶域| 記憶域.get_temp::<Self>(Self::記憶の識別子(部品の識別子)))
    }

    pub(super) fn 一時記憶へ置く(
        self, eguiの本体: &egui::Context, 部品の識別子: egui::Id
    ) {
        eguiの本体.data_mut(|記憶域| 記憶域.insert_temp(Self::記憶の識別子(部品の識別子), self));
    }

    pub(super) fn 一時記憶から消す(
        eguiの本体: &egui::Context, 部品の識別子: egui::Id
    ) {
        eguiの本体.data_mut(|記憶域| 記憶域.remove::<Self>(Self::記憶の識別子(部品の識別子)));
    }
}
