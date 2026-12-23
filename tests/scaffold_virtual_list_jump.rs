//! 足場テスト(使い終えたら消す)。高さを覚える仮想列の「項目を見える所へ一度だけ動かす」を、画面なしで数フレーム回して確かめる。

mod common;

use std::cell::Cell;
use std::rc::Rc;

use sengen_egui::{
    ノード, 文字表示, 画素, 縦積み, 見えている行の範囲, 見える所へ動かす合図, 高さを覚える仮想縦スクロール
};

const 項目数: usize = 5000;

#[derive(Clone, Copy, Debug)]
enum 応答 {
    見えた(見えている行の範囲),
}

fn 一覧(
    合図: Option<(usize, 見える所へ動かす合図)>,
    組んだ数: Rc<Cell<usize>>,
    高さが違うか: bool,
) -> ノード<応答> {
    let 列 = 高さを覚える仮想縦スクロール(
        "仮想",
        項目数,
        画素(20.0),
        &0_u64,
        |番号| 番号,
        move |番号| {
            組んだ数.set(組んだ数.get() + 1);
            let 行: ノード<応答> = 文字表示(format!("行{番号}")).into();
            if 高さが違うか && 番号.is_multiple_of(3) {
                縦積み(vec![行, 文字表示("理由").into(), 文字表示("理由").into()]).into()
            } else {
                行
            }
        },
    )
    .最大高さ(画素(200.0))
    .見えている行を発する(応答::見えた);
    match 合図 {
        Some((番号, 合図)) => 列.項目を見える所へ一度だけ動かす(番号, &合図).into(),
        None => 列.into(),
    }
}

fn 回す(
    本体: &egui::Context,
    出来事: Vec<egui::Event>,
    木: &dyn Fn() -> ノード<応答>,
) -> (見えている行の範囲, egui::FullOutput) {
    let 入力 = egui::RawInput {
        events: 出来事,
        ..Default::default()
    };
    let (集まり, 出力) = common::output::入力を指定して描画する(本体, 入力, 木);
    let 応答::見えた(範囲) = 集まり[集まり.len() - 1];
    (範囲, 出力)
}

fn 確かめる(高さが違うか: bool, 狙い: usize) {
    let 本体 = egui::Context::default();
    let 組んだ数 = Rc::new(Cell::new(0));
    let 合図 = 見える所へ動かす合図::new();
    let 木 = {
        let 組んだ数 = Rc::clone(&組んだ数);
        let 合図 = 合図.clone();
        move || 一覧(Some((狙い, 合図.clone())), Rc::clone(&組んだ数), 高さが違うか)
    };
    let mut 出力 = 回す(&本体, vec![], &木).1;
    for 回 in 0..10 {
        let 前 = 組んだ数.get();
        let (範囲, 次) = 回す(&本体, vec![], &木);
        出力 = 次;
        println!("前 回{回} 範囲 {範囲:?} 組んだ {} 合図 {合図:?} 時刻 {}", 組んだ数.get() - 前, 本体.input(|i| i.time));
    }
    assert_eq!(
        common::output::見えている文字の数(&出力, &format!("行{狙い}")),
        1,
        "狙いの行{狙い}が見える"
    );
    組んだ数.set(0);
    let (範囲, _) = 回す(&本体, vec![], &木);
    assert!(範囲.含むか(狙い));
    assert!(組んだ数.get() < 40, "組んだ行の数: {}", 組んだ数.get());

    let 転がす = vec![
        egui::Event::PointerMoved(egui::pos2(40.0, 40.0)),
        egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0.0, 600.0),
            modifiers: egui::Modifiers::default(),
        },
    ];
    回す(&本体, 転がす, &木);
    let mut 範囲 = 回す(&本体, vec![], &木).0;
    for _ in 0..60 {
        範囲 = 回す(&本体, vec![], &木).0;
    }
    assert!(!範囲.含むか(狙い), "使う人の転がしを引き戻さない: {範囲:?}");
}

#[test]
fn 画面の外の行へ一度だけ動かし使う人の転がしを引き戻さない() {
    確かめる(false, 4000);
}

#[test]
fn 高さの違う行があっても狙いの行が見える() {
    確かめる(true, 3001);
}

#[test]
fn 末尾の行へ動かせる() {
    確かめる(true, 項目数 - 1);
}

#[test]
fn 見えている行へは動かさない() {
    let 本体 = egui::Context::default();
    let 合図 = 見える所へ動かす合図::new();
    let 組んだ数 = Rc::new(Cell::new(0));
    let 木 = move || 一覧(Some((2, 合図.clone())), Rc::clone(&組んだ数), false);
    for _ in 0..5 {
        assert_eq!(回す(&本体, vec![], &木).0.最初(), 0);
    }
}
