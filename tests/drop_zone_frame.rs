//! 落とし先の `運ばれている間だけ枠を描く` と `内余白` をテストする。
//! 運ばれていないときは枠を描かず、受け取れる型が運ばれているときだけ描き、指しているときは強調することを、
//! 描いた図形から取り出して調べる。指定しない落とし先の見た目が変わらないこともテストする。

// 集まりを持つ変数の名前は `List` で終える決まりで、英大文字が変数名に入るため。
#![allow(non_snake_case)]

mod common;

use sengen_egui::{
    ドラッグ元, ノード, ボタン, 上下左右の余白, 余白画素, 子, 文字表示, 画素, 縦積み, 落とし先,
};

#[derive(Clone, PartialEq, Debug)]
enum 応答 {
    受け取った(u32),
}

const ドラッグ元の位置: egui::Pos2 = egui::pos2(30.0, 18.0);
const ドロップ先の上の位置: egui::Pos2 = egui::pos2(30.0, 55.0);
const 枠の幅の下限: f32 = 200.0;
/// 画面いっぱいの下地の矩形を数えないための高さの条件。
const 枠の高さの上限: f32 = 100.0;

fn 落とし先の中身() -> ノード<応答> {
    縦積み(子![文字表示("ここへ")])
        .最小幅(画素(枠の幅の下限))
        .into()
}

fn 数を運ぶ木を組む(
    運ぶ間だけ描く: bool,
    余白: Option<上下左右の余白>,
) -> ノード<応答> {
    let mut 先 = 落とし先(落とし先の中身(), 応答::受け取った);
    if 運ぶ間だけ描く {
        先 = 先.運ばれている間だけ枠を描く();
    }
    if let Some(余白) = 余白 {
        先 = 先.内余白(余白);
    }
    縦積み(子![
        ドラッグ元("元", 7u32, ボタン("運ぶ", 応答::受け取った(0))),
        先
    ])
    .into()
}

fn 文字列を運ぶ木を組む(運ぶ間だけ描く: bool) -> ノード<応答> {
    let 先 = 落とし先(落とし先の中身(), 応答::受け取った);
    let 先 = if 運ぶ間だけ描く {
        先.運ばれている間だけ枠を描く()
    } else {
        先
    };
    縦積み(子![
        ドラッグ元(
            "文字列の元",
            "文字".to_string(),
            ボタン("運ぶ", 応答::受け取った(0))
        ),
        先
    ])
    .into()
}

/// 落とし先の枠（幅が下限以上で高さが上限以下の矩形）のうち、塗りが条件に合うものの数。ボタンの面を数えないための幅の条件である。
fn 枠の矩形の数を数える(
    出力: &egui::FullOutput,
    塗りが条件に合うか: &dyn Fn(egui::Color32) -> bool,
) -> usize {
    fn 図形から数える(
        図形: &egui::Shape,
        塗りが条件に合うか: &dyn Fn(egui::Color32) -> bool,
    ) -> usize {
        match 図形 {
            egui::Shape::Rect(矩形) => usize::from(
                矩形.rect.width() >= 枠の幅の下限
                    && 矩形.rect.height() <= 枠の高さの上限
                    && 塗りが条件に合うか(矩形.fill),
            ),
            egui::Shape::Vec(図形List) => 図形List
                .iter()
                .map(|図形| 図形から数える(図形, 塗りが条件に合うか))
                .sum(),
            _ => 0,
        }
    }
    出力
        .shapes
        .iter()
        .map(|描画要素| 図形から数える(&描画要素.shape, 塗りが条件に合うか))
        .sum()
}

fn 塗りが透明でない(色: egui::Color32) -> bool {
    色 != egui::Color32::TRANSPARENT
}

/// 運び先を指定したら、ドラッグ元を押して運び始め、運び先まで動かした最後のフレームの出力と見た目を返す。運び先が None なら運ばずに描く。
fn 運んでから出力を返す(
    木を組む: &dyn Fn() -> ノード<応答>,
    運び先: Option<egui::Pos2>,
) -> (egui::FullOutput, egui::Visuals) {
    let eguiの本体 = egui::Context::default();
    let mut 出力 = common::output::入力を指定して描画する(
        &eguiの本体,
        egui::RawInput::default(),
        木を組む,
    )
    .1;
    if let Some(運び先) = 運び先 {
        let フレームごとの出来事List = [
            vec![
                egui::Event::PointerMoved(ドラッグ元の位置),
                common::ボタンの出来事(ドラッグ元の位置, egui::PointerButton::Primary, true),
            ],
            vec![egui::Event::PointerMoved(
                ドラッグ元の位置.lerp(運び先, 0.5),
            )],
            vec![egui::Event::PointerMoved(運び先)],
            vec![egui::Event::PointerMoved(運び先)],
        ];
        for 出来事List in フレームごとの出来事List {
            let 入力 = egui::RawInput {
                events: 出来事List,
                ..Default::default()
            };
            出力 = common::output::入力を指定して描画する(&eguiの本体, 入力, 木を組む).1;
        }
    }
    (出力, eguiの本体.style().visuals.clone())
}

