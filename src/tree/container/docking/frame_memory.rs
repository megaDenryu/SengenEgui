//! ウインドウの枠の記憶。各ウインドウが描くたびに、置き場所と、ウインドウの中の矩形と、パネルを並べる領域と、各枠の矩形を egui の一時記憶へ置く。
//! タブを放したウインドウの描画は、ほかのウインドウの記憶を読んで、放した点がどのウインドウのどの枠の上かを判定する。
//! 矩形はウインドウの中の座標で持ち、画面の点はそのウインドウの置き場所でウインドウの中の点へ直して比べる（screen_place.rs）。
//! 置き場所の分からないビューポートは記憶を持たない（前の記憶を消す）ため、見えないウインドウへタブが落ちることはない。

use super::screen_place::{ビューポートの置き場所, 画面の点};
use crate::layer::重なりの層;
use crate::panel_layout::drop_spot::落とす所;
use crate::panel_layout::{ウインドウの識別子, パネルの置き先};

/// ウインドウの枠の記憶とは、ウインドウが最後に描いたときの、置き場所と、ウインドウの中の矩形と、パネルを並べる領域の矩形と、
/// 各枠の前のパネルと枠の矩形の組のことである。矩形はウインドウの中の座標で持つ。
#[derive(Clone)]
pub(super) struct ウインドウの枠の記憶<P> {
    pub(super) 置き場所: ビューポートの置き場所,
    pub(super) ウインドウの矩形: egui::Rect,
    pub(super) 領域の矩形: egui::Rect,
    pub(super) 枠の並び: Vec<(P, egui::Rect)>,
}

/// ウインドウの中の落とす先とは、ウインドウの中の点でタブを放したときに、パネルをどこへ置くかと、置いたパネルが入る範囲の組か、何もしないかの区別のことである。
pub(super) enum ウインドウの中の落とす先<P> {
    置く(パネルの置き先<P>, egui::Rect),
    何もしない,
}

impl<P: Clone + Send + Sync + 'static> ウインドウの枠の記憶<P> {
    fn 記憶の識別子(
        部品の識別子: egui::Id, ウインドウ: ウインドウの識別子
    ) -> egui::Id {
        部品の識別子.with(("ウインドウの枠", ウインドウ))
    }

    pub(super) fn 一時記憶から読む(
        eguiの本体: &egui::Context,
        部品の識別子: egui::Id,
        ウインドウ: ウインドウの識別子,
    ) -> Option<Self> {
        eguiの本体.data(|記憶域| {
            記憶域.get_temp::<Self>(Self::記憶の識別子(部品の識別子, ウインドウ))
        })
    }

    pub(super) fn 一時記憶へ置く(
        self,
        eguiの本体: &egui::Context,
        部品の識別子: egui::Id,
        ウインドウ: ウインドウの識別子,
    ) {
        eguiの本体.data_mut(|記憶域| {
            記憶域.insert_temp(Self::記憶の識別子(部品の識別子, ウインドウ), self)
        });
    }

    pub(super) fn 一時記憶から消す(
        eguiの本体: &egui::Context,
        部品の識別子: egui::Id,
        ウインドウ: ウインドウの識別子,
    ) {
        eguiの本体.data_mut(|記憶域| {
            記憶域.remove::<Self>(Self::記憶の識別子(部品の識別子, ウインドウ))
        });
    }

    /// 画面の点で放したときの、このウインドウの中の落とす先。点がこのウインドウの外なら None を返す。
    /// 枠の上なら枠のタブにするか枠を分け、パネルの無い領域の上ならいちばん広い枠（空のウインドウでは最初の枠）に置き、それ以外の所（メニューバーなど）では何もしない。
    pub(super) fn find落とす先(
        &self,
        画面の点: 画面の点,
        ウインドウ: ウインドウの識別子,
    ) -> Option<ウインドウの中の落とす先<P>> {
        let 点 = self.置き場所.toウインドウの中の点(画面の点);
        if !self.ウインドウの矩形.contains(点) {
            return None;
        }
        if let Some((目印, 矩形)) = self.枠の並び.iter().find(|(_, 矩形)| 矩形.contains(点))
        {
            let 所 = 落とす所::判定する(*矩形, 点);
            return Some(ウインドウの中の落とす先::置く(
                所.to置き先(目印.clone()),
                所.パネルが入る範囲(*矩形),
            ));
        }
        if self.枠の並び.is_empty() && self.領域の矩形.contains(点) {
            let 置き先 = パネルの置き先::最も広い枠(ウインドウ);
            return Some(ウインドウの中の落とす先::置く(
                置き先,
                self.領域の矩形,
            ));
        }
        Some(ウインドウの中の落とす先::何もしない)
    }

    /// 画面の点で放したらパネルが入る、このウインドウの中の範囲を、前面の層へ選択の色で塗る。
    pub(super) fn 落とす先を塗る(
        &self,
        ui: &egui::Ui,
        画面の点: 画面の点,
        ウインドウ: ウインドウの識別子,
        層の識別子: egui::Id,
    ) {
        let Some(ウインドウの中の落とす先::置く(_, 範囲)) =
            self.find落とす先(画面の点, ウインドウ)
        else {
            return;
        };
        let 選択 = ui.visuals().selection;
        let 描き手 = ui
            .ctx()
            .layer_painter(重なりの層::ドラッグ中の表示.egui上の層(層の識別子));
        描き手.rect_filled(範囲, 0.0, 選択.bg_fill.gamma_multiply(0.35));
        描き手.rect_stroke(範囲, 0.0, 選択.stroke, egui::StrokeKind::Inside);
    }
}
