//! 部品の描き手を当てる。子を描くあいだだけ、egui の本体に当たっている部品の描き手を、指定の描き手に置き換える。
//! None を渡した範囲は、画面の全体に描き手を適用していても、egui が今までどおりに描く。
//! シーンビューの上の部品のように、飾らない区画を利用する側が決められるようにするための付け足しである。

use std::rc::Rc;
use std::sync::Arc;

use crate::tree::ノード;
use crate::部品の描き手の差し替え::{適用中の描き手, 部品の描き手};

/// 部品の描き手を当てる型とは、子と、子を描くあいだだけ当てる部品の描き手（None なら描き手を当てない）の組の記述のことである。
pub struct 部品の描き手を当てる型<M> {
    子: ノード<M>,
    描き手: Option<Arc<dyn 部品の描き手>>,
}

impl<M> 部品の描き手を当てる型<M> {
    pub(crate) fn 新規(
        子: ノード<M>, 描き手: Option<Arc<dyn 部品の描き手>>
    ) -> Self {
        Self { 子, 描き手 }
    }
}

impl<M: Clone> 部品の描き手を当てる型<M> {
    pub(crate) fn 描画する(
        &self,
        ui: &mut egui::Ui,
        発行した応答: &mut Vec<M>,
    ) -> egui::Response {
        let eguiの本体 = ui.ctx().clone();
        適用中の描き手::置き換えて描く(&eguiの本体, self.描き手.clone(), || {
            self.子.描画する(ui, 発行した応答)
        })
    }
}

impl<M: 'static> 部品の描き手を当てる型<M> {
    pub(crate) fn 写す<N: 'static>(
        self,
        応答を変換する: Rc<dyn Fn(M) -> N>,
    ) -> 部品の描き手を当てる型<N> {
        部品の描き手を当てる型 {
            子: self.子.rcで写す(応答を変換する),
            描き手: self.描き手,
        }
    }
}
