//! 色選択。押すと色の編集画面が開き、色が変わるたびに新しい色から作った応答を発行する。

use std::rc::Rc;

use crate::measure::{大きさの見積もり, 置ける範囲, 縦横の論理画素};
use crate::tree::大きさを見積もる材料;

/// 色選択型とは、色を編集する部品の記述のことである。
pub struct 色選択型<M> {
    現在の色: egui::Color32,
    新しい色から応答を作る: Box<dyn Fn(egui::Color32) -> M>,
}

impl<M> 色選択型<M> {
    pub(crate) fn 新規(
        現在の色: egui::Color32,
        新しい色から応答を作る: Box<dyn Fn(egui::Color32) -> M>,
    ) -> Self {
        Self {
            現在の色,
            新しい色から応答を作る,
        }
    }

    /// 色の見本のボタンの大きさを、描く前に見積もる。egui の `color_edit_button_srgba` は、押せる部品の標準の大きさ(`interact_size`)のボタンを置く。
    /// 色を編集する画面は押したときに開く浮かぶ物なので、見積もりに入れない。
    pub(crate) fn 大きさを見積もる(
        &self,
        材料: &大きさを見積もる材料,
        _範囲: 置ける範囲,
    ) -> 大きさの見積もり {
        大きさの見積もり::大きさ(縦横の論理画素::eguiの大きさから作る(
            材料.eguiのスタイル().spacing.interact_size,
        ))
    }

    pub(crate) fn 描画する(
        &self,
        ui: &mut egui::Ui,
        発行した応答: &mut Vec<M>,
    ) -> egui::Response {
        let mut 色 = self.現在の色;
        let 反応 = ui.color_edit_button_srgba(&mut 色);
        if 反応.changed() {
            発行した応答.push((self.新しい色から応答を作る)(色));
        }
        反応
    }
}

impl<M: 'static> 色選択型<M> {
    /// 応答型を別の型へ写す。ノードの `写す` から呼ばれる。
    pub(crate) fn 写す<N: 'static>(
        self, 応答を変換する: Rc<dyn Fn(M) -> N>
    ) -> 色選択型<N> {
        let 元の変更 = self.新しい色から応答を作る;
        色選択型 {
            現在の色: self.現在の色,
            新しい色から応答を作る: Box::new(move |色| {
                応答を変換する(元の変更(色))
            }),
        }
    }
}
