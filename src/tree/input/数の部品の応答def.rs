//! 数値入力とスライダーが共通で持つ、値の変化と操作の終わりから発行する応答を作る指定。

use super::値のドラッグの始まりdef::値のドラッグの始まり;
use super::直接入力の経過def::直接入力の経過;

type 値から応答を作る手続き<M, 数> = Box<dyn Fn(数) -> M>;

/// 数の部品の応答とは、値が変わったとき・操作を終えたとき・ドラッグを取りやめたときに、値から応答を作る指定の組のことである。
/// 値が変わったときの指定はいつもあり、ほかの2つは利用する側が指定したときだけある。
pub(super) struct 数の部品の応答<M, 数> {
    値が変わった: 値から応答を作る手続き<M, 数>,
    操作を終えた: Option<値から応答を作る手続き<M, 数>>,
    取りやめた: Option<値から応答を作る手続き<M, 数>>,
}

impl<M, 数: egui::emath::Numeric> 数の部品の応答<M, 数> {
    pub(super) fn from値が変わったときの指定(
        値が変わった: 値から応答を作る手続き<M, 数>,
    ) -> Self {
        Self {
            値が変わった,
            操作を終えた: None,
            取りやめた: None,
        }
    }

    pub(super) fn set操作を終えたとき(&mut self, 作る: impl Fn(数) -> M + 'static) {
        self.操作を終えた = Some(Box::new(作る));
    }

    pub(super) fn set取りやめたとき(&mut self, 作る: impl Fn(数) -> M + 'static) {
        self.取りやめた = Some(Box::new(作る));
    }

    /// 直接入力の打鍵のたびでなく、確定したときだけ値を変えるか。
    pub(super) fn 確定したときだけ値を変えるか(&self) -> bool {
        self.操作を終えた.is_some()
    }

    /// 部品を描いた後の反応と、描く前の値と後の値から、この描画で発行する応答の列を作る。
    /// 取りやめの指定があって、ドラッグが打ち切られた描画では、取りやめの応答（始める前の値から作る）だけを返す。
    /// 数の欄へ打たずに離れた描画では、egui が丸めた字を読み直して値を変えていても、何も返さない。
    pub(super) fn calc発行する応答(
        &self,
        eguiの本体: &egui::Context,
        反応: &egui::Response,
        描く前の値: 数,
        値: 数,
    ) -> Vec<M> {
        if 直接入力の経過::打たずに離れたか(eguiの本体, 反応) {
            return Vec::new();
        }
        if let Some(作る) = &self.取りやめた {
            値のドラッグの始まり::始まっていれば覚える(
                eguiの本体,
                反応,
                描く前の値.to_f64(),
            );
            if 反応.drag_stopped()
                && let Some(始まり) =
                    値のドラッグの始まり::find打ち切られた(eguiの本体)
            {
                return vec![作る(数::from_f64(始まり.始める前の値()))];
            }
        }
        // 直接入力の編集中は、値が変わらなくても文字の変更で egui が変更の印を付けるため、値そのものも比べる。
        let 値が変わった = 反応.changed() && 値 != 描く前の値;
        let mut 応答: Vec<M> = 値が変わった
            .then(|| (self.値が変わった)(値))
            .into_iter()
            .collect();
        if let Some(作る) = &self.操作を終えた
            && (反応.drag_stopped() || (値が変わった && !反応.dragged()))
        {
            応答.push(作る(値));
        }
        応答
    }
}
