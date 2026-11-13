//! テーマの文字の基準サイズと入力欄の面の色が、egui の様式と見た目へ書かれ、未指定なら egui の既定のまま残ることを確かめる。

use egui::Color32;
use sengen_egui::{テーマ, 明暗, 画素};

const 入力欄の色: Color32 = Color32::from_rgb(250, 248, 240);

fn 適用した本体(テーマ: テーマ) -> egui::Context {
    let eguiの本体 = egui::Context::default();
    テーマ.適用する(&eguiの本体);
    eguiの本体
}

#[test]
fn 文字の基準サイズは本文とボタンと等幅の大きさになり見出しは変わらない() {
    let テーマ = テーマ {
        文字の基準サイズ: Some(画素(11.0)),
        ..テーマ::基調から作る(明暗::淡色)
    };
    let 様式 = 適用した本体(テーマ).style();
    let 既定 = egui::Style::default();
    for 種類 in [
        egui::TextStyle::Body,
        egui::TextStyle::Button,
        egui::TextStyle::Monospace,
    ] {
        assert_eq!(様式.text_styles[&種類].size, 11.0);
    }
    assert_eq!(
        様式.text_styles[&egui::TextStyle::Heading].size,
        既定.text_styles[&egui::TextStyle::Heading].size
    );
}

#[test]
fn 入力欄の面の色はテキスト入力の地になる() {
    let テーマ = テーマ {
        入力欄の面の色: Some(入力欄の色),
        地の色: Some(Color32::from_rgb(20, 20, 20)),
        ..テーマ::基調から作る(明暗::濃色)
    };
    let 見た目 = 適用した本体(テーマ).style().visuals.clone();
    assert_eq!(見た目.extreme_bg_color, 入力欄の色);
    assert_eq!(見た目.text_edit_bg_color, Some(入力欄の色));
}

#[test]
fn 指定しなければ文字の大きさと入力欄の地は変わらない() {
    let 様式 = 適用した本体(テーマ::基調から作る(明暗::濃色)).style();
    let 既定 = egui::Style::default();
    assert_eq!(
        様式.text_styles[&egui::TextStyle::Body].size,
        既定.text_styles[&egui::TextStyle::Body].size
    );
    assert_eq!(
        様式.visuals.text_edit_bg_color,
        egui::Visuals::dark().text_edit_bg_color
    );
}
