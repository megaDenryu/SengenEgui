//! 二次元の描画の欄が、中ボタンのドラッグを押したボタンと前に知らせた位置からの移動量で知らせ（見下ろし図の平行移動に使う）、
//! 欄を描かなかったフレームにボタンを離していたら、次に描いたときに最後に知らせた位置で離したことを知らせることを確かめる。

mod common;

use common::drawing_area::{
    ポインタの出来事だけ, 一フレーム描く, 木を一フレーム描く, 欄の左上
};
use common::ボタンの出来事;
use sengen_egui::{
    ポインタのボタン, 二次元の描画の欄の出来事 as 出来事, 無し, 画素の組
};

fn 中(位置: egui::Pos2, 押した: bool) -> egui::Event {
    ボタンの出来事(位置, egui::PointerButton::Middle, 押した)
}

#[test]
fn 中ボタンのドラッグは押したボタンと前に知らせた位置からの移動量で知らせる() {
    let eguiの本体 = egui::Context::default();
    let 押す位置 = 欄の左上(&eguiの本体) + egui::vec2(200.0, 150.0);
    let 押した = ポインタの出来事だけ(一フレーム描く(
        &eguiの本体,
        0.1,
        vec![egui::Event::PointerMoved(押す位置), 中(押す位置, true)],
    ));
    let 一つ目 = 押す位置 + egui::vec2(10.0, 5.0);
    let 二つ目 = 一つ目 + egui::vec2(-4.0, 3.0);
    let 動かした = ポインタの出来事だけ(一フレーム描く(
        &eguiの本体,
        0.2,
        vec![
            egui::Event::PointerMoved(一つ目),
            egui::Event::PointerMoved(二つ目),
        ],
    ));
    assert!(matches!(
        押した.as_slice(),
        [
            出来事::動かした { .. },
            出来事::押した {
                ボタン: ポインタのボタン::中,
                ..
            }
        ]
    ));
    let 移動量の並び: Vec<_> = 動かした
        .iter()
        .filter_map(|出来事| match 出来事 {
            出来事::動かした { 移動量, .. } => Some(*移動量),
            _ => None,
        })
        .collect();
    assert_eq!(移動量の並び, vec![画素の組(10.0, 5.0), 画素の組(-4.0, 3.0)]);
}

#[test]
fn 欄を描かなかったフレームに離したボタンは次に描いたときに最後に知らせた位置で離したことにする() {
    let eguiの本体 = egui::Context::default();
    let 押す位置 = 欄の左上(&eguiの本体) + egui::vec2(60.0, 80.0);
    let _ = 一フレーム描く(
        &eguiの本体,
        0.1,
        vec![egui::Event::PointerMoved(押す位置), 中(押す位置, true)],
    );
    let 欄の無い画面 = || 無し();
    let _ = 木を一フレーム描く(&eguiの本体, 0.2, vec![中(押す位置, false)], &欄の無い画面);
    let 離した = ポインタの出来事だけ(一フレーム描く(&eguiの本体, 0.3, vec![]));
    assert!(matches!(
        離した.as_slice(),
        [出来事::離した { ボタン: ポインタのボタン::中, 位置 }]
            if 位置.欄の点() == 画素の組(60.0, 80.0)
    ));
}
