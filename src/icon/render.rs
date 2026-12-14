//! SVG の読み込みと、形（不透明度）だけの画素への描き出し。resvg を使い、文字と点画像は扱わない。

use resvg::{tiny_skia, usvg};

use crate::icon::アイコンの不正;
use crate::measure::論理画素;
use crate::texture::画素数の寸法;

/// 描き出せる長辺の画素の個数の上限。誤った大きさの指定で巨大な面を確保しないための歯止めである。
const 長辺の上限: u32 = 4096;

/// SVG の本文を読む。
pub(super) fn 読む(本文: &str) -> Result<usvg::Tree, アイコンの不正> {
    usvg::Tree::from_str(本文, &usvg::Options::default())
        .map_err(|理由| アイコンの不正::SVGを読めない(理由.to_string()))
}

fn 画素の個数へ丸める(値: f64) -> u32 {
    <u32 as egui::emath::Numeric>::from_f64(値.round().max(1.0))
}

/// 論理の大きさに画面の拡大率を掛けて整数へ丸めた、描く画素の長辺の個数。テクスチャの表の鍵と、描かずに求める寸法が同じ式を通すために使う。
pub(super) fn 長辺の画素の個数(大きさ: 論理画素, 表示倍率: f32) -> u32 {
    画素の個数へ丸める(f64::from(大きさ.eguiへ渡す値()) * f64::from(表示倍率))
}

/// 描く画素の面の寸法と、描くための元の大きさの組のことである。
struct 面の寸法 {
    元の幅: f64,
    元の高さ: f64,
    寸法: 画素数の寸法,
}

/// SVG の大きさから、長辺が指定の画素の個数になる面の寸法を求める。縦横比は SVG の大きさのまま保つ。
fn 面の寸法を求める(木: &usvg::Tree, 長辺: u32) -> 面の寸法 {
    let 長辺 = 長辺.clamp(1, 長辺の上限);
    let (元の幅, 元の高さ) = (f64::from(木.size().width()), f64::from(木.size().height()));
    let 倍率 = f64::from(長辺) / 元の幅.max(元の高さ);
    面の寸法 {
        元の幅,
        元の高さ,
        寸法: 画素数の寸法::生成する(
            画素の個数へ丸める(元の幅 * 倍率),
            画素の個数へ丸める(元の高さ * 倍率),
        ),
    }
}

/// 本文を、長辺が指定の画素の個数になる大きさで描くときの面の寸法を返す。SVG の寸法だけを読み、面は作らない。
pub(super) fn 描く寸法(
    本文: &str,
    長辺: u32,
) -> Result<画素数の寸法, アイコンの不正> {
    Ok(面の寸法を求める(&読む(本文)?, 長辺).寸法)
}

/// 本文を、長辺が指定の画素の個数になる大きさで描く。返すのは寸法と、白に不透明度だけを持つ赤緑青と不透明度のバイト列である。
/// 縦横比は SVG の大きさのまま保つ。
pub(super) fn 形を描く(
    本文: &str,
    長辺: u32,
) -> Result<(画素数の寸法, Vec<u8>), アイコンの不正> {
    let 木 = 読む(本文)?;
    let 面の寸法 {
        元の幅,
        元の高さ,
        寸法,
    } = 面の寸法を求める(&木, 長辺);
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
