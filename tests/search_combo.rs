//! 検索つき選択欄が、一覧を開くと全項目を出し、絞り込みの文字を入れるとそれを含む項目だけに絞り、
//! 絞った先頭を Enter で選べることを確かめる。

mod common;

use common::output::{入力を指定して描画する, 文字を描いたか};
use common::{キー押下, ボタンの出来事, 文字入力};
use sengen_egui::{ノード, 検索つき選択欄, 選択肢};

#[derive(Clone, PartialEq, Debug)]
enum 応答 {
    選んだ(&'static str),
}

fn 木を組む() -> ノード<応答> {
    検索つき選択欄(
        "ポケモン",
        "リザードン",
        vec![
            選択肢("ピカチュウ", 応答::選んだ("ピカチュウ")),
            選択肢("リザードン", 応答::選んだ("リザードン")),
            選択肢("ライチュウ", 応答::選んだ("ライチュウ")),
        ],
    )
    .into()
}

fn 描く(
    eguiの本体: &egui::Context,
    出来事一覧: Vec<egui::Event>,
) -> (Vec<応答>, egui::FullOutput) {
    入力を指定して描画する(
        eguiの本体,
        egui::RawInput {
            events: 出来事一覧,
            ..Default::default()
        },
        &木を組む,
    )
}

fn 一覧を開く(eguiの本体: &egui::Context) {
    let 位置 = egui::pos2(30.0, 20.0);
    let _ = 描く(eguiの本体, vec![]);
    let _ = 描く(eguiの本体, vec![egui::Event::PointerMoved(位置)]);
    let _ = 描く(
        eguiの本体,
        vec![ボタンの出来事(
            位置,
            egui::PointerButton::Primary,
            true,
        )],
    );
    let _ = 描く(
        eguiの本体,
        vec![ボタンの出来事(
            位置,
            egui::PointerButton::Primary,
            false,
        )],
    );
    for _ in 0..3 {
        let _ = 描く(eguiの本体, vec![]);
    }
}

#[test]
fn 開くと全項目が並び文字を入れると含む項目だけになる() {
    let eguiの本体 = egui::Context::default();
    一覧を開く(&eguiの本体);
    let (_, 開いた出力) = 描く(&eguiの本体, vec![]);
    assert!(文字を描いたか(&開いた出力, "ピカチュウ"));
    assert!(文字を描いたか(&開いた出力, "ライチュウ"));
    let _ = 描く(&eguiの本体, vec![文字入力("ピカ")]);
    let (_, 絞った出力) = 描く(&eguiの本体, vec![]);
    assert!(文字を描いたか(&絞った出力, "ピカチュウ"));
    assert!(!文字を描いたか(&絞った出力, "ライチュウ"));
}

#[test]
fn 絞った先頭をエンターで選べる() {
    let eguiの本体 = egui::Context::default();
    一覧を開く(&eguiの本体);
    let _ = 描く(&eguiの本体, vec![文字入力("チュウ")]);
    let _ = 描く(&eguiの本体, vec![]);
    let (応答一覧, _) = 描く(
        &eguiの本体,
        vec![キー押下(egui::Key::Enter, egui::Modifiers::default())],
    );
    assert_eq!(応答一覧, vec![応答::選んだ("ピカチュウ")]);
}
