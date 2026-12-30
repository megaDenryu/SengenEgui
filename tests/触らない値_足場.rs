//! 足場: 触っていない値を、数の欄とスライダーが変えないことを見る。使い終えたら消す。

mod common;

use sengen_egui::{スライダー, ノード, 数値入力};

type 応答 = (&'static str, f32);

fn 欄(値: f32) -> impl Fn() -> ノード<応答> {
    move || {
        数値入力(値, -2000.0..=2000.0, |値| ("変", 値))
            .刻み(0.5)
            .操作を終えたら発する(|値| ("終", 値))
            .into()
    }
}

fn つまみ(値: f32) -> impl Fn() -> ノード<応答> {
    move || {
        スライダー(値, 2.0..=15.0, |値| ("変", 値))
            .刻み(0.5)
            .操作を終えたら発する(|値| ("終", 値))
            .into()
    }
}

fn 触らない(木: &dyn Fn() -> ノード<応答>) -> Vec<応答> {
    let 本体 = egui::Context::default();
    (0..3).flat_map(|_| common::描画する(&本体, vec![], &木)).collect()
}

#[test]
fn 触らない値は変わらない() {
    let mut 出た = Vec::new();
    for 値 in [2500.0, -2500.0, 3.3, 2000.0] {
        出た.push(("欄", 値, 触らない(&欄(値))));
    }
    for 値 in [3.3, 1.0, 20.0, 5.5] {
        出た.push(("つまみ", 値, 触らない(&つまみ(値))));
    }
    assert!(出た.iter().all(|(_, _, 応答)| 応答.is_empty()), "{出た:?}");
}

#[test]
fn 触った値は範囲と刻みに乗る() {
    let 矢印 = |木: &dyn Fn() -> ノード<応答>, キー| {
        let 本体 = egui::Context::default();
        let _ = common::描画する(&本体, vec![], &木);
        let _ = common::描画する(&本体, vec![common::キー押下(egui::Key::Tab, egui::Modifiers::NONE)], &木);
        common::描画する(&本体, vec![common::キー押下(キー, egui::Modifiers::NONE)], &木)
    };
    let 出た = [
        矢印(&欄(2000.0), egui::Key::ArrowUp),
        矢印(&欄(2500.0), egui::Key::ArrowUp),
        矢印(&欄(1999.8), egui::Key::ArrowUp),
        矢印(&つまみ(3.3), egui::Key::ArrowRight),
        矢印(&つまみ(20.0), egui::Key::ArrowRight),
    ];
    let 期待 = [
        vec![],
        vec![("変", 2000.0), ("終", 2000.0)],
        vec![("変", 2000.0), ("終", 2000.0)],
        vec![("変", 4.0), ("終", 4.0)],
        vec![("変", 15.0), ("終", 15.0)],
    ];
    assert_eq!(出た, 期待);
}

#[test]
fn 引いた値は範囲へ収まる() {
    let 引く = |木: &dyn Fn() -> ノード<応答>, 位置: egui::Pos2, 量: f32| {
        common::drag::左ドラッグする(&egui::Context::default(), 位置, 位置 + egui::vec2(量, 0.0), &木)
    };
    let 欄を引いた = 引く(&欄(2500.0), egui::pos2(20.0, 18.0), 60.0);
    let 変: Vec<f32> = 欄を引いた.iter().filter(|(種類, _)| *種類 == "変").map(|(_, 値)| *値).collect();
    assert!(!変.is_empty() && 変.iter().all(|値| *値 == 2000.0), "{欄を引いた:?}");
    let つまみを引いた = 引く(&つまみ(3.3), egui::pos2(20.0, 18.0), 30.0);
    assert!(つまみを引いた.iter().all(|(_, 値)| (値 * 2.0).fract() == 0.0 && (2.0..=15.0).contains(値)), "{つまみを引いた:?}");
    assert!(!つまみを引いた.is_empty());
}
