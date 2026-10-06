//! シーンビューの欄が、ポインタの入力の行き先（外にある・上にある・欄で押している）と、
//! キーの入力を受け取っているか（欄の上で押すと受け取り始め、Escape か欄の外を押すとやめ、矢印キーでは離れない）を知らせることを確かめる。

mod common;

use common::scene_view::{左ボタン, 様子を読む};
use common::キー押下;
use sengen_egui::シーンビューの欄とポインタの関係 as 関係;

const 欄の中: egui::Pos2 = egui::pos2(500.0, 300.0);
const 欄の外: egui::Pos2 = egui::pos2(50.0, 300.0);

fn 移る(位置: egui::Pos2) -> Vec<egui::Event> {
    vec![egui::Event::PointerMoved(位置)]
}

fn 押して放す(eguiの本体: &egui::Context, 位置: egui::Pos2) {
    let _ = 様子を読む(
        eguiの本体,
        vec![egui::Event::PointerMoved(位置), 左ボタン(位置, true)],
    );
    let _ = 様子を読む(eguiの本体, vec![左ボタン(位置, false)]);
}

#[test]
fn ポインタが欄の上にあるかを知らせる() {
    let eguiの本体 = egui::Context::default();
    let _ = 様子を読む(&eguiの本体, vec![]);
    let 上 = 様子を読む(&eguiの本体, 移る(欄の中));
    assert_eq!(上.ポインタ(), 関係::上にある);
    assert!(上.ポインタの入力を受け取るか());
    let 外 = 様子を読む(&eguiの本体, 移る(欄の外));
    assert_eq!(外.ポインタ(), 関係::外にある);
    assert!(!外.ポインタの入力を受け取るか());
}

#[test]
fn 欄で押し始めたら外へ出ても押している関係が続く() {
    let eguiの本体 = egui::Context::default();
    let _ = 様子を読む(&eguiの本体, vec![]);
    let 押した = 様子を読む(
        &eguiの本体,
        vec![egui::Event::PointerMoved(欄の中), 左ボタン(欄の中, true)],
    );
    assert_eq!(押した.ポインタ(), 関係::欄で押している);
    let 外へ出た = 様子を読む(&eguiの本体, 移る(欄の外));
    assert_eq!(外へ出た.ポインタ(), 関係::欄で押している);
    let 放した = 様子を読む(&eguiの本体, vec![左ボタン(欄の外, false)]);
    assert_eq!(放した.ポインタ(), 関係::外にある);
}

#[test]
fn 欄の上で押すとキーを受け取り始め_矢印キーでは離れない() {
    let eguiの本体 = egui::Context::default();
    let _ = 様子を読む(&eguiの本体, vec![]);
    assert!(!様子を読む(&eguiの本体, vec![]).キーの入力を受け取るか());
    押して放す(&eguiの本体, 欄の中);
    assert!(様子を読む(&eguiの本体, vec![]).キーの入力を受け取るか());
    for キー in [egui::Key::ArrowLeft, egui::Key::ArrowDown, egui::Key::W] {
        let _ = 様子を読む(&eguiの本体, vec![キー押下(キー, egui::Modifiers::NONE)]);
        assert!(様子を読む(&eguiの本体, vec![]).キーの入力を受け取るか());
    }
}

#[test]
fn escapeを押すとキーを受け取るのをやめる() {
    let eguiの本体 = egui::Context::default();
    let _ = 様子を読む(&eguiの本体, vec![]);
    押して放す(&eguiの本体, 欄の中);
    let _ = 様子を読む(
        &eguiの本体,
        vec![キー押下(egui::Key::Escape, egui::Modifiers::NONE)],
    );
    assert!(!様子を読む(&eguiの本体, vec![]).キーの入力を受け取るか());
}

#[test]
fn 欄の外を押すとキーを受け取るのをやめる() {
    let eguiの本体 = egui::Context::default();
    let _ = 様子を読む(&eguiの本体, vec![]);
    押して放す(&eguiの本体, 欄の中);
    押して放す(&eguiの本体, 欄の外);
    assert!(!様子を読む(&eguiの本体, vec![]).キーの入力を受け取るか());
}
