//! アイコンのボタンが、押されたら応答を発し、文字と並べても発し、アイコンが読めなくても押せることを確かめる。

mod common;

use common::icon::{見本, 読めない};
use common::左クリックする;
use sengen_egui::{アイコンのボタン, ノード, ボタン};

#[derive(Clone, PartialEq, Debug)]
enum 応答 {
    押した,
}

fn 中央の位置() -> egui::Pos2 {
    egui::pos2(14.0, 14.0)
}

#[test]
fn アイコンのボタンは押されたら応答を発する() {
    let eguiの本体 = egui::Context::default();
    let 応答一覧 = 左クリックする(
        &eguiの本体,
        中央の位置(),
        &|| -> ノード<応答> {
            アイコンのボタン(&見本, "押す", 応答::押した).into()
        },
    );
    assert_eq!(応答一覧, vec![応答::押した]);
}

#[test]
fn 文字の前にアイコンを置いたボタンも押せる() {
    let eguiの本体 = egui::Context::default();
    let 応答一覧 = 左クリックする(
        &eguiの本体,
        中央の位置(),
        &|| -> ノード<応答> {
            ボタン("設定", 応答::押した).前にアイコン(&見本).into()
        },
    );
    assert_eq!(応答一覧, vec![応答::押した]);
}

#[test]
fn 読めないアイコンのボタンも押せる() {
    let eguiの本体 = egui::Context::default();
    let 応答一覧 = 左クリックする(
        &eguiの本体,
        中央の位置(),
        &|| -> ノード<応答> {
            アイコンのボタン(&読めない, "押す", 応答::押した).into()
        },
    );
    assert_eq!(応答一覧, vec![応答::押した]);
}

#[test]
fn 無効のアイコンのボタンは押せない() {
    let eguiの本体 = egui::Context::default();
    let 応答一覧 = 左クリックする(
        &eguiの本体,
        中央の位置(),
        &|| -> ノード<応答> {
            アイコンのボタン(&見本, "押す", 応答::押した)
                .有効(false)
                .into()
        },
    );
    assert!(応答一覧.is_empty());
}
