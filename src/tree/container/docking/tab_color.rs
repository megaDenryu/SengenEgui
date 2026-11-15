//! タブの色の決め方と、ポインタが乗ったときの塗り。前に出ているタブは地が強調色なので、題名と印（アイコンと「×」）を強調色の上の文字色で描く。
//! 前に出ていないタブは、ポインタが乗ると地をポインタが乗った部品の色で塗り、「×」に乗ると「×」の下に小さな地を塗る。

use crate::theme::選ばれた項目と範囲選択の色;

const 閉じるの地の大きさ: f32 = 16.0;
const 閉じるの地の角丸: f32 = 3.0;

/// 前に出ているタブの題名と印の色。テーマの強調色の上の文字の色で、テーマが決めていなければ強い文字色にする。
pub(super) fn 前に出ているタブの文字の色(ui: &egui::Ui) -> egui::Color32 {
    選ばれた項目と範囲選択の色::一時記憶から読む(ui)
        .選ばれた項目の文字色()
        .unwrap_or_else(|| ui.visuals().strong_text_color())
}

/// アイコンと「×」の色。前に出ているタブは強調色の上の文字色、そうでなければ弱い文字色で、ポインタが乗れば強い文字色にする。
pub(super) fn 印の色(
    ui: &egui::Ui, 前に出ている: bool, 乗っている: bool
) -> egui::Color32 {
    if 前に出ている {
        前に出ているタブの文字の色(ui)
    } else if 乗っている {
        ui.visuals().strong_text_color()
    } else {
        ui.visuals().weak_text_color()
    }
}

/// 乗ったタブの塗りとは、ポインタが乗ったタブの地を塗るための、題名より下に取っておいた地の図形の場所と、帯の矩形と、前に出ているかの組のことである。
pub(super) struct 乗ったタブの塗り {
    pub(super) 地の場所: egui::layers::ShapeIdx,
    pub(super) 帯の矩形: egui::Rect,
    pub(super) 前に出ている: bool,
}

impl 乗ったタブの塗り {
    /// 前に出ていないタブにポインタが乗っていれば、タブの地を塗る。前に出ているタブの地は、題名を描くときに選択の色で塗ってある。
    pub(super) fn 塗る(
        &self,
        ui: &egui::Ui,
        描き手: &egui::Painter,
        タブの矩形: egui::Rect,
        乗っている: bool,
    ) {
        if self.前に出ている || !乗っている {
            return;
        }
        let 地 = egui::epaint::RectShape::filled(
            タブの矩形.intersect(self.帯の矩形),
            0.0,
            ui.visuals().widgets.hovered.weak_bg_fill,
        );
        描き手.set(self.地の場所, 地);
    }

    /// 「×」にポインタが乗っていれば、「×」の下に小さな地を塗る。
    pub(super) fn 閉じるの地を塗る(
        &self,
        ui: &egui::Ui,
        描き手: &egui::Painter,
        閉じる矩形: egui::Rect,
        乗っている: bool,
    ) {
        if !乗っている {
            return;
        }
        let 地 = egui::Rect::from_center_size(
            閉じる矩形.center(),
            egui::vec2(閉じるの地の大きさ, 閉じるの地の大きさ),
        );
        描き手.rect_filled(
            地.intersect(self.帯の矩形),
            閉じるの地の角丸,
            ui.visuals().widgets.active.weak_bg_fill,
        );
    }
}
