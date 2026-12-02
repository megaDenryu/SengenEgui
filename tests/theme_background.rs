//! 装飾の `テーマの背景色` が、枠の塗りをテーマの選択の地の色で塗り、決まった色の背景色より優先し、
//! テーマを変えるとついて変わることを確かめる。

mod common;

use common::output::入力を指定して描画する;
use sengen_egui::{
    スタイル, テーマ, テーマの背景色, ノード, 子, 文字表示, 明暗, 縦積み, 色
};

fn 描いた地の色(
    テーマ: テーマ, 指定: スタイル
) -> (Vec<egui::Color32>, egui::Visuals) {
    let eguiの本体 = egui::Context::default();
    テーマ.適用する(&eguiの本体);
    let 木を組む =
        move || -> ノード<()> { 縦積み(子![文字表示("中身")]).装飾(指定).into() };
    let (_, 出力) =
        入力を指定して描画する(&eguiの本体, egui::RawInput::default(), &木を組む);
    let 塗り = 出力
        .shapes
        .iter()
        .filter_map(|切り抜き| match &切り抜き.shape {
            egui::Shape::Rect(矩形) if 矩形.fill != egui::Color32::TRANSPARENT => {
                Some(矩形.fill)
            }
            _ => None,
        })
        .collect();
    (塗り, eguiの本体.style().visuals.clone())
}

const 選択の色で塗る: スタイル = スタイル {
    テーマの背景色: Some(テーマの背景色::選択の地の色),
    ..スタイル::無指定
};

const 青みのテーマ: テーマ = テーマ {
    地の色: Some(色::from_rgb(20, 30, 60)),
    文字色: Some(色::from_rgb(200, 220, 255)),
    強調色: Some(色::from_rgb(240, 160, 40)),
    ..テーマ::基調から作る(明暗::濃色)
};

#[test]
fn テーマの背景色を選んだ枠はテーマの選択の地の色で塗る() {
    let (塗り, 見た目) = 描いた地の色(青みのテーマ, 選択の色で塗る);
    assert!(塗り.contains(&見た目.selection.bg_fill), "{塗り:?}");
    assert_eq!(見た目.selection.bg_fill, 色::from_rgb(240, 160, 40));
}

#[test]
fn テーマを変えるとテーマの背景色で塗った地もついて変わる() {
    let (青み, _) = 描いた地の色(青みのテーマ, 選択の色で塗る);
    let (既定, 既定の見た目) = 描いた地の色(テーマ::基調から作る(明暗::濃色), 選択の色で塗る);
    assert!(既定.contains(&既定の見た目.selection.bg_fill));
    assert_ne!(青み, 既定);
}

#[test]
fn テーマの背景色は決まった背景色より優先する() {
    let 両方 = スタイル {
        背景色: Some(色::RED),
        ..選択の色で塗る
    };
    let (塗り, 見た目) = 描いた地の色(青みのテーマ, 両方);
    assert!(塗り.contains(&見た目.selection.bg_fill));
    assert!(!塗り.contains(&色::RED));
}

#[test]
fn テーマの背景色を指定しなければ決まった背景色で塗る() {
    let 決まった色 = スタイル {
        背景色: Some(色::RED),
        ..スタイル::無指定
    };
    let (塗り, _) = 描いた地の色(青みのテーマ, 決まった色);
    assert!(塗り.contains(&色::RED));
}

#[test]
fn 重ねるとき上書き側のテーマの背景色が決まった背景色に勝つ() {
    let 札 = スタイル {
        背景色: Some(色::RED),
        ..スタイル::無指定
    };
    let 選ばれた札 = 札.重ねる(選択の色で塗る);
    let (塗り, 見た目) = 描いた地の色(青みのテーマ, 選ばれた札);
    assert!(塗り.contains(&見た目.selection.bg_fill));
    assert!(!塗り.contains(&色::RED));
}
