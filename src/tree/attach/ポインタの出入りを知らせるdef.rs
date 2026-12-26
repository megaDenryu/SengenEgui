//! @purpose 子の描いた範囲へポインタが乗ったときと、外れたときに、1回ずつ応答を発する付け足し。子の置き場所と、押す・引くの働きは変えない。

use std::rc::Rc;

use super::ポインタの出入りkind::ポインタの出入りKind;
use crate::measure::{大きさの見積もり, 置ける範囲};
use crate::tree::ノード;
use crate::tree::大きさを見積もる材料;
use crate::tree::操作の途中を分ける鍵def::操作の途中を分ける鍵;

/// ポインタの出入りを知らせる型とは、子と、子の出入りを見分ける識別子と、出入りから応答を作る指定の組の記述のことである。
pub struct ポインタの出入りを知らせる型<M> {
    子: ノード<M>,
    識別子: String,
    応答を作る: Rc<dyn Fn(ポインタの出入りKind) -> M>,
}

impl<M> ポインタの出入りを知らせる型<M> {
    pub(super) fn 新規(
        子: ノード<M>,
        識別子: String,
        応答を作る: Rc<dyn Fn(ポインタの出入りKind) -> M>,
    ) -> Self {
        Self {
            子,
            識別子,
            応答を作る,
        }
    }

    /// 包んでいる子のノード。使った範囲に矩形を数えるかを、子に合わせるのに使う。
    pub(super) fn 子(&self) -> &ノード<M> {
        &self.子
    }

    // @contract この付け足しは子の大きさを変えないので、子の見積もりをそのまま返す。
    pub(crate) fn 大きさを見積もる(
        &self,
        材料: &大きさを見積もる材料,
        範囲: 置ける範囲,
    ) -> 大きさの見積もり {
        self.子.大きさを見積もる(材料, 範囲)
    }

    /// @contract 乗っていた覚えは、直前の描画で書いたものだけを読む。子を描かなかった後に、古い覚えで外れたことを知らせないためである。
    /// 同じ描画を捨てて描き直す回は、同じ番号の覚えを読むので、応答を2度発しない。
    fn take出入り(
        &self,
        eguiの本体: &egui::Context,
        乗っているか: bool,
    ) -> Option<ポインタの出入りKind> {
        let 覚えの識別子 = 操作の途中を分ける鍵::識別子へ混ぜる(
            eguiの本体,
            egui::Id::new(("SengenEgui のポインタの出入り", &self.識別子)),
        );
        let 描画の番号 = eguiの本体.cumulative_frame_nr();
        let 乗っていたか = eguiの本体
            .data(|記憶域| 記憶域.get_temp::<u64>(覚えの識別子))
            .is_some_and(|前の番号| 前の番号 + 1 >= 描画の番号);
        eguiの本体.data_mut(|記憶域| {
            if 乗っているか {
                記憶域.insert_temp(覚えの識別子, 描画の番号);
            } else {
                記憶域.remove::<u64>(覚えの識別子);
            }
        });
        match (乗っていたか, 乗っているか) {
            (false, true) => Some(ポインタの出入りKind::乗った),
            (true, false) => Some(ポインタの出入りKind::外れた),
            (true, true) | (false, false) => None,
        }
    }
}

impl<M: Clone> ポインタの出入りを知らせる型<M> {
    pub(super) fn 描画する(
        &self,
        ui: &mut egui::Ui,
        発行した応答: &mut Vec<M>,
    ) -> egui::Response {
        let 反応 = self.子.描画する(ui, 発行した応答);
        if ui.is_sizing_pass() || !ui.is_visible() {
            return 反応;
        }
        // @external `contains_pointer` は、子の中の部品がポインタを受けていても、手前の層に覆われていなければ真になる。
        // @contract 空のノードや閉じた窓は親の反応を返すので、乗っていると読まない。
        let 乗っているか = 反応.id != ui.unique_id() && 反応.contains_pointer();
        if let Some(出入り) = self.take出入り(ui.ctx(), 乗っているか) {
            発行した応答.push((self.応答を作る)(出入り));
        }
        反応
    }
}

impl<M: 'static> ポインタの出入りを知らせる型<M> {
    pub(super) fn 写す<N: 'static>(
        self,
        応答を変換する: Rc<dyn Fn(M) -> N>,
    ) -> ポインタの出入りを知らせる型<N> {
        let 元の応答 = self.応答を作る;
        let 変換 = Rc::clone(&応答を変換する);
        ポインタの出入りを知らせる型 {
            子: self.子.rcで写す(応答を変換する),
            識別子: self.識別子,
            応答を作る: Rc::new(move |出入り| 変換(元の応答(出入り))),
        }
    }
}
