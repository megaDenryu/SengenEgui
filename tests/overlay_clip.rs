//! 重ねた子の切り取り範囲が、ホバーで膨らむボタンの膨らみと枠線を切らないことを確かめる。

mod common;

use common::output::入力を指定して描画する;
use sengen_egui::{
    ボタン, 大きさを決めた領域, 画素, 画素の組, 重ねる, 重ねる位置
};

/// 出力の図形から、枠線を持つ矩形の図形を、その図形の切り取り範囲と一緒に集める。
fn 枠線を持つ矩形を集める(
    図形: &egui::Shape,
    切り取り範囲: egui::Rect,
    集まり: &mut Vec<(egui::Rect, egui::Rect)>,
) {
    match 図形 {
        egui::Shape::Rect(矩形) if 矩形.stroke.width > 0.0 => {
            集まり.push((切り取り範囲, 矩形.rect))
        }
        egui::Shape::Vec(図形一覧) => 図形一覧
            .iter()
            .for_each(|中| 枠線を持つ矩形を集める(中, 切り取り範囲, 集まり)),
        _ => {}
    }
}

#[test]
fn 下地の右端へ寄せたボタンのホバーの膨らみと枠線は切り取られない() {
    let eguiの本体 = egui::Context::default();
    let 木を組む = || {
        重ねる("重ね", 大きさを決めた領域(画素の組(300.0, 100.0), vec![]))
            .端からの間隔(画素(0.0))
            .上に置く(重ねる位置::右, ボタン("開く", ()))
            .into()
    };
    // 重ねる子は最初の1回で大きさを測り、2回目から見える。3回目にポインタをボタンへ乗せる。
    let _ = 入力を指定して描画する(&eguiの本体, egui::RawInput::default(), &木を組む);
    let _ = 入力を指定して描画する(&eguiの本体, egui::RawInput::default(), &木を組む);
    let ボタンの近く = egui::pos2(8.0 + 300.0 - 20.0, 8.0 + 50.0);
    let 入力 = egui::RawInput {
        events: vec![egui::Event::PointerMoved(ボタンの近く)],
        ..Default::default()
    };
    let _ = 入力を指定して描画する(&eguiの本体, 入力.clone(), &木を組む);
    let (_, 出力) = 入力を指定して描画する(&eguiの本体, 入力, &木を組む);

    let mut 矩形の一覧 = Vec::new();
    for 切り抜いた図形 in &出力.shapes {
        枠線を持つ矩形を集める(
            &切り抜いた図形.shape,
            切り抜いた図形.clip_rect,
            &mut 矩形の一覧,
        );
    }
    let 右端のボタンの矩形 = 矩形の一覧
        .iter()
        .filter(|(_, 矩形)| 矩形.max.x > 8.0 + 300.0 - 1.0)
        .collect::<Vec<_>>();
    assert!(
        !右端のボタンの矩形.is_empty(),
        "ホバーしたボタンの枠線付きの矩形が描かれる"
    );
    for (切り取り範囲, 矩形) in 右端のボタンの矩形 {
        assert!(
            切り取り範囲.contains_rect(矩形.expand(0.5)),
            "切り取り範囲 {切り取り範囲:?} が、ホバーで膨らんだボタン {矩形:?} と枠線の外側の半分を含む"
        );
    }
}
