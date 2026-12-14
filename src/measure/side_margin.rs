//! 上下左右の余白。枠の4辺それぞれに空ける余白を、辺ごとに別の整数の論理画素で持つ値である。
//! egui の `Margin` が辺ごとに i8 で受けるため、1辺の長さには範囲を型で保証した `余白の画素` を使う。
//! 全部の API が const であり、スタイルの名前付き定数の中で組める。

use crate::measure::{縦横の論理画素, 余白の画素};

/// 上下左右の余白とは、枠の上・下・左・右の4辺それぞれに空ける余白の画素の組のことである。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct 上下左右の余白 {
    上: 余白の画素,
    下: 余白の画素,
    左: 余白の画素,
    右: 余白の画素,
}

impl 上下左右の余白 {
    /// 4辺に同じ長さの余白を作る。
    pub const fn 四辺に同じ値から作る(長さ: 余白の画素) -> Self {
        Self {
            上: 長さ,
            下: 長さ,
            左: 長さ,
            右: 長さ,
        }
    }

    /// 上と下の余白を置き換えた余白を返す。左と右は元のまま残す。
    pub const fn 上下を置き換える(self, 長さ: 余白の画素) -> Self {
        Self {
            上: 長さ,
            下: 長さ,
            ..self
        }
    }

    /// 左と右の余白を置き換えた余白を返す。上と下は元のまま残す。
    pub const fn 左右を置き換える(self, 長さ: 余白の画素) -> Self {
        Self {
            左: 長さ,
            右: 長さ,
            ..self
        }
    }

    /// 上の余白だけを置き換えた余白を返す。
    pub const fn 上を置き換える(self, 長さ: 余白の画素) -> Self {
        Self {
            上: 長さ, ..self
        }
    }

    /// 下の余白だけを置き換えた余白を返す。
    pub const fn 下を置き換える(self, 長さ: 余白の画素) -> Self {
        Self {
            下: 長さ, ..self
        }
    }

    /// 左の余白だけを置き換えた余白を返す。
    pub const fn 左を置き換える(self, 長さ: 余白の画素) -> Self {
        Self {
            左: 長さ, ..self
        }
    }

    /// 右の余白だけを置き換えた余白を返す。
    pub const fn 右を置き換える(self, 長さ: 余白の画素) -> Self {
        Self {
            右: 長さ, ..self
        }
    }

    /// 上の余白。
    pub const fn 上(self) -> 余白の画素 {
        self.上
    }

    /// 下の余白。
    pub const fn 下(self) -> 余白の画素 {
        self.下
    }

    /// 左の余白。
    pub const fn 左(self) -> 余白の画素 {
        self.左
    }

    /// 右の余白。
    pub const fn 右(self) -> 余白の画素 {
        self.右
    }

    /// 横(左と右の合計)と縦(上と下の合計)の余白の長さを、縦横の論理画素で返す。余白が子の置ける範囲と大きさの見積もりへ与える増減の量である。
    pub fn 縦横の合計(self) -> 縦横の論理画素 {
        縦横の論理画素::生成する(
            self.左.to論理画素() + self.右.to論理画素(),
            self.上.to論理画素() + self.下.to論理画素(),
        )
    }

    // egui の余白から作る。egui の余白は i8 で負にもなりうるため、負の辺は0にする。egui から受け取る境界でだけ使う。
    pub(crate) fn eguiの余白から作る(余白: egui::Margin) -> Self {
        let 辺 = |値: i8| 余白の画素::生成を試みる(i32::from(値)).unwrap_or_default();
        Self {
            上: 辺(余白.top),
            下: 辺(余白.bottom),
            左: 辺(余白.left),
            右: 辺(余白.right),
        }
    }

    /// egui の余白へ変換する。この API 以外で生の値へ戻さない。
    pub const fn eguiへ渡す値(self) -> egui::Margin {
        egui::Margin {
            left: self.左.eguiへ渡す値(),
            right: self.右.eguiへ渡す値(),
            top: self.上.eguiへ渡す値(),
            bottom: self.下.eguiへ渡す値(),
        }
    }
}

/// 4辺に同じ余白を短く書くための生成の API。`余白画素(8)` のように使う。辺ごとに変えるときは、
/// `余白画素(8).左右を置き換える(余白の画素::生成する(12))` のように置き換えのメソッドを続ける。
pub const fn 余白画素(値: i8) -> 上下左右の余白 {
    上下左右の余白::四辺に同じ値から作る(余白の画素::生成する(値))
}
