//! SVG の読み込みと、形（不透明度）だけの画素への描き出し。resvg を使い、文字と点画像は扱わない。

use resvg::{tiny_skia, usvg};

use crate::icon::アイコンの不正;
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

/// 本文を、長辺が指定の画素の個数になる大きさで描く。返すのは寸法と、白に不透明度だけを持つ赤緑青と不透明度のバイト列である。
/// 縦横比は SVG の大きさのまま保つ。
pub(super) fn 形を描く(
    本文: &str,
    長辺: u32,
) -> Result<(画素数の寸法, Vec<u8>), アイコンの不正> {
    let 木 = 読む(本文)?;
    let 長辺 = 長辺.clamp(1, 長辺の上限);
    let (元の幅, 元の高さ) = (f64::from(木.size().width()), f64::from(木.size().height()));
    let 倍率 = f64::from(長辺) / 元の幅.max(元の高さ);
    let 幅 = 画素の個数へ丸める(元の幅 * 倍率);
    let 高さ = 画素の個数へ丸める(元の高さ * 倍率);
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
    Ok((画素数の寸法::生成する(幅, 高さ), バイト列))
}
