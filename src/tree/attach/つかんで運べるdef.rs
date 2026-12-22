//! つかんで運べるようにする付け足し。子を描いた反応に、同じ識別子のままドラッグの感度を足し、ドラッグが始まった描画で運ぶ値を置く。
//! 子のクリックはそのまま効く。ドラッグだけを受ける領域を子の上に重ねる `ドラッグ元` は、子のクリックを奪う。
//! 子がドラッグの持ち主になるので、背後のスクロール領域はドラッグを受けない。

use std::any::Any;
use std::rc::Rc;

use crate::measure::{大きさの見積もり, 置ける範囲};
use crate::tree::ノード;
use crate::tree::大きさを見積もる材料;

type 運ぶ値を置く手続き = Rc<dyn Fn(&egui::Response)>;

/// つかんで運べる型とは、押下を受ける子と、つかんで運ぶ値の組の記述のことである。
pub struct つかんで運べる型<M> {
    子: ノード<M>,
    運ぶ値を置く: 運ぶ値を置く手続き,
}

impl<M> つかんで運べる型<M> {
    pub(crate) fn 新規<運ぶ値: Clone + Any + Send + Sync>(
        子: ノード<M>,
        運ぶ値: 運ぶ値,
    ) -> Self {
        Self {
            子,
            運ぶ値を置く: Rc::new(move |反応| {
                if 反応.drag_started_by(egui::PointerButton::Primary) {
                    反応.dnd_set_drag_payload(運ぶ値.clone());
                }
            }),
        }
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

impl<M: Clone> つかんで運べる型<M> {
    pub(crate) fn 描画する(
        &self,
        ui: &mut egui::Ui,
        発行した応答: &mut Vec<M>,
    ) -> egui::Response {
        // @external egui の `Response::interact` は、足した感度を同じ識別子の部品の感度へ合わせる。
        let 反応 = self
            .子
            .描画する(ui, 発行した応答)
            .interact(egui::Sense::drag());
        (self.運ぶ値を置く)(&反応);
        反応
    }
}

impl<M: 'static> つかんで運べる型<M> {
    pub(crate) fn 写す<N: 'static>(
        self,
        応答を変換する: Rc<dyn Fn(M) -> N>,
    ) -> つかんで運べる型<N> {
        つかんで運べる型 {
            子: self.子.rcで写す(応答を変換する),
            運ぶ値を置く: self.運ぶ値を置く,
        }
    }
}