#[test]
fn 何も運ばれていないとき枠を描かない指定のドロップ先は枠を描かない() {
    let (出力, _) = 運んでから出力を返す(&|| 数を運ぶ木を組む(true, None), None);
    assert_eq!(枠の矩形の数を数える(&出力, &塗りが透明でない), 0);
}

#[test]
fn 何も運ばれていないとき枠の指定をしないドロップ先は今までどおり枠を描く() {
    let (出力, 見た目) = 運んでから出力を返す(&|| 数を運ぶ木を組む(false, None), None);
    let 面の色 = 見た目.widgets.inactive.bg_fill;
    assert_eq!(枠の矩形の数を数える(&出力, &|色| 色 == 面の色), 1);
}

#[test]
fn 受け取れる型が運ばれていて指していないとき枠を描く() {
    let (出力, 見た目) = 運んでから出力を返す(
        &|| 数を運ぶ木を組む(true, None),
        Some(egui::pos2(300.0, 200.0)),
    );
    let 面の色 = 見た目.widgets.inactive.bg_fill;
    let 強調の色 = 見た目.widgets.active.bg_fill;
    assert_eq!(枠の矩形の数を数える(&出力, &|色| 色 == 面の色), 1);
    assert_eq!(枠の矩形の数を数える(&出力, &|色| 色 == 強調の色), 0);
}

#[test]
fn 受け取れる型が運ばれていて指しているとき強調して描く() {
    let (出力, 見た目) = 運んでから出力を返す(
        &|| 数を運ぶ木を組む(true, None),
        Some(ドロップ先の上の位置),
    );
    let 強調の色 = 見た目.widgets.active.bg_fill;
    assert_eq!(枠の矩形の数を数える(&出力, &|色| 色 == 強調の色), 1);
}

#[test]
fn 受け取れない型が運ばれているとき枠を描かない指定のドロップ先は淡い枠も描かない() {
    let (描かない出力, _) =
        運んでから出力を返す(&|| 文字列を運ぶ木を組む(true), Some(ドロップ先の上の位置));
    assert_eq!(枠の矩形の数を数える(&描かない出力, &塗りが透明でない), 0);
    let (常に描く出力, _) =
        運んでから出力を返す(&|| 文字列を運ぶ木を組む(false), Some(ドロップ先の上の位置));
    assert_eq!(枠の矩形の数を数える(&常に描く出力, &塗りが透明でない), 1);
}

#[test]
fn 内余白を小さくするとドロップ先の高さが低くなる() {
    let 枠の高さを測る = |余白: Option<上下左右の余白>| {
        let (出力, 見た目) =
            運んでから出力を返す(&|| 数を運ぶ木を組む(false, 余白), None);
        let 面の色 = 見た目.widgets.inactive.bg_fill;
        let mut 高さ = 0.0_f32;
        for 描画要素 in &出力.shapes {
            if let egui::Shape::Rect(矩形) = &描画要素.shape
                && 矩形.fill == 面の色
                && 矩形.rect.width() >= 枠の幅の下限
            {
                高さ = 矩形.rect.height();
            }
        }
        assert!(高さ > 0.0, "ドロップ先の枠が描かれる");
        高さ
    };
    assert!(枠の高さを測る(Some(余白画素(0))) < 枠の高さを測る(None));
}

#[test]
fn ドロップ先は運んだ値を放すと応答を出す() {
    let eguiの本体 = egui::Context::default();
    let 発行した応答List = common::drag::左ドラッグする(
        &eguiの本体,
        ドラッグ元の位置,
        ドロップ先の上の位置,
        &|| 数を運ぶ木を組む(true, None),
    );
    assert_eq!(発行した応答List, vec![応答::受け取った(7)]);
}
