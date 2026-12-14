//! SVG の読み込みと、形（不透明度）だけの画素への描き出し。resvg を使い、文字と点画像は扱わない。

use resvg::{tiny_skia, usvg};

use crate::icon::アイコンの不正;
use crate::icon::元の寸法def::SVGの元の寸法;
use crate::measure::論理画素;
use crate::texture::画素数の寸法;

/// SVG の本文を解析する。
pub(super) fn try_parse本文(本文: &str) -> Result<usvg::Tree, アイコンの不正> {
    usvg::Tree::from_str(本文, &usvg::Options::default())
        .map_err(|理由| アイコンの不正::SVGを読めない(理由.to_string()))
}

pub(super) fn 画素の個数へ丸める(値: f64) -> u32 {
    <u32 as egui::emath::Numeric>::from_f64(値.round().max(1.0))
}

/// 論理の大きさに画面の拡大率を掛けて整数へ丸めた、描く画素の長辺の個数。テクスチャの表の鍵と、描かずに計算する寸法が同じ式を通すために使う。
pub(super) fn calc長辺の画素の個数(大きさ: 論理画素, 表示倍率: f32) -> u32 {
    画素の個数へ丸める(f64::from(大きさ.eguiへ渡す値()) * f64::from(表示倍率))
}

/// 描く画素の面の寸法と、描くための元の大きさの組のことである。
struct 面の寸法 {
    元の幅: f64,
    元の高さ: f64,
    寸法: 画素数の寸法,
}

/// SVG の大きさから、長辺が指定の画素の個数になる面の寸法を計算する。縦横比は SVG の大きさのまま保つ。
/// 寸法の式は、描かずに見積もるときと同じ `SVGの元の寸法::calc描く寸法` を通す。
fn calc面の寸法(木: &usvg::Tree, 長辺: u32) -> 面の寸法 {
    let 元の寸法 = SVGの元の寸法::from木(木);
    面の寸法 {
        元の幅: 元の寸法.幅,
        元の高さ: 元の寸法.高さ,
        寸法: 元の寸法.calc描く寸法(長辺),
    }
}

/// 本文を、長辺が指定の画素の個数になる大きさで描く。返すのは寸法と、白に不透明度だけを持つ赤緑青と不透明度のバイト列である。
/// 縦横比は SVG の大きさのまま保つ。
pub(super) fn 形を描く(
    本文: &str,
    長辺: u32,
) -> Result<(画素数の寸法, Vec<u8>), アイコンの不正> {
    let 木 = try_parse本文(本文)?;
    let 面の寸法 {
        元の幅,
        元の高さ,
        寸法,
    } = calc面の寸法(&木, 長辺);
    let (幅, 高さ) = (寸法.幅(), 寸法.高さ());
    let mut 面 = tiny_skia::Pixmap::new(幅, 高さ)
        .ok_or(アイコンの不正::描く大きさを作れない { 幅, 高さ })?;
    let 変換 = tiny_skia::Transform::from_scale(
        <f32 as egui::emath::Numeric>::from_f64(f64::from(幅) / 元の幅),
        <f32 as egui::emath::Numeric>::from_f64(f64::from(高さ) / 元の高さ),
    );
    resvg::render(&木, 変換, &mut 面.as_mut());
    let バイト列 = 面
        .data()
        .chunks_exact(4)
        .flat_map(|画素| [255, 255, 255, 画素[3]])
        .collect();
    Ok((寸法, バイト列))
}
