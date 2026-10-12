//! タブのドラッグの記憶。木は毎フレーム組み直すため、egui の一時記憶へ部品の識別子ごとに置く。
//! egui の一時記憶はすべてのビューポートで共有されるため、あるウインドウで始めたドラッグを、別のウインドウの描画からも読める。
//! 画面の点とは、どのウインドウにも依らない、モニターの左上を原点とする論理画素の座標の点のことである。
//! ウインドウの中の点は、そのウインドウの原点（中の左上の画面の点）を足すと画面の点になる。

use crate::panel_layout::ウインドウの識別子;

/// タブのドラッグとは、利用者がドラッグしているタブのパネルと、ドラッグを始めたウインドウと、元の枠の大きさと、最後に分かったポインタの画面の点の組のことである。
#[derive(Clone)]
pub(super) struct タブのドラッグ<P> {
    pub(super) パネル: P,
    pub(super) 元のウインドウ: ウインドウの識別子,
    pub(super) 元の枠の大きさ: egui::Vec2,
    pub(super) 画面の点: egui::Pos2,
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

/// 今描いているビューポートの原点。OS がウインドウの位置を知らせないとき（試験や、位置を取れない環境）は、画面の左上を原点とみなす。
pub(super) fn 今のビューポートの原点(eguiの本体: &egui::Context) -> egui::Vec2 {
    eguiの本体.input(|入力| {
        入力
            .viewport()
            .inner_rect
            .map_or(egui::Vec2::ZERO, |矩形| 矩形.min.to_vec2())
    })
}
