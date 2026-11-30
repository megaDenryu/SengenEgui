//! 部品の見た目を固定すると、範囲の中の部品が、ポインタもフォーカスも無いまま、乗っている・押している・入力中の本物の見た目で描かれ、
//! 範囲の後ろの部品は触っていない見た目に戻ることを、描いた図形の色で確かめる。
//! 描き手を当てていない部品を対象にする。egui が見た目の表（`widgets`）から選ぶ色が、固定した状態の行の色になることを読む。

mod common;

use common::output::入力を指定して描画する;
use common::shapes::平らな図形;
use egui::{Color32, Shape};
use sengen_egui::{
    スタイル, テーマ, ノード, ボタン, 一行テキスト入力, 付け足せる, 子, 明暗, 縦積み, 色,
    部品の見た目の状態Kind,
};

const 青みのテーマ: テーマ = テーマ {
    地の色: Some(色::from_rgb(20, 30, 60)),
    文字色: Some(色::from_rgb(200, 220, 255)),
    強調色: Some(色::from_rgb(240, 160, 40)),
    ..テーマ::基調から作る(明暗::濃色)
};

fn テーマを当てた本体() -> egui::Context {
    let eguiの本体 = egui::Context::default();
    青みのテーマ.適用する(&eguiの本体);
    eguiの本体
}

/// 木を数フレーム描き、最後のフレームの図形を平らに並べて返す。最初のフレームは配置を決めるためだけに描く。
fn 描いた図形(
    eguiの本体: &egui::Context, 木を組む: &dyn Fn() -> ノード<()>
) -> Vec<Shape> {
    let mut 出力 = egui::FullOutput::default();
    for _ in 0..3 {
        出力 = 入力を指定して描画する(eguiの本体, egui::RawInput::default(), 木を組む).1;
    }
    平らな図形(&出力)
}

/// 図形のうち、塗りが候補のどれかである矩形の塗りを、描いた順に返す。
fn 面の色の列(図形list: &[Shape], 候補: &[Color32]) -> Vec<Color32> {
    図形list
        .iter()
        .filter_map(|図形| match 図形 {
            Shape::Rect(矩形) if 候補.contains(&矩形.fill) => Some(矩形.fill),
            _ => None,
        })
        .collect()
}

/// 図形のうち、枠線の色が候補のどれかである矩形の枠線の色を、描いた順に返す。
fn 枠線の色の列(図形list: &[Shape], 候補: &[Color32]) -> Vec<Color32> {
    図形list
        .iter()
        .filter_map(|図形| match 図形 {
            Shape::Rect(矩形) if 矩形.stroke.width > 0.0 && 候補.contains(&矩形.stroke.color) => {
                Some(矩形.stroke.color)
            }
            _ => None,
        })
        .collect()
}

/// 指定の文字列を描いた文字の、塗る色を返す。
fn 文字の色(図形list: &[Shape], 文字列: &str) -> Option<Color32> {
    図形list.iter().find_map(|図形| match 図形 {
        Shape::Text(文字) if 文字.galley.text() == 文字列 => Some(文字.fallback_color),
        _ => None,
    })
}

fn 固定したボタンの後ろにボタンを置いた木(
    状態: 部品の見た目の状態Kind,
) -> ノード<()> {
    縦積み(子![
        ボタン("甲", ()).部品の見た目を固定する(状態),
        ボタン("乙", ())
    ])
    .into()
}

#[test]
fn 乗っている固定の範囲のボタンはeguiの乗っている色で描かれ_範囲の後ろのボタンは触っていない色に戻る()
 {
    let eguiの本体 = テーマを当てた本体();
    let 見た目 = eguiの本体.style().visuals.clone();
    let 触っていない色 = 見た目.widgets.inactive.weak_bg_fill;
    let 乗っている色 = 見た目.widgets.hovered.weak_bg_fill;
    assert_ne!(触っていない色, 乗っている色);

    let 図形list = 描いた図形(&eguiの本体, &|| {
        固定したボタンの後ろにボタンを置いた木(
            部品の見た目の状態Kind::ポインタが乗っている,
        )
    });

    assert_eq!(
        面の色の列(&図形list, &[触っていない色, 乗っている色]),
        vec![乗っている色, 触っていない色]
    );
    assert_eq!(
        文字の色(&図形list, "甲"),
        Some(見た目.widgets.hovered.text_color())
    );
    assert_eq!(
        文字の色(&図形list, "乙"),
        Some(見た目.widgets.inactive.text_color())
    );
}

#[test]
fn 押している固定の範囲のボタンはeguiの押している色で描かれ_範囲の後ろのボタンは触っていない色に戻る()
 {
    let eguiの本体 = テーマを当てた本体();
    let 見た目 = eguiの本体.style().visuals.clone();
    let 触っていない色 = 見た目.widgets.inactive.weak_bg_fill;
    let 押している色 = 見た目.widgets.active.weak_bg_fill;
    assert_ne!(触っていない色, 押している色);

    let 図形list = 描いた図形(&eguiの本体, &|| {
        固定したボタンの後ろにボタンを置いた木(
            部品の見た目の状態Kind::押している,
        )
    });

    assert_eq!(
        面の色の列(&図形list, &[触っていない色, 押している色]),
        vec![押している色, 触っていない色]
    );
    assert_eq!(
        文字の色(&図形list, "甲"),
        Some(見た目.widgets.active.text_color())
    );
}

