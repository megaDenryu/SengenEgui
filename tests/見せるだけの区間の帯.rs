//! 見せるだけの区間の帯が、操作を受け付ける区間の帯と同じ図形を描き、ドラッグしても押しても何も発さず、カーソルの形を変えず、
//! 外側の押せる領域の中では帯の上の押下を外側へ届けることを確かめる。

mod common;

use common::drag::左ドラッグする;
use common::range_band::{値, 帯の木, 点};
use sengen_egui::{
    ノード, 付け足せる, 区間の帯の操作, 子, 帯の全体の範囲, 画素, 縦積み, 見せるだけの区間の帯,
};

/// 全体の範囲 0〜100・幅216論理画素で、開始20・終了60・位置80の見せるだけの帯を組む（`帯の木` と同じ寸法）。
fn 見せるだけの帯の木() -> ノード<区間の帯の操作> {
    let Ok(全体) = 帯の全体の範囲::生成する(値(0.0), 値(100.0)) else {
        panic!("0〜100は正しい全体の範囲である");
    };
    見せるだけの区間の帯(全体, 値(20.0), 値(60.0))
        .位置(値(80.0))
        .幅(画素(216.0))
        .into()
}

fn 二回描いた出力(
    木を組む: &dyn Fn() -> ノード<区間の帯の操作>
) -> egui::FullOutput {
    let eguiの本体 = egui::Context::default();
    let _ = common::output::入力を指定して描画する(
        &eguiの本体,
        egui::RawInput::default(),
        木を組む,
    );
    common::output::入力を指定して描画する(
        &eguiの本体,
        egui::RawInput::default(),
        木を組む,
    )
    .1
}

#[test]
fn 操作を受け付ける帯と同じ図形を描く() {
    let 受け付ける帯 = 二回描いた出力(&|| 帯の木(20.0, 60.0, Some(80.0)));
    let 見せるだけの帯 = 二回描いた出力(&見せるだけの帯の木);
    let 図形一覧 = |出力: &egui::FullOutput| -> Vec<egui::Shape> {
        出力.shapes.iter().map(|図形| 図形.shape.clone()).collect()
    };
    assert_eq!(図形一覧(&見せるだけの帯), 図形一覧(&受け付ける帯));
}

#[test]
fn つまみと区間の内側と位置の印と区間の外をドラッグしても何も発さない() {
    for 掴む値 in [20.0, 40.0, 60.0, 90.0] {
        let eguiの本体 = egui::Context::default();
        let 始点 = 点().帯の領域(掴む値);
        let 集まり = 左ドラッグする(
            &eguiの本体,
            始点,
            始点 + egui::vec2(30.0, 0.0),
            &見せるだけの帯の木,
        );
        assert!(集まり.is_empty(), "値 {掴む値} の所: {集まり:?}");
    }
    let 頭 = 点().上の領域(80.0);
    let 集まり = 左ドラッグする(
        &egui::Context::default(),
        頭,
        頭 + egui::vec2(-30.0, 0.0),
        &見せるだけの帯の木,
    );
    assert!(集まり.is_empty(), "位置の印の頭: {集まり:?}");
}

#[test]
fn ポインタを乗せてもカーソルの形を変えない() {
    let eguiの本体 = egui::Context::default();
    let つまみの上 = 点().帯の領域(20.0);
    let _ = common::描画する(&eguiの本体, vec![], &見せるだけの帯の木);
    let 入力 = egui::RawInput {
        events: vec![egui::Event::PointerMoved(つまみの上)],
        ..Default::default()
    };
    let (_, 出力) =
        common::output::入力を指定して描画する(&eguiの本体, 入力, &見せるだけの帯の木);
    assert_eq!(出力.platform_output.cursor_icon, egui::CursorIcon::Default);
}

#[test]
fn 外側の押せる領域の中では帯の上を押すと外側の応答が出る() {
    let 札 = || -> ノード<String> {
        縦積み(子![見せるだけの帯の木().写す(|操作| format!("{操作:?}"))])
            .押されたら発する("外側を押した".to_string())
    };
    let 集まり = common::左クリックする(&egui::Context::default(), 点().帯の領域(40.0), &札);
    assert_eq!(集まり, vec!["外側を押した".to_string()]);
}
