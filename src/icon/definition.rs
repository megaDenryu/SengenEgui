//! アイコンの定義。SVG の本文への静的な参照だけを持ち、読めるかどうかは作るときには調べない。
//!
//! 作るときに調べない理由は、`const` で定義でき、`include_str!` の結果をそのまま渡せる形にするためである。
//! SVG が読めないときは、描くときに失敗の印を出して理由を見せ、描く前に確認したいときは `検査する` を呼ぶ。

use std::hash::{Hash, Hasher};

use crate::icon::render;
use crate::icon::table;
use crate::icon::元の寸法def::SVGの元の寸法;
use crate::measure::論理画素;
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

    /// SVG が読め、大きさを持つかを調べる。描く前に確認したいとき（起動の部分やテスト）に使う。
    pub fn 検査する(&self) -> Result<(), アイコンの不正> {
        render::try_parse本文(self.本文).map(|_| ())
    }

    /// 論理の大きさの正方形に収まる大きさで描いたテクスチャを、覚えた表から返す。無ければ描いて覚える。
    pub(crate) fn テクスチャを得る(
        &self,
        eguiの本体: &egui::Context,
        大きさ: 論理画素,
    ) -> Result<登録したテクスチャの参照, アイコンの不正> {
        table::テクスチャを得る(eguiの本体, *self, 大きさ)
    }

    /// SVG を解析して元の寸法を計算する。SVG の寸法だけを読み、テクスチャは作らない。SVG が読めなければ、描くときと同じく読めない理由を返す。
    /// 元の寸法は本文だけで決まるので、見積もりの材料がアイコンごとに1回だけ計算して覚える。
    pub(crate) fn try_calc元の寸法(&self) -> Result<SVGの元の寸法, アイコンの不正> {
        render::try_parse本文(self.本文).map(|木| SVGの元の寸法::from木(&木))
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
