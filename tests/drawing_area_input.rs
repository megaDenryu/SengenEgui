//! 二次元の描画の欄が、描画のたびにまず置かれた様子を知らせ、欄の上で押したボタンを離すまで受け取り（外へ出ても動かしたことと
//! 離したことを知らせる）、欄の外の押下を受け取らないことを確かめる。
//! 位置は、欄の左上を原点とする欄の点と、視点（原点を(100, 100)、倍率2）で写した図の点の両方で知らせる。

mod common;

use common::drawing_area::{ポインタの出来事だけ, 一フレーム描く, 欄の左上};
use common::ボタンの出来事;
use sengen_egui::{
    ポインタのボタン, 二次元の描画の欄の出来事 as 出来事, 図の点, 画素の組
};

fn 左(位置: egui::Pos2, 押した: bool) -> egui::Event {
    ボタンの出来事(位置, egui::PointerButton::Primary, 押した)
}

#[test]
fn 描画のたびに最初に置かれた様子を知らせる() {
    let eguiの本体 = egui::Context::default();
    let 出来事一覧 = 一フレーム描く(&eguiの本体, 0.0, vec![]);
    assert!(matches!(出来事一覧.as_slice(), [出来事::置かれた(_)]));
}

#[test]
fn 欄の上で押すと欄の点と図の点で押した位置を知らせる() {
    let eguiの本体 = egui::Context::default();
    let 左上 = 欄の左上(&eguiの本体);
    let 押す位置 = 左上 + egui::vec2(120.0, 140.0);
    let 出来事一覧 = ポインタの出来事だけ(一フレーム描く(
        &eguiの本体,
        0.1,
        vec![egui::Event::PointerMoved(押す位置), 左(押す位置, true)],
    ));
    let 押した = 出来事一覧.iter().find_map(|出来事| match 出来事 {
        出来事::押した {
            ボタン,
            位置,
            ダブルクリックの二回目か,
            ..
        } => Some((
            *ボタン,
            位置.欄の点(),
            位置.図の点(),
            *ダブルクリックの二回目か,
        )),
        _ => None,
    });
    assert_eq!(
        押した,
        Some((
            ポインタのボタン::左,
            画素の組(120.0, 140.0),
            図の点::生成する(10.0, 20.0),
            false
        ))
    );
}

#[test]
fn 欄で押したボタンは外へ出ても動かしたことと離したことを知らせる() {
    let eguiの本体 = egui::Context::default();
    let 左上 = 欄の左上(&eguiの本体);
    let 中 = 左上 + egui::vec2(100.0, 100.0);
    let _ = 一フレーム描く(
        &eguiの本体,
        0.1,
        vec![egui::Event::PointerMoved(中), 左(中, true)],
    );
    let 外 = egui::pos2(20.0, 300.0);
    let 動かした = ポインタの出来事だけ(一フレーム描く(
        &eguiの本体,
        0.2,
        vec![egui::Event::PointerMoved(外)],
    ));
    assert!(matches!(
        動かした.as_slice(),
        [出来事::動かした { 移動量, .. }] if *移動量 == 画素の組(外.x - 中.x, 外.y - 中.y)
    ));
    let 離した =
        ポインタの出来事だけ(一フレーム描く(&eguiの本体, 0.3, vec![左(外, false)]));
    assert!(matches!(
        離した.as_slice(),
        [出来事::離した {
            ボタン: ポインタのボタン::左,
            ..
        }]
    ));
}

#[test]
fn 欄の外で押したボタンは受け取らない() {
    let eguiの本体 = egui::Context::default();
    let _ = 欄の左上(&eguiの本体);
    let 外 = egui::pos2(20.0, 300.0);
    let 押した = ポインタの出来事だけ(一フレーム描く(
        &eguiの本体,
        0.1,
        vec![egui::Event::PointerMoved(外), 左(外, true)],
    ));
    let 離した =
        ポインタの出来事だけ(一フレーム描く(&eguiの本体, 0.2, vec![左(外, false)]));
    assert_eq!(押した, vec![]);
    assert_eq!(離した, vec![]);
}
