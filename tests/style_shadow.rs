//! スタイルの影が、枠の塗りの下へ、指定した色・ずれ・ぼかしの影として描かれることを確かめる。

mod common;

use common::output::入力を指定して描画する;
use common::shapes::{塗った矩形, 平らな図形};
use sengen_egui::{
    スタイル, ノード, 余白の画素, 子, 影の指定, 文字表示, 縦積み, 色, 角丸の画素
};

const 影の色: 色 = 色::from_rgba_premultiplied(0, 0, 80, 120);
const 面の色: 色 = 色::from_rgb(240, 240, 200);

const 影つきのカード: スタイル = スタイル {
    背景色: Some(面の色),
    影: Some(影の指定::新規(
        影の色,
        余白の画素::生成する(4),
        余白の画素::生成する(6),
        角丸の画素::生成する(8),
    )),
    ..スタイル::無指定
};

fn 描いた図形(装飾: スタイル) -> Vec<egui::Shape> {
    let eguiの本体 = egui::Context::default();
    let 木を組む =
        move || -> ノード<()> { 縦積み(子![文字表示("カード")]).装飾(装飾).into() };
    let (_, 出力) =
        入力を指定して描画する(&eguiの本体, egui::RawInput::default(), &木を組む);
    平らな図形(&出力)
}

#[test]
fn 影の指定は枠の塗りからずらした位置に指定の色とぼかしで描かれる() {
    let 図形一覧 = 描いた図形(影つきのカード);
    let 面 = 塗った矩形(&図形一覧, 面の色);
    let 影 = 塗った矩形(&図形一覧, 影の色);
    assert_eq!(面.len(), 1);
    assert_eq!(影.len(), 1);
    assert_eq!(影[0].rect.min - 面[0].rect.min, egui::vec2(4.0, 6.0));
    assert_eq!(影[0].rect.size(), 面[0].rect.size());
    assert_eq!(影[0].blur_width, 8.0);
}

#[test]
fn 影を指定しなければ影は描かれない() {
    let 影なし = スタイル {
        影: None,
        ..影つきのカード
    };
    let 図形一覧 = 描いた図形(影なし);
    assert!(塗った矩形(&図形一覧, 影の色).is_empty());
    assert_eq!(塗った矩形(&図形一覧, 面の色).len(), 1);
}

#[test]
fn 影だけを指定しても枠が作られ影が描かれる() {
    let 影だけ = スタイル {
        背景色: None,
        ..影つきのカード
    };
    assert_eq!(塗った矩形(&描いた図形(影だけ), 影の色).len(), 1);
}
