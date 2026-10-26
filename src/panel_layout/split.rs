//! 枠の分割。場所を左右か上下の2つに分け、前の子（左か上）が占める比率を持つ。
//! 子の木の書き換えは枠の木が持ち、ここは分割の形と読み出しだけを持つ。

use super::tree::枠の木;
use crate::measure::割合;

/// 枠の分割とは、場所を左右か上下の2つに分け、前の子（左か上）が占める比率を持つものである。
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct 枠の分割<P> {
    pub(super) 向き: 分割の向き,
    pub(super) 前の比率: 割合,
    pub(super) 前: 枠の木<P>,
    pub(super) 後: 枠の木<P>,
}

/// 分割の向きとは、分割が2つの子を左右と上下のどちらに並べるかの区別のことである。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum 分割の向き {
    /// 前の子を左に、後の子を右に並べる。
    左右に並べる,
    /// 前の子を上に、後の子を下に並べる。
    上下に並べる,
}

/// 分割の側とは、分割の2つの子のどちらをたどるかの区別のことである。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum 分割の側 {
    前,
    後,
}

impl<P> 枠の分割<P> {
    /// 向きと、前の子が占める比率と、2つの子から分割を作る。
    pub fn new(
        向き: 分割の向き, 前の比率: 割合, 前: 枠の木<P>, 後: 枠の木<P>
    ) -> Self {
        Self {
            向き,
            前の比率,
            前,
            後,
        }
    }

    /// 2つの子を並べる向き。
    pub fn 向き(&self) -> 分割の向き {
        self.向き
    }

    /// 前の子（左か上）が占める比率。
    pub fn 前の比率(&self) -> 割合 {
        self.前の比率
    }

    /// 前の子（左か上）。
    pub fn 前(&self) -> &枠の木<P> {
        &self.前
    }

    /// 後の子（右か下）。
    pub fn 後(&self) -> &枠の木<P> {
        &self.後
    }
}
