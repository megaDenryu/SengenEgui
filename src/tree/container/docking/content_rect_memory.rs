//! パネルが使った矩形を描画ごとに覚え、同じパネルの直前の矩形だけを枠の描き手へ渡す。

use crate::measure::論理画素の矩形;

pub(super) fn 中身が使った矩形を覚え直す(
    ui: &egui::Ui,
    識別子: egui::Id,
    中身の矩形: egui::Rect,
    今回: Option<egui::Rect>,
) -> Option<論理画素の矩形> {
    let 描画の番号 = ui.ctx().cumulative_pass_nr();
    let 前回 = ui.data_mut(|記憶| {
        let 前回 = 記憶
            .get_temp::<(u64, Option<egui::Rect>)>(識別子)
            .filter(|(番号, _)| 番号.checked_add(1) == Some(描画の番号));
        記憶.insert_temp(識別子, (描画の番号, 今回));
        前回.and_then(|(_, 矩形)| 矩形)
    });
    if 前回 != 今回 {
        ui.ctx().request_repaint();
    }
    let 矩形 = 前回?.intersect(中身の矩形).intersect(ui.clip_rect());
    矩形.is_positive().then(|| 論理画素の矩形::eguiの矩形から作る(矩形))
}
