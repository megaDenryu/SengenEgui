//! タブの帯の端に置く小さなボタン(タブを足す「+」と、入りきらないタブをまとめる「…」)を置き、その状態で使う印の色を枠の描き手へ聞く。
//! 印は、アイコンを渡したときはアイコン、渡さないときは字で描く。どちらも、枠の描き手が決めた印の色で塗り直す。

use super::tab_color::強調色の上の文字色;
use super::タブの色を決める材料def::{
    タブの印が載る地, タブの色を決める材料
};
use super::枠の描き手def::枠の描き手;
use crate::tree::container::メニューを開くボタンを描く::メニューの印;
use crate::tree::input::印のアイコンのボタンの土台を組む;

pub(super) fn ボタンを描く<P>(
    ui: &mut egui::Ui,
    矩形: egui::Rect,
    描き手: &dyn 枠の描き手<P>,
    印: メニューの印<'_>,
) -> egui::Response {
    let 層 = ui.layer_id();
    let 図形の始まり = ui
        .ctx()
        .graphics(|描画層| 描画層.get(層).map_or(0, |図形| 図形.next_idx().0));
    let (土台, 描けなかった理由) = match 印 {
        メニューの印::文字(文字) => (egui::Button::new(egui::RichText::new(文字)), None),
        メニューの印::アイコン(印のアイコン) => {
            印のアイコンのボタンの土台を組む(
                ui,
                &印のアイコン.アイコン,
                印のアイコン.一辺指定,
            )
        }
    };
    let mut 反応 = ui.put(矩形, 土台.frame_when_inactive(false));
    if let Some(理由) = 描けなかった理由 {
        反応 = 理由.反応へ付ける(反応);
    }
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
        // ボタンの反応が決まった後に、印の文字かアイコンの色だけを塗り直す。枠や印の位置は egui が決める。アイコンは、画像を貼った矩形の塗りの色が貼る色になる。
        ui.ctx().graphics_mut(|描画層| {
            let 図形 = 描画層.entry(層);
            for 番号 in 図形の始まり..図形.next_idx().0 {
                図形.mutate_shape(egui::layers::ShapeIdx(番号), |図形| {
                    match &mut 図形.shape {
                        egui::Shape::Text(文字) => 文字.override_text_color = Some(色),
                        egui::Shape::Rect(貼った矩形) if 貼った矩形.brush.is_some() => {
                            貼った矩形.fill = 色
                        }
                        _ => {}
                    }
                });
            }
        });
    }
    反応
}
