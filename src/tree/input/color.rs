//! @purpose 押すと色の編集画面が開き、色が変わるたびに応答を発行する色選択。ドラッグの打ち切りを知らせる指定は、数の部品と同じ形にする。

use std::rc::Rc;

use super::色のドラッグdef::{色のドラッグ, 色選択の読み方};
use crate::measure::{大きさの見積もり, 縦横の論理画素, 置ける範囲};
use crate::tree::大きさを見積もる材料;

/// 色選択型とは、色を編集する部品の記述のことである。
pub struct 色選択型<M> {
    現在の色: egui::Color32,
    新しい色から応答を作る: Box<dyn Fn(egui::Color32) -> M>,
    取りやめた: Option<Box<dyn Fn(egui::Color32) -> M>>,
}

impl<M> 色選択型<M> {
    pub(crate) fn 新規(
        現在の色: egui::Color32,
        新しい色から応答を作る: Box<dyn Fn(egui::Color32) -> M>,
    ) -> Self {
        Self {
            現在の色,
            新しい色から応答を作る,
            取りやめた: None,
        }
    }

    /// 色の面・色相と不透明度のスライダー・数の欄のドラッグを Escape で打ち切ったとき（取りやめたとき）に、ドラッグを始める前の色から作った応答を発する。
    /// 取りやめた描画と、取りやめた押しを放すまでは、色が変わった応答を発しない。取りやめた描画の Escape は入力から消すので、色の編集画面は開いたままで、次の Escape で閉じる。
    /// 押してから色が変わる前の Escape は、取りやめるものが無いので、色の編集画面を閉じる。
    /// この指定が無い色選択は、打ち切ったドラッグの色がそのまま残り、同じ Escape で色の編集画面が閉じる。
    pub fn ドラッグを取りやめたら発する(
        mut self,
        始める前の色から応答を作る: impl Fn(egui::Color32) -> M + 'static,
    ) -> Self {
        self.取りやめた = Some(Box::new(始める前の色から応答を作る));
        self
    }

    /// @external egui の `color_edit_button_srgba` は、押せる部品の標準の大きさ(`interact_size`)のボタンを置く。色を編集する画面は押したときに開く浮かぶ物なので、見積もりに入れない。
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
        match &self.取りやめた {
            Some(取りやめた) => {
                self.取りやめを読んで描画する(ui, 取りやめた, 発行した応答)
            }
            None => {
                let mut 色 = self.現在の色;
                let 反応 = ui.color_edit_button_srgba(&mut 色);
                if 反応.changed() {
                    発行した応答.push((self.新しい色から応答を作る)(色));
                }
                反応
            }
        }
    }

    fn 取りやめを読んで描画する(
        &self,
        ui: &mut egui::Ui,
        取りやめた: &dyn Fn(egui::Color32) -> M,
        発行した応答: &mut Vec<M>,
    ) -> egui::Response {
        let 部品 = ui.auto_id_with("SengenEgui の色選択");
        let 読み方 = 色のドラッグ::take読み方(ui.ctx(), 部品);
        let 見せる色 = match 読み方 {
            色選択の読み方::取りやめる { 始める前の色 } => 始める前の色,
            色選択の読み方::変化を読む | 色選択の読み方::変化を読まない => {
                self.現在の色
            }
        };
        let mut 色 = 見せる色;
        let 反応 = ui.color_edit_button_srgba(&mut 色);
        match 読み方 {
            色選択の読み方::取りやめる { 始める前の色 } => {
                発行した応答.push(取りやめた(始める前の色))
            }
            色選択の読み方::変化を読む if 反応.changed() => {
                if 色 != self.現在の色 {
                    色のドラッグ::色が変わったら覚える(
                        ui.ctx(),
                        部品,
                        self.現在の色,
                    );
                }
                発行した応答.push((self.新しい色から応答を作る)(色));
            }
            色選択の読み方::変化を読む | 色選択の読み方::変化を読まない =>
                {}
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
        let 変換 = Rc::clone(&応答を変換する);
        色選択型 {
            現在の色: self.現在の色,
            新しい色から応答を作る: Box::new(move |色| {
                応答を変換する(元の変更(色))
            }),
            取りやめた: self.取りやめた.map(
                |元の取りやめ| -> Box<dyn Fn(egui::Color32) -> N> {
                    Box::new(move |色| 変換(元の取りやめ(色)))
                },
            ),
        }
    }
}
