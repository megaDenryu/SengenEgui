//! @purpose 子の中の部品の、引いている途中・押している途中・焦点・打ちかけ・開いた一覧を、鍵ごとに分ける付け足し。子の見た目と配置は変えない。

use std::rc::Rc;

use crate::measure::{大きさの見積もり, 置ける範囲};
use crate::tree::ノード;
use crate::tree::大きさを見積もる材料;
use crate::tree::操作の途中を分ける鍵def::操作の途中を分ける鍵;

/// 操作の途中を鍵で分ける型とは、子と、子の中の部品の操作の途中を分ける鍵の組の記述のことである。
pub struct 操作の途中を鍵で分ける型<M> {
    子: ノード<M>,
    鍵: String,
}

impl<M> 操作の途中を鍵で分ける型<M> {
    pub(super) fn 新規(子: ノード<M>, 鍵: String) -> Self {
        Self { 子, 鍵 }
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
}

impl<M: Clone> 操作の途中を鍵で分ける型<M> {
    pub(super) fn 描画する(
        &self,
        ui: &mut egui::Ui,
        発行した応答: &mut Vec<M>,
    ) -> egui::Response {
        操作の途中を分ける鍵::当てて描く(
            ui,
            &self.鍵,
            |ui| self.子.描画する(ui, 発行した応答),
        )
    }
}

impl<M: 'static> 操作の途中を鍵で分ける型<M> {
    pub(super) fn 写す<N: 'static>(
        self,
        応答を変換する: Rc<dyn Fn(M) -> N>,
    ) -> 操作の途中を鍵で分ける型<N> {
        操作の途中を鍵で分ける型::新規(self.子.rcで写す(応答を変換する), self.鍵)
    }
}
