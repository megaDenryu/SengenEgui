//! 二次元の描画の欄が、直前に離してから短いうちの押下をダブルクリックの2回目として見分け、欄の上のホイールを量と位置とともに
//! 知らせることを確かめる。位置は、欄の左上を原点とする欄の点と、視点（原点を(100, 100)、倍率2）で写した図の点の両方で知らせる。

mod common;

use common::drawing_area::{ポインタの出来事だけ, 一フレーム描く, 欄の左上};
use common::ボタンの出来事;
use sengen_egui::{二次元の描画の欄の出来事 as 出来事, 画素の組};

fn 左(位置: egui::Pos2, 押した: bool) -> egui::Event {
    ボタンの出来事(位置, egui::PointerButton::Primary, 押した)
}

/// 同じ位置で、離してから指定の秒数の後に2回目を押し、2回目の押下がダブルクリックの2回目だったかを返す。
fn 二回目の押下を読む(二回目までの秒: f64) -> Option<bool> {
    let eguiの本体 = egui::Context::default();
    let 位置 = 欄の左上(&eguiの本体) + egui::vec2(50.0, 50.0);
    let _ = 一フレーム描く(
        &eguiの本体,
        1.0,
        vec![egui::Event::PointerMoved(位置), 左(位置, true)],
    );
    let _ = 一フレーム描く(&eguiの本体, 1.05, vec![左(位置, false)]);
    ポインタの出来事だけ(一フレーム描く(
        &eguiの本体,
        1.05 + 二回目までの秒,
        vec![左(位置, true)],
    ))
    .into_iter()
    .find_map(|出来事| match 出来事 {
        出来事::押した {
            ダブルクリックの二回目か,
            ..
        } => Some(ダブルクリックの二回目か),
        _ => None,
    })
}

#[test]
fn 直前に離してから短いうちに押すとダブルクリックの二回目として知らせる() {
    assert_eq!(二回目の押下を読む(0.1), Some(true));
    assert_eq!(二回目の押下を読む(1.0), Some(false));
}

#[test]
fn 欄の上でホイールを回すと量と位置を知らせる() {
    let eguiの本体 = egui::Context::default();
    let 位置 = 欄の左上(&eguiの本体) + egui::vec2(30.0, 40.0);
    let _ = 一フレーム描く(&eguiの本体, 0.1, vec![egui::Event::PointerMoved(位置)]);
    let 回した = ポインタの出来事だけ(一フレーム描く(
        &eguiの本体,
        0.2,
        vec![egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0.0, 30.0),
            modifiers: egui::Modifiers::NONE,
        }],
    ));
    assert!(matches!(
        回した.as_slice(),
        [出来事::ホイールを回した { 位置: 回した位置, 量 }]
            if 回した位置.欄の点() == 画素の組(30.0, 40.0) && *量 == 画素の組(0.0, 30.0)
    ));
}
