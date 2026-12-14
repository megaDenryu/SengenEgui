//! アイコンの定義。SVG の本文への静的な参照だけを持ち、読めるかどうかは作るときには調べない。
//!
//! 作るときに調べない理由は、`const` で定義でき、`include_str!` の結果をそのまま渡せる形にするためである。
//! SVG が読めないときは、描くときに失敗の印を出して理由を見せ、描く前に確かめたいときは `検査する` を呼ぶ。

use std::hash::{Hash, Hasher};

use crate::icon::render;
use crate::icon::table;
use crate::measure::{縦横の論理画素, 論理画素};
use crate::texture::{画素の並びの不正, 登録したテクスチャの参照};

/// アイコンとは、SVG の本文から描く、色を持たない形の絵のことである。
/// 同じ本文の文字列（同じ `include_str!`）から作ったアイコンは同じものとして比べ、覚えたテクスチャの表の鍵にする。
/// 色は貼るときに決まり、アイコン自身は持たない。
#[derive(Clone, Copy, Debug)]
pub struct アイコン {
    本文: &'static str,
}

impl アイコン {
    /// SVG の本文からアイコンを作る。`const` や `static` に置ける。`アイコン::svgの本文から作る(include_str!("歯車.svg"))` の形で使う。
    /// SVG が読めるかはここでは調べない。
    pub const fn svgの本文から作る(本文: &'static str) -> Self {
        Self { 本文 }
    }

    /// SVG が読め、大きさを持つかを調べる。描く前に確かめたいとき（起動の部分や試験）に使う。
    pub fn 検査する(&self) -> Result<(), アイコンの不正> {
        render::読む(self.本文).map(|_| ())
    }

    /// 論理の大きさの正方形に収まる大きさで描いたテクスチャを、覚えた表から返す。無ければ描いて覚える。
    pub(crate) fn テクスチャを得る(
        &self,
        eguiの本体: &egui::Context,
        大きさ: 論理画素,
    ) -> Result<登録したテクスチャの参照, アイコンの不正> {
        table::テクスチャを得る(eguiの本体, *self, 大きさ)
    }

    /// 描くと画面に出る大きさを、描かずに求める。論理の大きさの正方形へ、縦横比を保って収めた大きさである(テクスチャの画素の寸法を正方形へ収める、egui の画像の式と同じ)。
    /// SVG の寸法だけを読み、テクスチャは作らず、egui の記憶へ書かない。SVG が読めなければ、描くときと同じく読めない理由を返す。
    pub(crate) fn 収めた論理の大きさ(
        &self,
        大きさ: 論理画素,
        表示倍率: f32,
    ) -> Result<縦横の論理画素, アイコンの不正> {
        let 寸法 = render::描く寸法(self.本文, render::長辺の画素の個数(大きさ, 表示倍率))?;
        let 辺 = 大きさ.eguiへ渡す値();
        let (幅, 高さ) = (
            <f32 as egui::emath::Numeric>::from_f64(f64::from(寸法.幅())),
            <f32 as egui::emath::Numeric>::from_f64(f64::from(寸法.高さ())),
        );
        let 倍率 = (辺 / 幅).min(辺 / 高さ);
        Ok(縦横の論理画素::生成する(
            論理画素::生成する(幅 * 倍率),
            論理画素::生成する(高さ * 倍率),
        ))
    }

    pub(crate) fn 本文(&self) -> &'static str {
        self.本文
    }
}

impl PartialEq for アイコン {
    fn eq(&self, 相手: &Self) -> bool {
        std::ptr::eq(self.本文.as_ptr(), 相手.本文.as_ptr()) && self.本文.len() == 相手.本文.len()
    }
}

impl Eq for アイコン {}

impl Hash for アイコン {
    fn hash<H: Hasher>(&self, 状態: &mut H) {
        self.本文.as_ptr().hash(状態);
        self.本文.len().hash(状態);
    }
}

/// アイコンの不正とは、アイコンを描けない理由の区別のことである。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum アイコンの不正 {
    /// SVG として読めない。中身は読み込みの失敗の理由である。
    SVGを読めない(String),
    /// 描く大きさの画素の面を確保できない。
    描く大きさを作れない {
        /// 求めた幅の画素の個数。
        幅: u32,
        /// 求めた高さの画素の個数。
        高さ: u32,
    },
    /// 描いた画素から画素の並びを作れない。
    画素の並びを作れない(画素の並びの不正),
}

impl std::fmt::Display for アイコンの不正 {
    fn fmt(&self, 出力: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::SVGを読めない(理由) => write!(出力, "SVG を読めない: {理由}"),
            Self::描く大きさを作れない { 幅, 高さ } => {
                write!(出力, "{幅}x{高さ}画素の面を確保できない")
            }
            Self::画素の並びを作れない(不正) => {
                write!(出力, "画素の並びを作れない: {不正}")
            }
        }
    }
}

impl std::error::Error for アイコンの不正 {}
