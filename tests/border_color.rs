//! 装飾の枠線の色を、決まった色とテーマの線の色・選択の縁の色から選べ、テーマの色を選んだ枠線はテーマを変えると
//! ついて変わることを確かめる。

mod common;

use common::output::入力を指定して描画する;
use sengen_egui::{
    スタイル, テーマ, ノード, 子, 文字表示, 明暗, 枠線の色, 縦積み, 色
};

fn 枠線の色で囲んだ箱(色の決め方: 枠線の色) -> スタイル {
    スタイル {
        枠線色: Some(色の決め方),
        ..スタイル::無指定
    }
}

fn 枠線の色を集める(図形: &egui::Shape, 集まり: &mut Vec<egui::Color32>) {
    match 図形 {
        egui::Shape::Rect(矩形) if 矩形.stroke.width > 0.0 => 集まり.push(矩形.stroke.color),
        egui::Shape::Vec(図形一覧) => {
            図形一覧.iter().for_each(|中| 枠線の色を集める(中, 集まり))
        }
        _ => {}
    }
}

/// テーマを当てた egui の本体で、渡した枠線の色の決め方で囲んだ縦積みを描き、引いた枠線の色と、その時点の見た目を返す。
fn 描いた枠線の色(
    テーマ: テーマ,
    色の決め方: 枠線の色,
) -> (Vec<egui::Color32>, egui::Visuals) {
    let eguiの本体 = egui::Context::default();
    テーマ.適用する(&eguiの本体);
    let 木を組む = move || -> ノード<()> {
        縦積み(子![文字表示("中身")])
            .装飾(枠線の色で囲んだ箱(色の決め方))
            .into()
    };
    let (_, 出力) =
        入力を指定して描画する(&eguiの本体, egui::RawInput::default(), &木を組む);
    let mut 集まり = Vec::new();
    出力
        .shapes
        .iter()
        .for_each(|切り抜いた図形| 枠線の色を集める(&切り抜いた図形.shape, &mut 集まり));
    (集まり, eguiの本体.style().visuals.clone())
}

const 青みのテーマ: テーマ = テーマ {
    地の色: Some(色::from_rgb(20, 30, 60)),
    文字色: Some(色::from_rgb(200, 220, 255)),
    強調色: Some(色::from_rgb(240, 160, 40)),
    ..テーマ::基調から作る(明暗::濃色)
};

#[test]
fn 決まった色を選んだ枠線はその色で引く() {
    let (集まり, _) = 描いた枠線の色(青みのテーマ, 枠線の色::指定の色(色::RED));
    assert_eq!(集まり, vec![色::RED]);
}

#[test]
fn テーマの線の色を選んだ枠線はテーマが導いた線の色で引き_テーマを変えると変わる() {
    let (青み, 青みの見た目) = 描いた枠線の色(青みのテーマ, 枠線の色::テーマの線の色);
    assert_eq!(
        青み,
        vec![青みの見た目.widgets.noninteractive.bg_stroke.color]
    );
    let (既定, 既定の見た目) =
        描いた枠線の色(テーマ::基調から作る(明暗::濃色), 枠線の色::テーマの線の色);
    assert_eq!(
        既定,
        vec![既定の見た目.widgets.noninteractive.bg_stroke.color]
    );
    assert_ne!(青み, 既定);
}

#[test]
fn テーマの選択の縁の色を選んだ枠線は選択の縁の色で引く() {
    let (集まり, 見た目) = 描いた枠線の色(青みのテーマ, 枠線の色::テーマの選択の縁の色);
    assert_eq!(集まり, vec![見た目.selection.stroke.color]);
}
