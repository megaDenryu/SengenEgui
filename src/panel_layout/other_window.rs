//! メインでないウインドウ。利用者がタブをウインドウの外へ落として開いた OS のウインドウ1つぶんの並べ方である。
//! パネルが1つも無いメインでないウインドウは存在しないため、木は Option でなく必ず1つ持つ。

use super::tree::枠の木;
use super::window::ウインドウの位置と大きさ;
use super::ウインドウの識別子def::ウインドウの番号;

/// メインでないウインドウとは、番号と、OS のウインドウの位置と大きさと、その中の枠の木の組のことである。
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct メインでないウインドウ<P> {
    番号: ウインドウの番号,
    位置と大きさ: ウインドウの位置と大きさ,
    木: 枠の木<P>,
}

impl<P> メインでないウインドウ<P> {
    pub(super) fn new(
        番号: ウインドウの番号,
        位置と大きさ: ウインドウの位置と大きさ,
        木: 枠の木<P>,
    ) -> Self {
        Self {
            番号,
            位置と大きさ,
            木,
        }
    }

    /// 並べ方がこのウインドウへ配った番号。
    pub fn 番号(&self) -> ウインドウの番号 {
        self.番号
    }

    /// OS のウインドウの位置と大きさ。
    pub fn 位置と大きさ(&self) -> ウインドウの位置と大きさ {
        self.位置と大きさ
    }

    /// ウインドウの中の枠の木。
    pub fn 木(&self) -> &枠の木<P> {
        &self.木
    }

    pub(super) fn with位置と大きさ(
        self, 位置と大きさ: ウインドウの位置と大きさ
    ) -> Self {
        Self {
            位置と大きさ,
            ..self
        }
    }

    /// 木を書き換えたウインドウ。書き換えた木が空ならウインドウも無くなり、None を返す。
    pub(super) fn 木を書き換えたウインドウ(
        self,
        書き換え: impl FnOnce(枠の木<P>) -> Option<枠の木<P>>,
    ) -> Option<Self> {
        let 木 = 書き換え(self.木)?;
        Some(Self { 木, ..self })
    }
}
