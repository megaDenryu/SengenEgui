//! 付け足し `ポインタが乗ったときのカーソル` が、付けた先の上にポインタがある間、カーソルの形を指定の形にすることを、egui の出力のカーソルの形で確かめる。
//! 部品が先にテーマの形を設定していても、付け足しの形が後に設定されてカーソルの形になることも確かめる。

mod common;

use sengen_egui::{
    カーソルの形, テーマ, ノード, ボタン, 二次元の描画の欄, 付け足せる, 子, 明暗
};

const 画面の大きさ: egui::Vec2 = egui::vec2(800.0, 600.0);

/// 木を組み、ポインタを位置へ動かした回の、egui が求めたカーソルの形を返す。最初の回は配置を決めるためだけに描く。
fn ポインタを位置へ動かしてカーソルの形を確かめる(
    eguiの本体: &egui::Context,
    位置: egui::Pos2,
    木を組む: &dyn Fn() -> ノード<()>,
) -> カーソルの形 {
    let 入力 = |出来事: Vec<egui::Event>| egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, 画面の大きさ)),
        events: 出来事,
        ..Default::default()
    };
    let _ = common::output::入力を指定して描画する(eguiの本体, 入力(vec![]), 木を組む);
    let (_, 出力) = common::output::入力を指定して描画する(
        eguiの本体,
        入力(vec![egui::Event::PointerMoved(位置)]),
        木を組む,
    );
    出力.platform_output.cursor_icon
}

fn 二次元の描画の欄の木(形: カーソルの形) -> ノード<()> {
    二次元の描画の欄("欄", |_| ())
        .ポインタが乗ったときのカーソル(形)
        .右クリックメニュー(子![ボタン("項目", ())])
}

#[test]
fn 付け足しを付けた二次元の描画の欄の上で指定の形になる() {
    let 形 = ポインタを位置へ動かしてカーソルの形を確かめる(
        &egui::Context::default(),
        egui::pos2(400.0, 300.0),
        &|| 二次元の描画の欄の木(カーソルの形::PointingHand),
    );
    assert_eq!(形, カーソルの形::PointingHand);
}

#[test]
fn 付け足しの形は部品が設定したテーマの形より後に設定されてカーソルの形になる() {
    let eguiの本体 = egui::Context::default();
    テーマ {
        押せる部品の上のカーソルの形: Some(カーソルの形::PointingHand),
        ..テーマ::基調から作る(明暗::濃色)
    }
    .適用する(&eguiの本体);
    let 形 = ポインタを位置へ動かしてカーソルの形を確かめる(
        &eguiの本体,
        egui::pos2(20.0, 20.0),
        &|| ボタン("押す", ()).ポインタが乗ったときのカーソル(カーソルの形::Help),
    );
    assert_eq!(形, カーソルの形::Help);
}