#[test]
fn 入力中固定の範囲のボタンはeguiのフォーカスがあるときの色で描かれる() {
    let eguiの本体 = テーマを当てた本体();
    let 見た目 = eguiの本体.style().visuals.clone();
    let 触っていない色 = 見た目.widgets.inactive.weak_bg_fill;
    let 入力中の色 = 見た目.widgets.active.weak_bg_fill;
    assert_ne!(触っていない色, 入力中の色);

    let 図形list = 描いた図形(&eguiの本体, &|| {
        固定したボタンの後ろにボタンを置いた木(部品の見た目の状態Kind::入力中)
    });

    assert_eq!(
        面の色の列(&図形list, &[触っていない色, 入力中の色]),
        vec![入力中の色, 触っていない色]
    );
}

#[test]
fn 入力中固定の範囲の文字入力だけがフォーカスがあるときの枠の線で描かれる() {
    let eguiの本体 = テーマを当てた本体();
    let 見た目 = eguiの本体.style().visuals.clone();
    let フォーカスの線 = 見た目.selection.stroke.color;
    assert_ne!(フォーカスの線, 見た目.widgets.inactive.bg_stroke.color);

    let 図形list = 描いた図形(&eguiの本体, &|| -> ノード<()> {
        縦積み(子![
            一行テキスト入力("甲", |_| ())
                .部品の見た目を固定する(部品の見た目の状態Kind::入力中),
            一行テキスト入力("乙", |_| ())
        ])
        .into()
    });

    assert_eq!(
        枠線の色の列(&図形list, &[フォーカスの線]),
        vec![フォーカスの線]
    );
}

#[test]
fn 押している状態に固定した範囲の文字入力だけがフォーカスがあるときの枠線で描かれる() {
    let eguiの本体 = テーマを当てた本体();
    let 見た目 = eguiの本体.style().visuals.clone();
    let フォーカスの線 = 見た目.selection.stroke.color;
    assert_ne!(フォーカスの線, 見た目.widgets.active.bg_stroke.color);

    let 図形list = 描いた図形(&eguiの本体, &|| -> ノード<()> {
        縦積み(子![
            一行テキスト入力("甲", |_| ())
                .部品の見た目を固定する(部品の見た目の状態Kind::押している),
            一行テキスト入力("乙", |_| ())
        ])
        .into()
    });

    assert_eq!(
        枠線の色の列(&図形list, &[フォーカスの線]),
        vec![フォーカスの線]
    );
}

#[test]
fn 固定は本物の状態へ足され_固定した状態より強い本物の押している状態は打ち消されない() {
    let eguiの本体 = テーマを当てた本体();
    let 見た目 = eguiの本体.style().visuals.clone();
    let 乗っている色 = 見た目.widgets.hovered.weak_bg_fill;
    let 押している色 = 見た目.widgets.active.weak_bg_fill;
    assert_ne!(乗っている色, 押している色);
    let 木を組む = || -> ノード<()> {
        ボタン("甲", ())
            .部品の見た目を固定する(部品の見た目の状態Kind::ポインタが乗っている)
    };
    let 配置を決めた図形 = 描いた図形(&eguiの本体, &木を組む);
    let Some(ボタンの中心) = 配置を決めた図形.iter().find_map(|図形| match 図形 {
        Shape::Rect(矩形) if 矩形.fill == 乗っている色 => Some(矩形.rect.center()),
        _ => None,
    }) else {
        panic!("固定したボタンの面を描いていない");
    };

    let 押した入力 = egui::RawInput {
        events: vec![
            egui::Event::PointerMoved(ボタンの中心),
            egui::Event::PointerButton {
                pos: ボタンの中心,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::default(),
            },
        ],
        ..Default::default()
    };
    let (_, 出力) = 入力を指定して描画する(&eguiの本体, 押した入力, &木を組む);

    assert_eq!(
        面の色の列(&平らな図形(&出力), &[乗っている色, 押している色]),
        vec![押している色]
    );
}

#[test]
fn 装飾にホバーの背景色を持つボタンは_乗っている固定の範囲でホバーの背景色で描かれる() {
    let eguiの本体 = テーマを当てた本体();
    let 触っていない色 = 色::from_rgb(10, 100, 10);
    let ホバーの色 = 色::from_rgb(200, 20, 20);
    let 装飾 = スタイル {
        背景色: Some(触っていない色),
        ホバーの背景色: Some(ホバーの色),
        ..スタイル::無指定
    };

    let 図形list = 描いた図形(&eguiの本体, &|| -> ノード<()> {
        縦積み(子![
            ボタン("甲", ())
                .装飾(装飾)
                .部品の見た目を固定する(部品の見た目の状態Kind::ポインタが乗っている),
            ボタン("乙", ()).装飾(装飾)
        ])
        .into()
    });

    assert_eq!(
        面の色の列(&図形list, &[触っていない色, ホバーの色]),
        vec![ホバーの色, 触っていない色]
    );
}
