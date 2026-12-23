//! 仮想化された縦のリスト。画面に見えている行だけを組んで描画するため、
//! 大量の行でも毎フレームの構築コストが表示行数に比例するだけで済む。
//! 行の高さは一定である前提を置く（egui の行位置計算がその前提を要求する）。行の高さが行ごとに違うときは、行の高さを測って覚える仮想列（`高さを覚える仮想列型`）を使う。
//! 見えている行の範囲を知りたい利用する側には、描画のたびに1回だけ範囲を応答として発する（`.見えている行を発する()`）。
//! 行を組む閉包の呼び出しから範囲を推し量らせないのは、画面が状態を書き換える経路を作らせないためである。

use std::rc::Rc;

use super::visible_rows::見えている行の範囲;
use crate::measure::{大きさの見積もり, 置ける範囲, 論理画素};
use crate::tree::{ノード, 大きさを見積もる材料};

#[path = "virtual_list/仮想列の見積もり.rs"]
mod 仮想列の見積もり;
#[path = "virtual_list/共通の指定def.rs"]
mod 共通の指定def;
#[path = "virtual_list/見せる項目の求めdef.rs"]
mod 見せる項目の求めdef;
#[path = "virtual_list/高さの記憶def.rs"]
mod 高さの記憶def;
#[path = "virtual_list/高さを覚える仮想列def.rs"]
mod 高さを覚える仮想列def;
#[path = "virtual_list/高さを覚える仮想列の描画.rs"]
mod 高さを覚える仮想列の描画;

pub use 高さを覚える仮想列def::高さを覚える仮想列型;

use 共通の指定def::仮想列の共通の指定;

/// 仮想列型とは、見えている行だけを行番号から組んで描画する縦のリストの記述のことである。
pub struct 仮想列型<M> {
    共通: 仮想列の共通の指定<M>,
    行高さ: 論理画素,
    行数: usize,
    行を組む: Box<dyn Fn(usize) -> ノード<M>>,
}

impl<M> 仮想列型<M> {
    pub(crate) fn 新規(
        識別子: String,
        行高さ: 論理画素,
        行数: usize,
        行を組む: Box<dyn Fn(usize) -> ノード<M>>,
    ) -> Self {
        Self {
            共通: 仮想列の共通の指定::新規(識別子),
            行高さ,
            行数,
            行を組む,
        }
    }

    /// 領域の高さの上限を指定する。
    pub fn 最大高さ(mut self, 高さ: 論理画素) -> Self {
        self.共通 = self.共通.with最大高さ(高さ);
        self
    }

    /// 末尾追従を有効にする。記録表示のように末尾へ追記される内容に使う。
    pub fn 末尾追従(mut self) -> Self {
        self.共通 = self.共通.with末尾追従();
        self
    }

    /// 描画のたびに、組んだ行の範囲から作った応答を1回だけ発する。行が1つも見えていないフレームでは発しない。
    pub fn 見えている行を発する(
        mut self,
        範囲から応答を作る: impl Fn(見えている行の範囲) -> M + 'static,
    ) -> Self {
        self.共通 = self.共通.with見えている行を発する(範囲から応答を作る);
        self
    }

    pub(crate) fn 大きさを見積もる(
        &self,
        材料: &大きさを見積もる材料,
        範囲: 置ける範囲,
    ) -> 大きさの見積もり {
        self.共通.大きさを見積もる(材料, 範囲)
    }
}

impl<M: Clone> 仮想列型<M> {
    pub(crate) fn 描画する(
        &self,
        ui: &mut egui::Ui,
        発行した応答: &mut Vec<M>,
    ) -> egui::Response {
        ui.scope(|内側| {
            self.共通.スクロール領域().show_rows(
                内側,
                self.行高さ.eguiへ渡す値(),
                self.行数,
                |内側, 範囲| {
                    for 行番号 in 範囲.clone() {
                        (self.行を組む)(行番号).描画する(内側, 発行した応答);
                    }
                    self.共通.見えている行を積む(範囲, 発行した応答);
                },
            );
        })
        .response
    }
}

impl<M: 'static> 仮想列型<M> {
    pub(crate) fn 写す<N: 'static>(
        self, 応答を変換する: Rc<dyn Fn(M) -> N>
    ) -> 仮想列型<N> {
        let 共通 = self.共通.写す(Rc::clone(&応答を変換する));
        let 元の行を組む = self.行を組む;
        仮想列型 {
            共通,
            行高さ: self.行高さ,
            行数: self.行数,
            行を組む: Box::new(move |行番号| {
                元の行を組む(行番号).rcで写す(Rc::clone(&応答を変換する))
            }),
        }
    }
}
