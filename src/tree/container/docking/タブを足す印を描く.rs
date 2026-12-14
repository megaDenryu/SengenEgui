//! タブの帯の端に置く小さなボタン(タブを足す「+」と、入りきらないタブをまとめる「…」)を置き、その状態で使う印の色を枠の描き手へ聞く。

use super::tab_color::強調色の上の文字色;
use super::タブの色を決める材料def::{
    タブの印が載る地, タブの色を決める材料
};
use super::枠の描き手def::枠の描き手;

pub(super) fn ボタンを描く<P>(
    ui: &mut egui::Ui,
    矩形: egui::Rect,
    描き手: &dyn 枠の描き手<P>,
    印: &str,
) -> egui::Response {
    let 層 = ui.layer_id();
    let 図形の始まり = ui
        .ctx()
        .graphics(|描画層| 描画層.get(層).map_or(0, |図形| 図形.next_idx().0));
    let 反応 = ui.put(矩形, egui::Button::new(印).frame_when_inactive(false));
    let 地を塗るか = ui.visuals().button_frame
        && (反応.hovered() || 反応.is_pointer_button_down_on() || 反応.has_focus());
    let 材料 = タブの色を決める材料 {
        前に出ているか: false,
        ポインタが乗っているか: 反応.hovered(),
        見た目: ui.visuals(),
        強調色の上の文字色: 強調色の上の文字色(ui),
        載る地: タブの印が載る地::タブバー,
        印の下に重なる色: 地を塗るか.then(|| ui.style().interact(&反応).weak_bg_fill),
    };
    if let Some(色) = 描き手.タブを足す印の色(&材料) {
        let 色 = 色.gamma_multiply(ui.painter().opacity());
        // ボタンの反応が決まった後に「+」の文字だけを塗り直す。枠や文字の位置は egui が決める。
        ui.ctx().graphics_mut(|描画層| {
            let 図形 = 描画層.entry(層);
            for 番号 in 図形の始まり..図形.next_idx().0 {
                図形.mutate_shape(egui::layers::ShapeIdx(番号), |図形| {
                    if let egui::Shape::Text(文字) = &mut 図形.shape {
                        文字.override_text_color = Some(色);
                    }
                });
            }
        });
    }
    反応
}
