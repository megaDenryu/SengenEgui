//! 装飾の `背景色のテーマ指定` が、塗る色をテーマの選択時の背景色にし、直接指定した背景色より優先し、
//! テーマを変えると連動して変わることをテストする。枠・ボタンの面・文字入力の地で同じように効くことも調べる。

// 集まりを持つ変数の名前は `List` で終える決まりで、英大文字が変数名に入るため。
#![allow(non_snake_case)]

mod common;

use common::output::入力を指定して描画する;
use sengen_egui::{
    スタイル, テーマ, ノード, ボタン, 一行テキスト入力, 子, 文字表示, 明暗, 縦積み,
    背景色のテーマ指定, 色,
};

/// 渡したテーマで、渡したスタイルを当てた木を描き、塗った色（透明でないもの）のListと、その時点の見た目を返す。
fn 地の色を描いて集める(
    テーマ: テーマ,
    木を組む: &dyn Fn() -> ノード<()>,
) -> (Vec<egui::Color32>, egui::Visuals) {
    let eguiの本体 = egui::Context::default();
    テーマ.適用する(&eguiの本体);
    let (_, 出力) =
        入力を指定して描画する(&eguiの本体, egui::RawInput::default(), 木を組む);
    let 塗りList = 出力
        .shapes
        .iter()
        .flat_map(|描画要素| 矩形の塗りを集める(&描画要素.shape))
        .collect();
    (塗りList, eguiの本体.style().visuals.clone())
}

fn 矩形の塗りを集める(図形: &egui::Shape) -> Vec<egui::Color32> {
    match 図形 {
        egui::Shape::Rect(矩形) if 矩形.fill != egui::Color32::TRANSPARENT => {
            vec![矩形.fill]
        }
        egui::Shape::Vec(図形List) => 図形List.iter().flat_map(矩形の塗りを集める).collect(),
        _ => vec![],
    }
}

fn 縦積みを描く(
    テーマ: テーマ, 指定: スタイル
) -> (Vec<egui::Color32>, egui::Visuals) {
    地の色を描いて集める(テーマ, &move || {
        縦積み(子![文字表示("中身")]).装飾(指定).into()
    })
}

const 選択時の背景色で塗る指定: スタイル = スタイル {
    背景色のテーマ指定: Some(背景色のテーマ指定::選択時の背景色),
    ..スタイル::無指定
};

const 赤で塗る指定: スタイル = スタイル {
    背景色: Some(色::RED),
    ..スタイル::無指定
};

const 青みの強いテーマ: テーマ = テーマ {
    地の色: Some(色::from_rgb(20, 30, 60)),
    文字色: Some(色::from_rgb(200, 220, 255)),
    強調色: Some(色::from_rgb(240, 160, 40)),
    ..テーマ::基調から作る(明暗::濃色)
};

#[test]
fn 背景色のテーマ指定を選んだ枠はテーマの選択時の背景色で塗る() {
    let (塗りList, 見た目) = 縦積みを描く(青みの強いテーマ, 選択時の背景色で塗る指定);
    assert!(塗りList.contains(&見た目.selection.bg_fill), "{塗りList:?}");
    assert_eq!(見た目.selection.bg_fill, 色::from_rgb(240, 160, 40));
}

#[test]
fn テーマを変えるとテーマ指定で塗った地も連動して変わる() {
    let (青みの塗りList, _) = 縦積みを描く(青みの強いテーマ, 選択時の背景色で塗る指定);
    let (既定の塗りList, 既定の見た目) =
        縦積みを描く(テーマ::基調から作る(明暗::濃色), 選択時の背景色で塗る指定);
    assert!(既定の塗りList.contains(&既定の見た目.selection.bg_fill));
    assert_ne!(青みの塗りList, 既定の塗りList);
}

#[test]
fn テーマ指定は直接指定した背景色より優先する() {
    let 両方を持つスタイル = スタイル {
        背景色: Some(色::RED),
        ..選択時の背景色で塗る指定
    };
    let (塗りList, 見た目) = 縦積みを描く(青みの強いテーマ, 両方を持つスタイル);
    assert!(塗りList.contains(&見た目.selection.bg_fill));
    assert!(!塗りList.contains(&色::RED));
}

#[test]
fn テーマ指定をしなければ直接指定した背景色で塗る() {
    let (塗りList, _) = 縦積みを描く(青みの強いテーマ, 赤で塗る指定);
    assert!(塗りList.contains(&色::RED));
}

#[test]
fn 重ねるとき上書き側のテーマ指定が基本側の背景色に勝つ() {
    let 重ねたスタイル = 赤で塗る指定.重ねる(選択時の背景色で塗る指定);
    let (塗りList, 見た目) = 縦積みを描く(青みの強いテーマ, 重ねたスタイル);
    assert!(塗りList.contains(&見た目.selection.bg_fill));
    assert!(!塗りList.contains(&色::RED));
}

#[test]
fn 重ねるとき上書き側の背景色が基本側のテーマ指定に勝つ() {
    let 重ねたスタイル = 選択時の背景色で塗る指定.重ねる(赤で塗る指定);
    let (塗りList, 見た目) = 縦積みを描く(青みの強いテーマ, 重ねたスタイル);
    assert!(塗りList.contains(&色::RED));
    assert!(!塗りList.contains(&見た目.selection.bg_fill));
}

#[test]
fn 重ねるとき上書き側に背景の指定が無ければ基本側の組を保つ() {
    let 重ねたスタイル = 選択時の背景色で塗る指定.重ねる(スタイル::無指定);
    let (塗りList, 見た目) = 縦積みを描く(青みの強いテーマ, 重ねたスタイル);
    assert!(塗りList.contains(&見た目.selection.bg_fill));
}

#[test]
fn ボタンの面もテーマ指定の色で塗る() {
    let (塗りList, 見た目) = 地の色を描いて集める(青みの強いテーマ, &|| {
        ボタン("押す", ()).装飾(選択時の背景色で塗る指定).into()
    });
    assert!(塗りList.contains(&見た目.selection.bg_fill), "{塗りList:?}");
}

#[test]
fn 一行テキスト入力の地もテーマ指定の色で塗る() {
    let (塗りList, 見た目) = 地の色を描いて集める(青みの強いテーマ, &|| {
        一行テキスト入力("入力欄", |_| ())
            .装飾(選択時の背景色で塗る指定)
            .into()
    });
    assert!(塗りList.contains(&見た目.selection.bg_fill), "{塗りList:?}");
}
