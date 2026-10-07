//! 装飾の内余白を辺ごとに変えると、枠の中身が左の余白と上の余白の分だけそれぞれずれることを確かめる。
//! 4辺に同じ値しか取れなかったときは、縦と横のずれが等しくなり、この試験は落ちる。

mod common;

use common::output::入力を指定して描画する;
use sengen_egui::{
    スタイル, ノード, 余白の画素, 余白画素, 子, 文字表示, 縦積み
};

const 縦三横二十: スタイル = スタイル {
    内余白: Some(余白画素(3).左右を置き換える(余白の画素::生成する(20))),
    ..スタイル::無指定
};

fn 文字の位置(図形: &egui::Shape, 文字列: &str) -> Option<egui::Pos2> {
    match 図形 {
        egui::Shape::Text(文字) if 文字.galley.text() == 文字列 => Some(文字.pos),
        egui::Shape::Vec(図形一覧) => {
            図形一覧.iter().find_map(|中| 文字の位置(中, 文字列))
        }
        _ => None,
    }
}

fn 中身の位置(装飾: スタイル) -> Option<egui::Pos2> {
    let eguiの本体 = egui::Context::default();
    let 木を組む =
        || -> ノード<()> { 縦積み(子![文字表示("中身")]).装飾(装飾).into() };
    let (_, 出力) =
        入力を指定して描画する(&eguiの本体, egui::RawInput::default(), &木を組む);
    出力
        .shapes
        .iter()
        .find_map(|切り抜いた図形| 文字の位置(&切り抜いた図形.shape, "中身"))
}

#[test]
fn 辺ごとの内余白は中身を左と上へ別々の量だけずらす() {
    let ずれ = 中身の位置(縦三横二十)
        .zip(中身の位置(スタイル::無指定))
        .map(|(あり, なし)| あり - なし);
    assert_eq!(ずれ, Some(egui::vec2(20.0, 3.0)));
}
