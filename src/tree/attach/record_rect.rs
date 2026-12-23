//! 部品を描いたあと、その矩形を利用する側へ渡す。

use std::cell::Cell;
use std::rc::Rc;

use crate::measure::論理画素の矩形;
use crate::measure::{大きさの見積もり, 置ける範囲};
use crate::tree::ノード;
use crate::tree::大きさを見積もる材料;

/// 部品の矩形の記録とは、1つの部品の描画結果を受け取る書き込み先のことである。
/// 描画のたびに `default()` で空の記録を作る。複製は同じ記録を指す。
#[derive(Clone, Default)]
pub struct 部品の矩形の記録 {
    見える矩形: Rc<Cell<Option<論理画素の矩形>>>,
    置いた矩形: Rc<Cell<Option<論理画素の矩形>>>,
}

impl 部品の矩形の記録 {
    /// 部品を描いた直後から読める、同じ描画の画面の論理画素の矩形。親の領域の見える範囲で切った矩形であり、はみ出した分は含まない。
    /// 部品が描かれないか、見える範囲が無い場合は `None` を返す。部品が親の領域に収まったかを知るには、切らない `置いた矩形()` と比べる。
    pub fn 見える矩形(&self) -> Option<論理画素の矩形> {
        self.見える矩形.get()
    }

    /// 部品を描いた直後から読める、同じ描画で egui が部品に割り当てた矩形。画面の論理画素である。
    /// `見える矩形()` と違い、親の領域の見える範囲で切らない。部品が親の領域からはみ出すと、`見える矩形()` は見える部分だけになり、
    /// この矩形ははみ出した分まで含む。ちょうど収まったときは2つが一致し、切れたときは `見える矩形()` が小さくなる。
    /// 部品が描かれなかった場合は `None` を返す。部品が見える範囲の外にあるときは、`見える矩形()` が `None` でも、この矩形は `Some` になる。
    pub fn 置いた矩形(&self) -> Option<論理画素の矩形> {
        self.置いた矩形.get()
    }
}

/// 矩形を記録する型とは、子と、その子の描画結果を書き込む記録の組のことである。
/// 設計上の分類は M不変Data である。
pub struct 矩形を記録する型<M> {
    子: ノード<M>,
    記録: 部品の矩形の記録,
}

impl<M> 矩形を記録する型<M> {
    pub(super) fn 新規(子: ノード<M>, 記録: 部品の矩形の記録) -> Self {
        Self { 子, 記録 }
    }
}

impl<M> 矩形を記録する型<M> {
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

impl<M: Clone> 矩形を記録する型<M> {
    pub(super) fn 描画する(
        &self,
        ui: &mut egui::Ui,
        発行した応答: &mut Vec<M>,
    ) -> egui::Response {
        let 反応 = self.子.描画する(ui, 発行した応答);
        // 空のノードや閉じた窓は親の反応を返すため、その矩形は記録しない。
        let 描かれたか = ui.is_visible() && !ui.is_sizing_pass() && 反応.id != ui.unique_id();
        let 全体の座標へ = ui.ctx().layer_transform_to_global(反応.layer_id);
        let 全体の座標の矩形 = |矩形: egui::Rect| {
            論理画素の矩形::eguiの矩形から作る(
                全体の座標へ.map_or(矩形, |変換| 変換 * 矩形),
            )
        };
        let 見える矩形 = 描かれたか
            .then(|| 反応.rect.intersect(反応.interact_rect))
            .filter(egui::Rect::is_positive)
            .map(全体の座標の矩形);
        let 置いた矩形 = 描かれたか
            .then_some(反応.rect)
            .filter(egui::Rect::is_positive)
            .map(全体の座標の矩形);
        self.記録.見える矩形.set(見える矩形);
        self.記録.置いた矩形.set(置いた矩形);
        反応
    }
}

impl<M: 'static> 矩形を記録する型<M> {
    pub(super) fn 写す<N: 'static>(
        self,
        変換: Rc<dyn Fn(M) -> N>,
    ) -> 矩形を記録する型<N> {
        矩形を記録する型::新規(self.子.rcで写す(変換), self.記録)
    }
}
