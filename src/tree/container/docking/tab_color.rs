//! タブの色の決め方と、「×」にポインタが乗ったときの塗り。前に出ているタブは地が強調色なので、題名と印（アイコンと「×」）を強調色の上の文字色で描く。
//! 「×」に乗ると「×」の下に小さな地を塗る。タブの地は枠の描き手が塗る。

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

/// 「×」にポインタが乗っていれば、「×」の下に小さな地を塗る。地は帯の矩形で切り取る。
pub(super) fn 閉じるの地を塗る(
    ui: &egui::Ui,
    描き手: &egui::Painter,
    閉じる矩形: egui::Rect,
    帯の矩形: egui::Rect,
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
        地.intersect(帯の矩形),
        閉じるの地の角丸,
        ui.visuals().widgets.active.weak_bg_fill,
    );
}
