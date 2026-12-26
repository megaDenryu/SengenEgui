//! ドラッグ元。子をドラッグで運び出せるようにし、運ぶ値を egui の運搬記憶へ置く。
//! 運ぶ値の型はノードへ変換する時点で閉包へ閉じ込め、ノードの列挙は型引数 M だけを持つ。
//! ドラッグ中は egui が子の見た目をポインタの位置へ複写して描く。

use std::any::Any;
use std::rc::Rc;

use crate::measure::{大きさの見積もり, 置ける範囲};
use crate::tree::ノード;
use crate::tree::大きさを見積もる材料;
use crate::tree::操作の途中を分ける鍵def::操作の途中を分ける鍵;

type 運びながら描画する手続き =
    Rc<dyn Fn(&mut egui::Ui, egui::Id, &mut dyn FnMut(&mut egui::Ui)) -> egui::Response>;

/// ドラッグ元型とは、子と、ドラッグで運ぶ値の組の記述のことである。
pub struct ドラッグ元型<M> {
    識別子: String,
    子: ノード<M>,
    運びながら描画する: 運びながら描画する手続き,
}

impl<M> ドラッグ元型<M> {
    pub(crate) fn 新規<運ぶ値: Clone + Any + Send + Sync>(
        識別子: String,
        運ぶ値: 運ぶ値,
        子: ノード<M>,
    ) -> Self {
        Self {
            識別子,
            子,
            運びながら描画する: Rc::new(move |ui, 運ぶ部品の識別子, 中身を描く| {
                ui.dnd_drag_source(運ぶ部品の識別子, 運ぶ値.clone(), |内側| {
                    中身を描く(内側)
                })
                .response
            }),
        }
    }
}

impl<M> ドラッグ元型<M> {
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

impl<M: Clone> ドラッグ元型<M> {
    pub(crate) fn 描画する(
        &self,
        ui: &mut egui::Ui,
        発行した応答: &mut Vec<M>,
    ) -> egui::Response {
        let 運ぶ部品の識別子 = 操作の途中を分ける鍵::識別子へ混ぜる(
            ui.ctx(),
            ui.make_persistent_id(&self.識別子),
        );
        (self.運びながら描画する)(ui, 運ぶ部品の識別子, &mut |内側| {
            self.子.描画する(内側, 発行した応答);
        })
    }
}

impl<M: 'static> ドラッグ元型<M> {
    pub(crate) fn 写す<N: 'static>(
        self,
        応答を変換する: Rc<dyn Fn(M) -> N>,
    ) -> ドラッグ元型<N> {
        ドラッグ元型 {
            識別子: self.識別子,
            子: self.子.rcで写す(応答を変換する),
            運びながら描画する: self.運びながら描画する,
        }
    }
}
