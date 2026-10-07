//! 二次元の描画の欄の描画の試験の共通部。画面の上に50論理画素の余白を空けて欄だけを置いた木を幅400・高さ300の画面へ描き、
//! egui へ出した図形を、切り抜きの矩形と組にして平らに並べて読み取る。欄の視点は `drawing_area::試験の視点` を使う。

use sengen_egui::{ノード, 二次元の描画の欄, 二次元の描画の欄型, 子, 画素};

use super::drawing_area::試験の視点;

/// 図形を描いた欄を置く木を組む関数を、図形を置く前の欄から作る。
pub fn 欄だけの木(
    欄に図形を置く: impl Fn(二次元の描画の欄型<()>) -> 二次元の描画の欄型<()>,
) -> ノード<()> {
    let 欄 = 欄に図形を置く(二次元の描画の欄("欄", |_| ()).視点(試験の視点()));
    sengen_egui::縦積み(子![sengen_egui::余白(画素(50.0)), 欄]).into()
}

/// 木を組む関数で1フレーム描き、描いた図形を、切り抜きの矩形と組にして平らに並べて返す。
/// 欄の矩形は画面の矩形と重ならないため、欄の図形の切り抜きは欄の矩形である。
pub fn 描いた図形(
    eguiの本体: &egui::Context,
    木を組む: &dyn Fn() -> ノード<()>,
) -> Vec<(egui::Rect, egui::Shape)> {
    let 入力 = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(400.0, 300.0),
        )),
        ..Default::default()
    };
    let 出力 = eguiの本体.run(入力, |eguiの本体| {
        let _ = 木を組む().画面の全体へ地を塗らずに描画して集める(eguiの本体);
    });
    let mut 集まり = Vec::new();
    for 切り抜いた図形 in 出力.shapes {
        平らに並べる(切り抜いた図形.clip_rect, 切り抜いた図形.shape, &mut 集まり);
    }
    集まり
}

fn 平らに並べる(
    切り抜き: egui::Rect,
    図形: egui::Shape,
    集まり: &mut Vec<(egui::Rect, egui::Shape)>,
) {
    match 図形 {
        egui::Shape::Vec(図形一覧) => 図形一覧
            .into_iter()
            .for_each(|中| 平らに並べる(切り抜き, 中, 集まり)),
        図形 => 集まり.push((切り抜き, 図形)),
    }
}

/// 描いた図形のうち、文字列がちょうど渡した文字列の文字の色を、描いた順に返す。
pub fn 文字の色の並び(
    図形一覧: &[(egui::Rect, egui::Shape)],
    文字列: &str,
) -> Vec<egui::Color32> {
    図形一覧
        .iter()
        .filter_map(|(_, 図形)| match 図形 {
            egui::Shape::Text(文字) if 文字.galley.text() == 文字列 => {
                Some(文字.fallback_color)
            }
            _ => None,
        })
        .collect()
}
