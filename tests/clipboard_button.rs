//! 「押したらクリップボードへ写す」を付けたボタンが、押されたときだけ指定の文字列をクリップボードへ写す命令を出し、応答も発することを確かめる。

mod common;

use common::{ボタンの出来事, 描画する};
use sengen_egui::{ノード, ボタン};

#[derive(Clone, PartialEq, Debug)]
enum 応答 {
    写した,
}

fn 写す命令の文字列(出力: &egui::FullOutput) -> Vec<String> {
    出力
        .platform_output
        .commands
        .iter()
        .filter_map(|命令| match 命令 {
            egui::OutputCommand::CopyText(文字列) => Some(文字列.clone()),
            _ => None,
        })
        .collect()
}

fn 描いて出力を得る(
    eguiの本体: &egui::Context,
    出来事一覧: Vec<egui::Event>,
    木を組む: &dyn Fn() -> ノード<応答>,
) -> (Vec<応答>, egui::FullOutput) {
    common::output::入力を指定して描画する(
        eguiの本体,
        egui::RawInput {
            events: 出来事一覧,
            ..Default::default()
        },
        木を組む,
    )
}

#[test]
fn 押したときだけ指定の文字列を写し応答も発する() {
    let eguiの本体 = egui::Context::default();
    let 木を組む = || -> ノード<応答> {
        ボタン("写す", 応答::写した)
            .押したらクリップボードへ写す("貼り付ける文")
            .into()
    };
    let 位置 = egui::pos2(20.0, 20.0);
    let _ = 描画する(&eguiの本体, vec![], &木を組む);
    let (押す前, 出力) = 描いて出力を得る(
        &eguiの本体,
        vec![egui::Event::PointerMoved(位置)],
        &木を組む,
    );
    assert!(押す前.is_empty());
    assert!(写す命令の文字列(&出力).is_empty());
    let (_, 押した出力) = 描いて出力を得る(
        &eguiの本体,
        vec![ボタンの出来事(
            位置,
            egui::PointerButton::Primary,
            true,
        )],
        &木を組む,
    );
    assert!(写す命令の文字列(&押した出力).is_empty());
    let (応答一覧, 放した出力) = 描いて出力を得る(
        &eguiの本体,
        vec![ボタンの出来事(
            位置,
            egui::PointerButton::Primary,
            false,
        )],
        &木を組む,
    );
    assert_eq!(応答一覧, vec![応答::写した]);
    assert_eq!(
        写す命令の文字列(&放した出力),
        vec!["貼り付ける文".to_owned()]
    );
}

#[test]
fn 指定しないボタンは何も写さない() {
    let eguiの本体 = egui::Context::default();
    let 木を組む = || -> ノード<応答> { ボタン("押す", 応答::写した).into() };
    let 位置 = egui::pos2(20.0, 20.0);
    let _ = 描画する(&eguiの本体, vec![], &木を組む);
    let _ = 描いて出力を得る(
        &eguiの本体,
        vec![egui::Event::PointerMoved(位置)],
        &木を組む,
    );
    let _ = 描いて出力を得る(
        &eguiの本体,
        vec![ボタンの出来事(
            位置,
            egui::PointerButton::Primary,
            true,
        )],
        &木を組む,
    );
    let (応答一覧, 出力) = 描いて出力を得る(
        &eguiの本体,
        vec![ボタンの出来事(
            位置,
            egui::PointerButton::Primary,
            false,
        )],
        &木を組む,
    );
    assert_eq!(応答一覧, vec![応答::写した]);
    assert!(写す命令の文字列(&出力).is_empty());
}
