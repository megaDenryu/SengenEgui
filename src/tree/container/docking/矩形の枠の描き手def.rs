//! 矩形の枠の描き手。枠・タブバー・タブを角のない矩形で描く、既定の枠の描き手。

use super::枠の描き手def::枠の描き手;
use super::枠を描く材料def::枠を描く材料;

/// 矩形の枠の描き手とは、枠を角のない矩形で描く、既定の枠の描き手のことである。
/// 下に、中身の地（塗るときだけ `panel_fill`）・タブバーの地（`faint_bg_color`）・乗った奥のタブの地（`widgets.hovered.weak_bg_fill`）・
/// 前のタブの地（`selection.bg_fill`）を、上に枠の縁の線（`widgets.noninteractive.bg_stroke`。内側）を描く。
#[derive(Clone, Copy, Debug, Default)]
pub struct 矩形の枠の描き手;

impl<P> 枠の描き手<P> for 矩形の枠の描き手 {
    fn 中身の下に描く(
        &self, 材料: &枠を描く材料<'_, P>, 描き先: &mut Vec<egui::Shape>
    ) {
        let 見た目 = 材料.見た目;
        if 材料.中身の地を塗るか {
            描き先.push(egui::Shape::rect_filled(
                材料.中身の矩形,
                0.0,
                見た目.panel_fill,
            ));
        }
        描き先.push(egui::Shape::rect_filled(
            材料.タブバーの矩形,
            0.0,
            見た目.faint_bg_color,
        ));
        for タブ in 材料.奥のタブ.iter().filter(|タブ| タブ.乗っているか) {
            let 地 = 見た目.widgets.hovered.weak_bg_fill;
            描き先.push(egui::Shape::rect_filled(タブ.矩形, 0.0, 地));
        }
        if let Some(タブ) = 材料.前のタブ {
            描き先.push(egui::Shape::rect_filled(
                タブ.矩形,
                0.0,
                見た目.selection.bg_fill,
            ));
        }
    }

    fn 中身の上に描く(
        &self, 材料: &枠を描く材料<'_, P>, 描き先: &mut Vec<egui::Shape>
    ) {
        let 縁の線 = 材料.見た目.widgets.noninteractive.bg_stroke;
        描き先.push(egui::Shape::rect_stroke(
            材料.枠の矩形,
            0.0,
            縁の線,
            egui::StrokeKind::Inside,
        ));
    }
}
