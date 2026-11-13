//! タブの題名の前に置くアイコン。大きさは本文の文字の大きさの正方形で、色は題名の文字と同じ色で貼る。

use crate::icon::アイコン;
use crate::measure::論理画素;
use crate::tree::display::icon::画像を組む;

/// アイコンと題名の間の空き。
pub(super) const アイコンと題名の間: f32 = 4.0;

/// タブに置くアイコンの1辺の論理の大きさ。本文の文字の大きさである。
pub(super) fn 一辺(ui: &egui::Ui) -> f32 {
    egui::TextStyle::Body.resolve(ui.style()).size
}

/// アイコンが題名の前に占める幅。アイコンと題名の間の空きを含む。アイコンが無ければ0である。
pub(super) fn 占める幅(ui: &egui::Ui, アイコン: Option<アイコン>) -> f32 {
    アイコン.map_or(0.0, |_| 一辺(ui) + アイコンと題名の間)
}

/// アイコンを、左端から縦の中央に、指定の色で描く。描けなかったときは、エラー色の枠を同じ大きさで描く。
pub(super) fn 描く(
    ui: &egui::Ui,
    描き手: &egui::Painter,
    アイコン: アイコン,
    左端: f32,
    縦の中央: f32,
    色: egui::Color32,
) {
    let 辺 = 一辺(ui);
    let 矩形 = egui::Rect::from_min_size(egui::pos2(左端, 縦の中央 - 辺 / 2.0), egui::vec2(辺, 辺));
    match アイコン.テクスチャを得る(ui.ctx(), 論理画素::生成する(辺)) {
        Ok(参照) => 画像を組む(参照.into(), 論理画素::生成する(辺))
            .tint(色)
            .paint_at(ui, 矩形),
        Err(_) => {
            描き手.rect_stroke(
                矩形,
                0.0,
                egui::Stroke::new(1.0, ui.visuals().error_fg_color),
                egui::StrokeKind::Inside,
            );
        }
    }
}
