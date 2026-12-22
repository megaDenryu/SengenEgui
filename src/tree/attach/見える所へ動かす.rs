//! 子を見える所へ動かす。子を描いた直後に、合図がまだ使われていなければ、子が見えるところまで、囲むスクロール領域を動かす。

use std::cell::Cell;
use std::rc::Rc;

use crate::measure::{大きさの見積もり, 置ける範囲};
use crate::tree::ノード;
use crate::tree::大きさを見積もる材料;

/// 見える所へ動かす合図とは、子を見える所へ動かす求め1回分のことである。子を描いたときに一度だけ使われ、
/// その後の描画では何も起きないので、利用者がスクロールした位置を戻さない。複製は同じ合図を指す。
#[derive(Clone, Debug)]
pub struct 見える所へ動かす合図 {
    未使用か: Rc<Cell<bool>>,
}

impl 見える所へ動かす合図 {
    /// まだ使われていない合図を作る。動かしたい出来事が起きたときに作り直す。
    pub fn new() -> Self {
        Self {
            未使用か: Rc::new(Cell::new(true)),
        }
    }

    fn take(&self) -> bool {
        self.未使用か.replace(false)
    }
}

impl Default for 見える所へ動かす合図 {
    fn default() -> Self {
        Self::new()
    }
}

/// 見える所へ動かす型とは、子と、その子を見える所へ動かす合図の組のことである。
/// 設計上の分類は M不変Data である。
pub struct 見える所へ動かす型<M> {
    子: ノード<M>,
    合図: 見える所へ動かす合図,
}

impl<M> 見える所へ動かす型<M> {
    pub(super) fn 新規(子: ノード<M>, 合図: 見える所へ動かす合図) -> Self {
        Self { 子, 合図 }
    }

    /// 包んでいる子のノード。使った範囲に矩形を数えるかを、子に合わせるのに使う。
    pub(super) fn 子(&self) -> &ノード<M> {
        &self.子
    }

    // 大きさの見積もり。この付け足しは子の大きさを変えないので、子の見積もりをそのまま返す。
    pub(crate) fn 大きさを見積もる(
        &self,
        材料: &大きさを見積もる材料,
        範囲: 置ける範囲,
    ) -> 大きさの見積もり {
        self.子.大きさを見積もる(材料, 範囲)
    }
}

impl<M: Clone> 見える所へ動かす型<M> {
    pub(super) fn 描画する(
        &self,
        ui: &mut egui::Ui,
        発行した応答: &mut Vec<M>,
    ) -> egui::Response {
        let 反応 = self.子.描画する(ui, 発行した応答);
        // @external 大きさを測るだけの回と見えない Ui では位置が定まらない。空のノードは親の反応を返すので、その矩形へは動かさない。
        if ui.is_visible()
            && !ui.is_sizing_pass()
            && 反応.id != ui.unique_id()
            && self.合図.take()
        {
            反応.scroll_to_me(None);
        }
        反応
    }
}

impl<M: 'static> 見える所へ動かす型<M> {
    pub(super) fn 写す<N: 'static>(
        self,
        変換: Rc<dyn Fn(M) -> N>,
    ) -> 見える所へ動かす型<N> {
        見える所へ動かす型::新規(self.子.rcで写す(変換), self.合図)
    }
}
