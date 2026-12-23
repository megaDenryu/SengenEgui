//! @purpose 色が変わったとき・操作を終えたとき・ドラッグを取りやめたときに色から応答を作る指定と、この描画の出来事から応答を発行する順。数の部品の応答と同じ形にする。

use std::rc::Rc;

use super::色の操作の終わりdef::{この描画の色の出来事Kind, まだ知らせていない色の変化};

type 色から応答を作る手続き<M> = Box<dyn Fn(egui::Color32) -> M>;

/// 色が変わったときの指定はいつもあり、ほかの2つは利用する側が指定したときだけある。
pub(super) struct 色の部品の応答<M> {
    色が変わった: 色から応答を作る手続き<M>,
    操作を終えた: Option<色から応答を作る手続き<M>>,
    取りやめた: Option<色から応答を作る手続き<M>>,
}

impl<M> 色の部品の応答<M> {
    pub(super) fn from色が変わったときの指定(
        色が変わった: 色から応答を作る手続き<M>,
    ) -> Self {
        Self {
            色が変わった,
            操作を終えた: None,
            取りやめた: None,
        }
    }

    pub(super) fn set操作を終えたとき(
        &mut self,
        作る: impl Fn(egui::Color32) -> M + 'static,
    ) {
        self.操作を終えた = Some(Box::new(作る));
    }

    pub(super) fn set取りやめたとき(
        &mut self,
        作る: impl Fn(egui::Color32) -> M + 'static,
    ) {
        self.取りやめた = Some(Box::new(作る));
    }

    pub(super) fn 取りやめを読むか(&self) -> bool {
        self.取りやめた.is_some()
    }

    /// @contract 色選択を描いた直後に、描画ごとに1回呼ぶ。同じ描画に色が変わった応答と操作を終えた応答が出るときは、変わった応答が先に並ぶ。
    pub(super) fn 発行する(
        &self,
        eguiの本体: &egui::Context,
        部品: egui::Id,
        画面の識別子: egui::Id,
        出来事: この描画の色の出来事Kind,
        発行した応答: &mut Vec<M>,
    ) {
        match 出来事 {
            この描画の色の出来事Kind::変化なし => {}
            この描画の色の出来事Kind::変えた { 後の色, .. } => {
                発行した応答.push((self.色が変わった)(後の色));
            }
            この描画の色の出来事Kind::打ち切った { 始める前の色 } => {
                if let Some(作る) = &self.取りやめた {
                    発行した応答.push(作る(始める前の色));
                }
            }
        }
        if let Some(作る) = &self.操作を終えた
            && let Some(色) = まだ知らせていない色の変化::take知らせる色(
                eguiの本体,
                部品,
                画面の識別子,
                出来事,
            )
        {
            発行した応答.push(作る(色));
        }
    }
}

impl<M: 'static> 色の部品の応答<M> {
    pub(super) fn 写す<N: 'static>(
        self,
        応答を変換する: Rc<dyn Fn(M) -> N>,
    ) -> 色の部品の応答<N> {
        let 写した指定 = |元: 色から応答を作る手続き<M>| -> 色から応答を作る手続き<N> {
            let 変換 = Rc::clone(&応答を変換する);
            Box::new(move |色| 変換(元(色)))
        };
        色の部品の応答 {
            色が変わった: 写した指定(self.色が変わった),
            操作を終えた: self.操作を終えた.map(&写した指定),
            取りやめた: self.取りやめた.map(&写した指定),
        }
    }
}
