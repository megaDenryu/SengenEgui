//! 部品の描き手を当てていない部品は egui が描き、付け足しの `部品の描き手を当てる` で範囲を限ると、範囲の外の部品が egui のまま描かれることを確かめる。

mod common;

use std::sync::Arc;

use common::部品の描き手test準備::*;
use sengen_egui::{
    ノード, ボタン, 付け足せる, 縦積み, 部品の描き手を外す, 部品の描き手を適用する
};

fn 二つのボタン(
    内側の描き手: Option<Arc<dyn sengen_egui::部品の描き手>>
) -> ノード<()> {
    縦積み(vec![
        ボタン("外", ()).into(),
        ボタン("中", ()).部品の描き手を当てる(内側の描き手),
    ])
    .into()
}

#[test]
fn 描き手を当てていないボタンはeguiの地を描き_描き手を呼ばない() {
    let eguiの本体 = egui::Context::default();
    let 図形一覧 = 描いた図形(&eguiの本体, &|| -> ノード<()> {
        ボタン("押す", ()).into()
    });
    assert_eq!(
        塗った矩形の位置(&図形一覧, eguiのボタンの面の色(&eguiの本体)).len(),
        1
    );
    assert!(塗った矩形の位置(&図形一覧, ボタンの色).is_empty());
}

#[test]
fn 付け足しで範囲を限ると_範囲の外のボタンはeguiのまま描かれる() {
    let eguiの本体 = egui::Context::default();
    let 図形一覧 = 描いた図形(&eguiの本体, &|| {
        二つのボタン(Some(Arc::new(テストの描き手)))
    });
    let 描き手のボタン = 塗った矩形の位置(&図形一覧, ボタンの色);
    let eguiのボタン = 塗った矩形の位置(&図形一覧, eguiのボタンの面の色(&eguiの本体));
    assert_eq!(描き手のボタン.len(), 1);
    assert_eq!(eguiのボタン.len(), 1);
    assert!(eguiのボタン[0].top() < 描き手のボタン[0].top());
}

#[test]
fn 描き手を適用した画面でも_付け足しのnoneで限った範囲はeguiのまま描かれる() {
    let eguiの本体 = 描き手を適用した本体();
    let 図形一覧 = 描いた図形(&eguiの本体, &|| 二つのボタン(None));
    let 描き手のボタン = 塗った矩形の位置(&図形一覧, ボタンの色);
    let eguiのボタン = 塗った矩形の位置(&図形一覧, eguiのボタンの面の色(&eguiの本体));
    assert_eq!(描き手のボタン.len(), 1);
    assert_eq!(eguiのボタン.len(), 1);
    assert!(描き手のボタン[0].top() < eguiのボタン[0].top());
}

#[test]
fn 描き手を外すと_ボタンはeguiのまま描かれる() {
    let eguiの本体 = egui::Context::default();
    部品の描き手を適用する(&eguiの本体, Arc::new(テストの描き手));
    部品の描き手を外す(&eguiの本体);
    let 図形一覧 = 描いた図形(&eguiの本体, &|| -> ノード<()> {
        ボタン("押す", ()).into()
    });
    assert_eq!(
        塗った矩形の位置(&図形一覧, eguiのボタンの面の色(&eguiの本体)).len(),
        1
    );
    assert!(塗った矩形の位置(&図形一覧, ボタンの色).is_empty());
}
