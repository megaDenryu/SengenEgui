//! アイコンが、同じアイコンと同じ画素の大きさを2度描かず、拡大率が変わると描き直し、色を変えても描き直さず、
//! 読めない SVG で止まらず、しばらく描かれなかったものを捨てることを確かめる。

mod common;

use common::icon::{別の見本, 確保したテクスチャの数, 見本, 読めない};
use common::output::入力を指定して描画する;
use sengen_egui::{
    アイコン, アイコンの不正, アイコンを捨てるまでの描画の回数, スタイル, ノード, 色,
    覚えているアイコンの数,
};

fn 描く(
    eguiの本体: &egui::Context, アイコン: アイコン, 文字色: Option<色>
) -> egui::FullOutput {
    let 装飾 = スタイル {
        文字色,
        ..スタイル::無指定
    };
    入力を指定して描画する(
        eguiの本体,
        egui::RawInput::default(),
        &|| -> ノード<()> { sengen_egui::アイコン(&アイコン).装飾(装飾).into() },
    )
    .1
}

#[test]
fn 同じアイコンと同じ大きさは2度描かずテクスチャを1つだけ作る() {
    let eguiの本体 = egui::Context::default();
    let 最初の数 = 確保したテクスチャの数(&eguiの本体);
    let _ = 描く(&eguiの本体, 見本, None);
    let 描いた後の数 = 確保したテクスチャの数(&eguiの本体);
    for _ in 0..5 {
        let _ = 描く(&eguiの本体, 見本, None);
    }
    assert_eq!(描いた後の数, 最初の数 + 1);
    assert_eq!(確保したテクスチャの数(&eguiの本体), 描いた後の数);
    assert_eq!(覚えているアイコンの数(&eguiの本体), 1);
}

#[test]
fn 別のアイコンは別々に覚える() {
    let eguiの本体 = egui::Context::default();
    let _ = 描く(&eguiの本体, 見本, None);
    let _ = 描く(&eguiの本体, 別の見本, None);
    assert_eq!(覚えているアイコンの数(&eguiの本体), 2);
}

#[test]
fn 拡大率が変わると新しい画素の大きさで作り直す() {
    let eguiの本体 = egui::Context::default();
    let _ = 描く(&eguiの本体, 見本, None);
    let 等倍の数 = 確保したテクスチャの数(&eguiの本体);
    eguiの本体.set_pixels_per_point(2.0);
    let _ = 描く(&eguiの本体, 見本, None);
    let _ = 描く(&eguiの本体, 見本, None);
    assert_eq!(覚えているアイコンの数(&eguiの本体), 2);
    assert_eq!(確保したテクスチャの数(&eguiの本体), 等倍の数 + 1);
}

fn 画像の塗りの色一覧(出力: &egui::FullOutput) -> Vec<色> {
    common::shapes::平らな図形(出力)
        .into_iter()
        .filter_map(|図形| match 図形 {
            egui::Shape::Rect(矩形) if 矩形.brush.is_some() => Some(矩形.fill),
            _ => None,
        })
        .collect()
}

#[test]
fn 色を変えても描き直さず貼る色だけが変わる() {
    let eguiの本体 = egui::Context::default();
    let 赤 = 色::from_rgb(220, 30, 30);
    let 青 = 色::from_rgb(30, 60, 220);
    let 赤の出力 = 描く(&eguiの本体, 見本, Some(赤));
    let 数 = 確保したテクスチャの数(&eguiの本体);
    let 青の出力 = 描く(&eguiの本体, 見本, Some(青));
    assert_eq!(確保したテクスチャの数(&eguiの本体), 数);
    assert_eq!(覚えているアイコンの数(&eguiの本体), 1);
    assert_eq!(画像の塗りの色一覧(&赤の出力), vec![赤]);
    assert_eq!(画像の塗りの色一覧(&青の出力), vec![青]);
}

#[test]
fn 色を指定しなければ本文の文字色で塗る() {
    let eguiの本体 = egui::Context::default();
    let 出力 = 描く(&eguiの本体, 見本, None);
    let 本文の色 = eguiの本体.style().visuals.text_color();
    assert_eq!(画像の塗りの色一覧(&出力), vec![本文の色]);
}

#[test]
fn 読めないsvgは検査で理由を返し描いても止まらずテクスチャを作らない() {
    assert!(matches!(
        読めない.検査する(),
        Err(アイコンの不正::SVGを読めない(_))
    ));
    assert_eq!(見本.検査する(), Ok(()));
    let eguiの本体 = egui::Context::default();
    let 最初の数 = 確保したテクスチャの数(&eguiの本体);
    for _ in 0..3 {
        let _ = 描く(&eguiの本体, 読めない, None);
    }
    assert_eq!(確保したテクスチャの数(&eguiの本体), 最初の数);
    assert_eq!(覚えているアイコンの数(&eguiの本体), 1);
}

#[test]
fn しばらく描かれないアイコンは捨てられ使われ続けるアイコンは残る() {
    let eguiの本体 = egui::Context::default();
    let 最初の数 = 確保したテクスチャの数(&eguiの本体);
    let _ = 描く(&eguiの本体, 見本, None);
    for _ in 0..アイコンを捨てるまでの描画の回数 / 2 {
        let _ = 描く(&eguiの本体, 別の見本, None);
    }
    assert_eq!(覚えているアイコンの数(&eguiの本体), 2);
    for _ in 0..=アイコンを捨てるまでの描画の回数 {
        let _ = 描く(&eguiの本体, 別の見本, None);
    }
    assert_eq!(覚えているアイコンの数(&eguiの本体), 1);
    assert_eq!(確保したテクスチャの数(&eguiの本体), 最初の数 + 1);
}

#[test]
fn 強調色の上に置いたアイコンはテーマの強調色の上の文字色で塗る() {
    let eguiの本体 = egui::Context::default();
    common::accent::琥珀のテーマ(Some(common::accent::指定の文字色)).適用する(&eguiの本体);
    let 木を組む =
        || -> ノード<()> { sengen_egui::アイコン(&見本).強調色の上に置く().into() };
    let _ = 入力を指定して描画する(&eguiの本体, egui::RawInput::default(), &木を組む);
    let 出力 = 入力を指定して描画する(&eguiの本体, egui::RawInput::default(), &木を組む).1;
    assert_eq!(
        画像の塗りの色一覧(&出力),
        vec![common::accent::指定の文字色]
    );
}
