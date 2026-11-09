//! テーマの `押せる部品の上のカーソル` が、押せる状態のボタンの上でだけカーソルを指定の形にし、
//! 無効のボタンの上と、テーマが None のときと、テーマを適用していないときは形を変えないことを、egui の出力のカーソルの形で確かめる。

mod common;

use sengen_egui::{カーソルの形, テーマ, ノード, ボタン, 明暗};

// 利用する側が定数で書く形（`..テーマ::基調から作る(明暗::濃色)` と組み合わせた書き方）で組む。
const 手のひらのテーマ: テーマ = テーマ {
    押せる部品の上のカーソル: Some(カーソルの形::PointingHand),
    ..テーマ::基調から作る(明暗::濃色)
};

fn ボタンの木(有効: bool) -> ノード<()> {
    ボタン("押す", ()).有効(有効).into()
}

/// ボタンの上へポインタを動かした回の、egui が求めたカーソルの形を返す。最初の回は配置を決めるためだけに描く。
fn ボタンの上のカーソルの形(
    テーマ: Option<テーマ>, 有効: bool
) -> カーソルの形 {
    let eguiの本体 = egui::Context::default();
    if let Some(テーマ) = テーマ {
        テーマ.適用する(&eguiの本体);
    }
    let _ = common::描画する(&eguiの本体, vec![], &|| ボタンの木(有効));
    let 入力 = egui::RawInput {
        events: vec![egui::Event::PointerMoved(egui::pos2(20.0, 20.0))],
        ..Default::default()
    };
    let (_, 出力) =
        common::output::入力を指定して描画する(&eguiの本体, 入力, &|| ボタンの木(有効));
    出力.platform_output.cursor_icon
}

#[test]
fn 押せる状態のボタンの上で手のひらになる() {
    assert_eq!(
        ボタンの上のカーソルの形(Some(手のひらのテーマ), true),
        カーソルの形::PointingHand
    );
}

#[test]
fn 無効のボタンの上では形が変わらない() {
    assert_eq!(
        ボタンの上のカーソルの形(Some(手のひらのテーマ), false),
        カーソルの形::Default
    );
}

#[test]
fn テーマが未指定なら押せるボタンの上でも形が変わらない() {
    let 未指定のテーマ = テーマ::基調から作る(明暗::濃色);
    assert_eq!(
        ボタンの上のカーソルの形(Some(未指定のテーマ), true),
        カーソルの形::Default
    );
}

#[test]
fn テーマを適用していなければ押せるボタンの上でも形が変わらない() {
    assert_eq!(ボタンの上のカーソルの形(None, true), カーソルの形::Default);
}
