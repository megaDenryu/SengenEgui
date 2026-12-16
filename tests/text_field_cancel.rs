//! 一行テキスト入力の「取り消したら」指定を、合成した入力でテストする。
//! 確定時のみ発行の欄で Escape を押したフレームと、値を変えずに Enter か焦点の喪失で欄を離れたフレームに、
//! 取り消しの応答が1回だけ出て値の応答が出ないこと、値を変えて確定したフレームには値の応答だけが出ることを、
//! 発した応答の列で調べる。

mod common;

use sengen_egui::{ノード, 一行テキスト入力, 子, 縦積み};

#[derive(Clone, PartialEq, Debug)]
enum 応答 {
    文字を変えた(String),
    取り消した,
}

const 入力欄の位置: egui::Pos2 = egui::pos2(30.0, 18.0);
const 何も無い位置: egui::Pos2 = egui::pos2(400.0, 400.0);

fn 確定時のみ発行の欄の木() -> ノード<応答> {
    縦積み(子![
        一行テキスト入力("値", 応答::文字を変えた)
            .確定時のみ発行("確定")
            .取り消したら(応答::取り消した)
    ])
    .into()
}

fn 毎キー発行の欄の木() -> ノード<応答> {
    縦積み(子![
        一行テキスト入力("値", 応答::文字を変えた).取り消したら(応答::取り消した)
    ])
    .into()
}

fn キーを押す(キー: egui::Key) -> Vec<egui::Event> {
    vec![common::キー押下(キー, egui::Modifiers::NONE)]
}

/// 欄を押して焦点を持たせ、文字を1つ打つ。ここまでは何も発行されない。
fn 欄に文字を打つ(
    eguiの本体: &egui::Context, 木を組む: &dyn Fn() -> ノード<応答>
) {
    assert!(common::左クリックする(eguiの本体, 入力欄の位置, 木を組む).is_empty());
    assert!(common::描画する(eguiの本体, vec![common::文字入力("a")], 木を組む).is_empty());
}

#[test]
fn escapeで取り消したフレームに取り消しの応答が1回だけ出て値の応答は出ない() {
    let eguiの本体 = egui::Context::default();
    欄に文字を打つ(&eguiの本体, &確定時のみ発行の欄の木);
    let 取り消し = common::描画する(
        &eguiの本体,
        キーを押す(egui::Key::Escape),
        &確定時のみ発行の欄の木,
    );
    assert_eq!(取り消し, vec![応答::取り消した]);
    assert!(common::描画する(&eguiの本体, vec![], &確定時のみ発行の欄の木).is_empty());
    assert!(common::左クリックする(&eguiの本体, 何も無い位置, &確定時のみ発行の欄の木).is_empty());
}

#[test]
fn 値を変えたenterの確定では値の応答だけが出て取り消しの応答は出ない() {
    let eguiの本体 = egui::Context::default();
    欄に文字を打つ(&eguiの本体, &確定時のみ発行の欄の木);
    let 確定 = common::描画する(
        &eguiの本体,
        キーを押す(egui::Key::Enter),
        &確定時のみ発行の欄の木,
    );
    assert_eq!(確定, vec![応答::文字を変えた("値a".to_string())]);
}

#[test]
fn 値を変えた焦点の喪失の確定では値の応答だけが出て取り消しの応答は出ない() {
    let eguiの本体 = egui::Context::default();
    欄に文字を打つ(&eguiの本体, &確定時のみ発行の欄の木);
    let 確定 = common::左クリックする(&eguiの本体, 何も無い位置, &確定時のみ発行の欄の木);
    assert_eq!(確定, vec![応答::文字を変えた("値a".to_string())]);
}

#[test]
fn 値を変えずにenterを押したフレームに取り消しの応答が1回だけ出る() {
    let eguiの本体 = egui::Context::default();
    assert!(
        common::左クリックする(&eguiの本体, 入力欄の位置, &確定時のみ発行の欄の木).is_empty()
    );
    let 離れた = common::描画する(
        &eguiの本体,
        キーを押す(egui::Key::Enter),
        &確定時のみ発行の欄の木,
    );
    assert_eq!(離れた, vec![応答::取り消した]);
    assert!(common::描画する(&eguiの本体, vec![], &確定時のみ発行の欄の木).is_empty());
}

#[test]
fn 値を変えずに焦点が外れたフレームに取り消しの応答が1回だけ出る() {
    let eguiの本体 = egui::Context::default();
    assert!(
        common::左クリックする(&eguiの本体, 入力欄の位置, &確定時のみ発行の欄の木).is_empty()
    );
    let 離れた = common::左クリックする(&eguiの本体, 何も無い位置, &確定時のみ発行の欄の木);
    assert_eq!(離れた, vec![応答::取り消した]);
}

#[test]
fn 確定時のみ発行でない欄ではescapeを押しても取り消しの応答が出ない() {
    let eguiの本体 = egui::Context::default();
    assert!(common::左クリックする(&eguiの本体, 入力欄の位置, &毎キー発行の欄の木).is_empty());
    let 打った = common::描画する(
        &eguiの本体,
        vec![common::文字入力("a")],
        &毎キー発行の欄の木,
    );
    assert_eq!(打った.len(), 1, "{打った:?}");
    let 取り消し = common::描画する(
        &eguiの本体,
        キーを押す(egui::Key::Escape),
        &毎キー発行の欄の木,
    );
    assert!(取り消し.is_empty(), "{取り消し:?}");
}
