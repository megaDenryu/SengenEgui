//! シーンビューの欄が、左のパネルの残りの領域の全体を矩形として知らせ、何も塗らず、
//! 左のパネルの縁のドラッグで幅を変えると知らせる矩形も変わることを確かめる。

mod common;

use common::scene_view::{
    一フレーム描く, 左のパネルの幅, 左ボタン, 様子を読む
};
use sengen_egui::画素;

#[test]
fn 欄は左のパネルの残りの領域の全体を矩形として知らせる() {
    let eguiの本体 = egui::Context::default();
    let _ = 様子を読む(&eguiの本体, vec![]);
    let 矩形 = 様子を読む(&eguiの本体, vec![]).矩形();
    assert_eq!(矩形.左上().横, 画素(左のパネルの幅));
    assert_eq!(矩形.左上().縦, 画素(0.0));
    assert_eq!(矩形.右下().横, 画素(800.0));
    assert_eq!(矩形.右下().縦, 画素(600.0));
}

#[test]
fn 欄と地を塗らない区画は何も描かない() {
    let eguiの本体 = egui::Context::default();
    let (_, 出力) = 一フレーム描く(&eguiの本体, vec![]);
    let 欄の矩形 = egui::Rect::from_min_max(
        egui::pos2(左のパネルの幅 + 1.0, 0.0),
        egui::pos2(800.0, 600.0),
    );
    let 欄へ描いた図形 = 出力
        .shapes
        .iter()
        .filter(|図形| 図形.shape.visual_bounding_rect().intersects(欄の矩形))
        .count();
    assert_eq!(欄へ描いた図形, 0);
}

#[test]
fn 左のパネルの縁のドラッグで欄の矩形が変わる() {
    let eguiの本体 = egui::Context::default();
    let _ = 様子を読む(&eguiの本体, vec![]);
    let 縁 = egui::pos2(左のパネルの幅, 300.0);
    let 動かした先 = 縁 + egui::vec2(100.0, 0.0);
    let _ = 様子を読む(
        &eguiの本体,
        vec![egui::Event::PointerMoved(縁), 左ボタン(縁, true)],
    );
    for 位置 in [縁.lerp(動かした先, 0.5), 動かした先] {
        let _ = 様子を読む(&eguiの本体, vec![egui::Event::PointerMoved(位置)]);
    }
    let _ = 様子を読む(&eguiの本体, vec![左ボタン(動かした先, false)]);
    let 矩形 = 様子を読む(&eguiの本体, vec![]).矩形();
    assert_eq!(矩形.左上().横, 画素(左のパネルの幅 + 100.0));
    assert_eq!(矩形.右下().横, 画素(800.0));
}
