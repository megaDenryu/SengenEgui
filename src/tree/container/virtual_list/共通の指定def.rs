//! 仮想列の共通の指定。行の高さが一定の仮想列(`仮想列型`)と、行の高さを測って覚える仮想列(`高さを覚える仮想列型`)が同じに持つ指定である。
//! 識別子・最大の高さ・末尾追従・見えている行を発する指定、スクロール領域の作り方、見えている行の応答、応答の型の写し方を、2種類で別々に書かないために、1か所に置く。

use std::ops::Range;
use std::rc::Rc;

use super::super::visible_rows::見えている行の範囲;
use crate::measure::論理画素;

type 見えている行から応答を作る手続き<M> = Box<dyn Fn(見えている行の範囲) -> M>;

/// 仮想列の共通の指定とは、仮想列の識別子と、最大の高さ・末尾追従・見えている行を発する指定の組のことである。
pub(super) struct 仮想列の共通の指定<M> {
    識別子: String,
    最大高さ指定: Option<論理画素>,
    末尾追従指定: bool,
    見えている行から応答を作る: Option<見えている行から応答を作る手続き<M>>,
}

impl<M> 仮想列の共通の指定<M> {
    pub(super) fn 新規(識別子: String) -> Self {
        Self {
            識別子,
            最大高さ指定: None,
            末尾追従指定: false,
            見えている行から応答を作る: None,
        }
    }

    pub(super) fn with最大高さ(mut self, 高さ: 論理画素) -> Self {
        self.最大高さ指定 = Some(高さ);
        self
    }

    pub(super) fn with末尾追従(mut self) -> Self {
        self.末尾追従指定 = true;
        self
    }

    pub(super) fn with見えている行を発する(
        mut self,
        範囲から応答を作る: impl Fn(見えている行の範囲) -> M + 'static,
    ) -> Self {
        self.見えている行から応答を作る = Some(Box::new(範囲から応答を作る));
        self
    }

    pub(super) fn 識別子(&self) -> &str {
        &self.識別子
    }

    pub(super) fn 最大高さ(&self) -> Option<論理画素> {
        self.最大高さ指定
    }

    /// 識別子・最大の高さ・末尾追従を反映した縦のスクロール領域。
    pub(super) fn スクロール領域(&self) -> egui::ScrollArea {
        let mut 領域 = egui::ScrollArea::vertical()
            .id_salt(self.識別子.clone())
            .auto_shrink(false)
            .stick_to_bottom(self.末尾追従指定);
        if let Some(高さ) = self.最大高さ指定 {
            領域 = 領域.max_height(高さ.eguiへ渡す値());
        }
        領域
    }
}

impl<M: Clone> 仮想列の共通の指定<M> {
    /// 組んだ行の区間(半開区間)から作った応答を、発する指定があるときだけ1回積む。行が1つも見えていないときは積まない。
    pub(super) fn 見えている行を積む(
        &self,
        組んだ行: Range<usize>,
        発行した応答: &mut Vec<M>,
    ) {
        let Some(作る) = &self.見えている行から応答を作る else {
            return;
        };
        if let Some(範囲) = 見えている行の範囲::組む行の区間から作る(組んだ行)
        {
            発行した応答.push(作る(範囲));
        }
    }
}

impl<M: 'static> 仮想列の共通の指定<M> {
    pub(super) fn 写す<N: 'static>(
        self,
        応答を変換する: Rc<dyn Fn(M) -> N>,
    ) -> 仮想列の共通の指定<N> {
        let 見えている行から応答を作る = self.見えている行から応答を作る.map(|元の作る| {
            let 手続き: 見えている行から応答を作る手続き<N> =
                Box::new(move |範囲| 応答を変換する(元の作る(範囲)));
            手続き
        });
        仮想列の共通の指定 {
            識別子: self.識別子,
            最大高さ指定: self.最大高さ指定,
            末尾追従指定: self.末尾追従指定,
            見えている行から応答を作る,
        }
    }
}
