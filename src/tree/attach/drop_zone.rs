//! 落とし先。子を枠で囲み、ドラッグ元から運ばれた値が枠の上で放されたら応答を発行する。
//! 受け取れる値の型はノードへ変換する時点で閉包へ閉じ込める。運ばれているものが受け取れる型なら
//! 枠を強調し、受け取れない型なら枠を淡くする（egui の `dnd_drop_zone` と同じ見た目）。
//! 指定すれば、受け取れる型が運ばれている間だけ枠を描き、内余白を小さくできる（行と行の間の差し込み位置に使う）。
//! 運ばれている値の様子から枠を決める部分は `drop_zone_look` にある。

use std::any::Any;
use std::rc::Rc;

use crate::measure::上下左右の余白;
use crate::measure::{大きさの見積もり, 置ける範囲};
use crate::tree::ノード;
use crate::tree::大きさを見積もる材料;

use super::drop_zone_look::{落とし先の枠の描き方, 運ばれている様子};

type 落とされた値から応答を作る手続き<M> = Box<dyn Fn(&egui::Response) -> Option<M>>;

/// 落とし先型とは、子と、落とされた値から応答を作る手続きの組の記述のことである。
pub struct 落とし先型<M> {
    子: ノード<M>,
    受け取れる型が運ばれているか: Rc<dyn Fn(&egui::Context) -> bool>,
    落とされた値から応答を作る: 落とされた値から応答を作る手続き<M>,
    枠の描き方: 落とし先の枠の描き方,
    内余白指定: Option<上下左右の余白>,
}

impl<M> 落とし先型<M> {
    pub(crate) fn 新規<運ぶ値: Clone + Any + Send + Sync>(
        子: ノード<M>,
        落とされた値から応答を作る: impl Fn(運ぶ値) -> M + 'static,
    ) -> Self {
        Self {
            子,
            受け取れる型が運ばれているか: Rc::new(|eguiの本体| {
                egui::DragAndDrop::has_payload_of_type::<運ぶ値>(eguiの本体)
            }),
            // 運ばれている値の型を先に見る。egui の `dnd_release_payload` は値を取り出してから型を比べるので、
            // 型の合わない落とし先がポインタを含んでいると、ほかの落とし先が受け取るはずの値を捨ててしまう。
            落とされた値から応答を作る: Box::new(move |反応| {
                if !egui::DragAndDrop::has_payload_of_type::<運ぶ値>(&反応.ctx) {
                    return None;
                }
                反応
                    .dnd_release_payload::<運ぶ値>()
                    .map(|値| 落とされた値から応答を作る((*値).clone()))
            }),
            枠の描き方: 落とし先の枠の描き方::常に描く,
            内余白指定: None,
        }
    }

    /// 受け取れる型の値が運ばれている間だけ地と枠を描き、それ以外のとき（何も運ばれていないとき、受け取れない型が運ばれているとき）は
    /// 子だけを描く。受け取れる型の値が運ばれていて、ポインタが枠を指しているときの強調は、この指定をしない落とし先と同じである。
    /// 余白は運ばれていないときも空けるので、ドラッグの開始と終了で配置は動かない。
    pub fn with運ばれている間だけ枠を描く(mut self) -> Self {
        self.枠の描き方 = 落とし先の枠の描き方::運ばれている間だけ描く;
        self
    }

    /// 枠の内側の余白を指定する。指定しなければ egui のメニューの余白（`menu_margin`）である。
    /// 行と行の間に置く低い差し込み位置のように、落とし先を小さくするときに使う。
    pub fn with内余白(mut self, 余白: 上下左右の余白) -> Self {
        self.内余白指定 = Some(余白);
        self
    }
}

impl<M> 落とし先型<M> {
    /// 包んでいる子のノード。使った範囲に矩形を数えるかを、子に合わせるのに使う。
    pub(super) fn 子(&self) -> &ノード<M> {
        &self.子
    }

    // 大きさの見積もり。描くときに足す枠の内余白(指定が無ければメニューの既定の内余白)を、子の見積もりへ足す。
    pub(crate) fn 大きさを見積もる(
        &self,
        材料: &大きさを見積もる材料,
        範囲: 置ける範囲,
    ) -> 大きさの見積もり {
        let 余白 = self.内余白指定.unwrap_or_else(|| 材料.メニューの内余白());
        self.子
            .大きさを見積もる(材料, 範囲.内余白を除く(余白))
            .内余白を足す(余白)
    }
}

impl<M: Clone> 落とし先型<M> {
    pub(crate) fn 描画する(
        &self,
        ui: &mut egui::Ui,
        発行した応答: &mut Vec<M>,
    ) -> egui::Response {
        let 受け取れる型か = (self.受け取れる型が運ばれているか)(ui.ctx());
        let 様子 = 運ばれている様子::調べる(ui.ctx(), 受け取れる型か);
        let 余白 = self
            .内余白指定
            .map_or(ui.spacing().menu_margin, |指定| 指定.eguiへ渡す値());
        let mut 枠 = egui::Frame::new().inner_margin(余白).begin(ui);
        self.子.描画する(&mut 枠.content_ui, 発行した応答);
        let 反応 = 枠.allocate_space(ui);
        if 様子.枠を描くか(self.枠の描き方) {
            (枠.frame.fill, 枠.frame.stroke) =
                様子.枠の塗りと線(反応.contains_pointer(), ui.visuals());
            枠.paint(ui);
        }
        if let Some(応答) = (self.落とされた値から応答を作る)(&反応) {
            発行した応答.push(応答);
        }
        反応
    }
}

impl<M: 'static> 落とし先型<M> {
    pub(crate) fn 写す<N: 'static>(
        self,
        応答を変換する: Rc<dyn Fn(M) -> N>,
    ) -> 落とし先型<N> {
        let 元の作る = self.落とされた値から応答を作る;
        let 変換 = Rc::clone(&応答を変換する);
        落とし先型 {
            子: self.子.rcで写す(応答を変換する),
            受け取れる型が運ばれているか: self.受け取れる型が運ばれているか,
            落とされた値から応答を作る: Box::new(move |反応| {
                元の作る(反応).map(&*変換)
            }),
            枠の描き方: self.枠の描き方,
            内余白指定: self.内余白指定,
        }
    }
}
