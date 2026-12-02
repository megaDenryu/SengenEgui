//! 落とし先の `運ばれている間だけ枠を描く` と `内余白` を確かめる。
//! 運ばれていないときは枠を描かず、受け取れる型が運ばれているときだけ描き、指しているときは強調することを、
//! 描いた図形から読む。指定しない落とし先の見た目が変わらないことも確かめる。

mod common;

use sengen_egui::{
    ドラッグ元, ノード, ボタン, 上下左右の余白, 余白画素, 子, 文字表示, 画素, 縦積み, 落とし先,
};

#[derive(Clone, PartialEq, Debug)]
enum 応答 {
    受け取った(u32),
}

const 元の位置: egui::Pos2 = egui::pos2(30.0, 18.0);

fn 木(運ぶ間だけ描く: bool, 余白: Option<上下左右の余白>) -> ノード<応答> {
    let mut 先 = 落とし先(
        縦積み(子![文字表示("ここへ")]).最小幅(画素(200.0)),
        応答::受け取った,
    );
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

fn 文字を運ぶ木(運ぶ間だけ描く: bool) -> ノード<応答> {
    let 先 = 落とし先(
        縦積み(子![文字表示("ここへ")]).最小幅(画素(200.0)),
        応答::受け取った,
    );
    let 先 = if 運ぶ間だけ描く {
        先.運ばれている間だけ枠を描く()
    } else {
        先
    };
    縦積み(子![
        ドラッグ元(
            "文字の元",
            "文字".to_string(),
            ボタン("運ぶ", 応答::受け取った(0))
        ),
        先
    ])
    .into()
}

/// 落とし先の枠の幅（子の最小幅の200以上）の矩形のうち、指定の色で塗ったものの数。ボタンの面を数えないための幅の条件である。
fn 色の矩形の数(出力: &egui::FullOutput, 色: egui::Color32) -> usize {
    fn 数える(図形: &egui::Shape, 色: egui::Color32) -> usize {
        match 図形 {
            egui::Shape::Rect(矩形) => usize::from(矩形.fill == 色 && 矩形.rect.width() >= 200.0),
            egui::Shape::Vec(一覧) => 一覧.iter().map(|中| 数える(中, 色)).sum(),
            _ => 0,
        }
    }
    出力
        .shapes
        .iter()
        .map(|切り抜き| 数える(&切り抜き.shape, 色))
        .sum()
}

/// 元を押して運び始め、指定した位置まで動かした最後のフレームの出力を返す。位置が None なら運ばずに描く。
fn 運んだ後の出力(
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
    if let Some(先) = 運び先 {
        let 入力の列 = [
            vec![
                egui::Event::PointerMoved(元の位置),
                common::ボタンの出来事(元の位置, egui::PointerButton::Primary, true),
            ],
            vec![egui::Event::PointerMoved(元の位置.lerp(先, 0.5))],
            vec![egui::Event::PointerMoved(先)],
            vec![egui::Event::PointerMoved(先)],
        ];
        for 出来事一覧 in 入力の列 {
            let 入力 = egui::RawInput {
                events: 出来事一覧,
                ..Default::default()
            };
            出力 = common::output::入力を指定して描画する(&eguiの本体, 入力, 木を組む).1;
        }
    }
    (出力, eguiの本体.style().visuals.clone())
}

#[test]
fn 運ばれていないとき枠を描かない指定の落とし先は枠を描かない() {
    let (出力, 見た目) = 運んだ後の出力(&|| 木(true, None), None);
    assert_eq!(色の矩形の数(&出力, 見た目.widgets.inactive.bg_fill), 0);
}

#[test]
fn 運ばれていないとき指定しない落とし先は今までどおり枠を描く() {
    let (出力, 見た目) = 運んだ後の出力(&|| 木(false, None), None);
    assert_eq!(色の矩形の数(&出力, 見た目.widgets.inactive.bg_fill), 1);
}

#[test]
fn 受け取れる型が運ばれていて指していないとき枠を描く() {
    let (出力, 見た目) = 運んだ後の出力(&|| 木(true, None), Some(egui::pos2(300.0, 200.0)));
    assert_eq!(色の矩形の数(&出力, 見た目.widgets.inactive.bg_fill), 1);
    assert_eq!(色の矩形の数(&出力, 見た目.widgets.active.bg_fill), 0);
}

#[test]
fn 受け取れる型が運ばれていて指しているとき強調して描く() {
    let (出力, 見た目) = 運んだ後の出力(&|| 木(true, None), Some(egui::pos2(30.0, 55.0)));
    assert_eq!(色の矩形の数(&出力, 見た目.widgets.active.bg_fill), 1);
}

#[test]
fn 受け取れない型が運ばれているとき枠を描かない指定の落とし先は枠を描かない() {
    let (出力, 見た目) =
        運んだ後の出力(&|| 文字を運ぶ木(true), Some(egui::pos2(30.0, 55.0)));
    assert_eq!(色の矩形の数(&出力, 見た目.widgets.inactive.bg_fill), 0);
    assert_eq!(色の矩形の数(&出力, 見た目.widgets.active.bg_fill), 0);
}

#[test]
fn 内余白を小さくすると落とし先の高さが低くなる() {
    let 高さを読む = |余白: Option<上下左右の余白>| {
        let (出力, 見た目) = 運んだ後の出力(&|| 木(false, 余白), None);
        let 面 = 見た目.widgets.inactive.bg_fill;
        let mut 高さ = 0.0_f32;
        for 切り抜き in &出力.shapes {
            if let egui::Shape::Rect(矩形) = &切り抜き.shape
                && 矩形.fill == 面
                && 矩形.rect.width() >= 200.0
            {
                高さ = 矩形.rect.height();
            }
        }
        assert!(高さ > 0.0, "落とし先の枠が描かれる");
        高さ
    };
    assert!(高さを読む(Some(余白画素(0))) < 高さを読む(None));
}

#[test]
fn 落とし先は運んだ値を放すと応答を出す() {
    let eguiの本体 = egui::Context::default();
    let 先 = egui::pos2(30.0, 55.0);
    let 集まり =
        common::drag::左ドラッグする(&eguiの本体, 元の位置, 先, &|| 木(true, None));
    assert_eq!(集まり, vec![応答::受け取った(7)]);
}
