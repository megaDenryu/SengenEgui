//! 足場テスト。数値入力と確定時のみ発行の一行テキスト入力の「打ちかけの間の装飾」が、
//! 打ってから確定するまでの間だけ枠線を描くことを確かめる。

mod common;

use common::output::入力を指定して描画する;
use common::{キー押下, 左クリックする, 描画する, 文字入力};
use sengen_egui::{
    ノード, スタイル, 一行テキスト入力, 余白画素, 子, 数値入力, 枠線の色, 縦積み, 色,
};

#[derive(Clone, PartialEq, Debug)]
enum 応答 {
    数(f64),
    文字(String),
}

const 枠の色: 色 = 色::from_rgb(255, 0, 255);
const 装飾: スタイル = スタイル {
    内余白: Some(余白画素(2)),
    枠線色: Some(枠線の色::指定の色(枠の色)),
    ..スタイル::無指定
};
const 欄の位置: egui::Pos2 = egui::pos2(20.0, 18.0);

fn 数値入力の木() -> ノード<応答> {
    縦積み(子![
        数値入力(1.0_f64, 0.0..=100.0, 応答::数)
            .操作を終えたら発する(応答::数)
            .打ちかけの間の装飾(装飾)
    ])
    .into()
}

fn 確定時のみの欄の木() -> ノード<応答> {
    縦積み(子![
        一行テキスト入力("値", 応答::文字)
            .確定時のみ発行("確定")
            .打ちかけの間の装飾(装飾)
    ])
    .into()
}

fn 毎キーの欄の木() -> ノード<応答> {
    縦積み(子![
        一行テキスト入力("値", 応答::文字).打ちかけの間の装飾(装飾)
    ])
    .into()
}

fn 枠を描いたか(
    本体: &egui::Context,
    出来事: Vec<egui::Event>,
    木を組む: &dyn Fn() -> ノード<応答>,
) -> bool {
    let 入力 = egui::RawInput {
        events: 出来事,
        ..Default::default()
    };
    入力を指定して描画する(本体, 入力, 木を組む)
        .1
        .shapes
        .iter()
        .any(|切り抜いた図形| {
            matches!(&切り抜いた図形.shape, egui::Shape::Rect(矩形) if 矩形.stroke.color == 枠の色)
        })
}

#[test]
fn 数値入力は打ってから確定するまで枠を描く() {
    let 本体 = egui::Context::default();
    let _ = 左クリックする(&本体, 欄の位置, &数値入力の木);
    assert!(!枠を描いたか(&本体, vec![], &数値入力の木));
    let 全部を選ぶ = キー押下(egui::Key::A, egui::Modifiers::COMMAND);
    let _ = 描画する(&本体, vec![全部を選ぶ], &数値入力の木);
    assert!(枠を描いたか(&本体, vec![文字入力("4")], &数値入力の木));
    assert!(枠を描いたか(&本体, vec![], &数値入力の木));
    let 確定 = キー押下(egui::Key::Enter, egui::Modifiers::NONE);
    assert!(!枠を描いたか(&本体, vec![確定], &数値入力の木));
    assert!(!枠を描いたか(&本体, vec![], &数値入力の木));
}

#[test]
fn 確定時のみの欄は打ちかけの間だけ枠を描く() {
    let 本体 = egui::Context::default();
    let _ = 左クリックする(&本体, 欄の位置, &確定時のみの欄の木);
    assert!(!枠を描いたか(&本体, vec![], &確定時のみの欄の木));
    assert!(枠を描いたか(&本体, vec![文字入力("a")], &確定時のみの欄の木));
    assert!(枠を描いたか(&本体, vec![], &確定時のみの欄の木));
    let 取り消し = キー押下(egui::Key::Escape, egui::Modifiers::NONE);
    assert!(!枠を描いたか(&本体, vec![取り消し], &確定時のみの欄の木));
}

#[test]
fn 毎キー発行の欄は枠を描かない() {
    let 本体 = egui::Context::default();
    let _ = 左クリックする(&本体, 欄の位置, &毎キーの欄の木);
    assert!(!枠を描いたか(&本体, vec![文字入力("a")], &毎キーの欄の木));
}
