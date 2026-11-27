//! タブの色。題名と印（アイコンと「×」）の色を枠の描き手へ聞き、「×」にポインタが乗ったときの小さな地を塗る。
//! タブの地は枠の描き手が塗る。

use super::tab::一つのタブ;
use super::タブの色を決める材料def::タブの色を決める材料;
use crate::theme::選ばれた項目と範囲選択の色;

const 閉じるの地の大きさ: f32 = 16.0;
const 閉じるの地の角丸: f32 = 3.0;

/// 強調色の上に載せる文字の色。テーマの強調色の上の文字の色で、テーマが決めていなければ強い文字色にする。
fn 強調色の上の文字色(ui: &egui::Ui) -> egui::Color32 {
    選ばれた項目と範囲選択の色::一時記憶から読む(ui)
        .選ばれた項目の文字色()
        .unwrap_or_else(|| ui.visuals().strong_text_color())
}

impl<P> 一つのタブ<'_, P> {
    /// 題名の色を、枠の描き手に聞く。
    pub(super) fn 題名の色(
        &self,
        ui: &egui::Ui,
        ポインタが乗っているか: bool,
    ) -> egui::Color32 {
        self.枠の描き手
            .タブの題名の色(&self.色を決める材料(ui, ポインタが乗っているか))
    }

    /// アイコンか「×」の色を、枠の描き手に聞く。
    pub(super) fn 印の色(
        &self, ui: &egui::Ui, ポインタが乗っているか: bool
    ) -> egui::Color32 {
        self.枠の描き手
            .タブの印の色(&self.色を決める材料(ui, ポインタが乗っているか))
    }

    fn 色を決める材料<'見た目>(
        &self,
        ui: &'見た目 egui::Ui,
        ポインタが乗っているか: bool,
    ) -> タブの色を決める材料<'見た目> {
        タブの色を決める材料 {
            前に出ているか: self.前に出ているか,
            ポインタが乗っているか,
            見た目: ui.visuals(),
            強調色の上の文字色: 強調色の上の文字色(ui),
        }
    }

    /// 「×」にポインタが乗っていれば、「×」の下に小さな地を塗る。地は帯の矩形で切り取る。
    pub(super) fn 閉じるボタンの地を塗る(
        &self,
        ui: &egui::Ui,
        描き手: &egui::Painter,
        閉じるボタンの矩形: egui::Rect,
        ポインタが乗っているか: bool,
    ) {
        if !ポインタが乗っているか {
            return;
        }
        let 地 = egui::Rect::from_center_size(
            閉じるボタンの矩形.center(),
            egui::vec2(閉じるの地の大きさ, 閉じるの地の大きさ),
        );
        描き手.rect_filled(
            地.intersect(self.帯の矩形),
            閉じるの地の角丸,
            ui.visuals().widgets.active.weak_bg_fill,
        );
    }
}
