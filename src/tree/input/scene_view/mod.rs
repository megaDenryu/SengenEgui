//! シーンビューの欄。使える領域の全体を占め、中を塗らずに空けておく部品である。
//! 利用する側のエンジンは、UI を描く前に、この欄の矩形へ3Dの絵を直接描く。UI が欄を塗らないため、エンジンの絵が見える。
//! 欄は描画のたびに1回、置かれた矩形と入力の行き先（シーンビューの欄の様子）から作った応答を発する。
//!
//! 注意: 欄は塗らないが、欄を置いた容器（パネル等）が地の色を塗ると絵を覆う。欄を置く容器は背景色を透明にする。
//! 注意: 欄は使える領域の全体を占めるため、同じ並びの中で欄より後に置いた子は見えない。欄は区画の最後の子として置く。
//! 注意: 欄は、矩形の4辺から egui が区画の縁を掴める幅（`resize_grab_radius_side`）だけ内側で入力を受ける。
//! egui は重なった部品のうち後に置いたものへ押下を渡すため、欄が縁まで入力を受けると、隣のパネルの縁のドラッグを欄が奪う。

mod state;

pub use state::{
    シーンビューの欄とポインタの関係, シーンビューの欄の様子
};

use std::rc::Rc;

use super::範囲いっぱいの見積もり::範囲いっぱいの大きさを見積もる;
use crate::measure::{大きさの見積もり, 置ける範囲, 論理画素の矩形};
use crate::tree::大きさを見積もる材料;
use crate::tree::操作の途中を分ける鍵def::操作の途中を分ける鍵;

type 様子から応答を作る手続き<M> = Box<dyn Fn(シーンビューの欄の様子) -> M>;

/// シーンビューの欄型とは、エンジンが絵を描く欄の識別子と、欄の様子から応答を作る関数の記述のことである。
pub struct シーンビューの欄型<M> {
    識別子: String,
    様子から応答を作る: 様子から応答を作る手続き<M>,
}

impl<M> シーンビューの欄型<M> {
    pub(crate) fn 新規(
        識別子: String, 様子から応答を作る: 様子から応答を作る手続き<M>
    ) -> Self {
        Self {
            識別子,
            様子から応答を作る,
        }
    }

    /// 欄の大きさを、描く前に見積もる。欄は使える領域の全体を占める部品なので、置ける範囲の上限の長さを返す。上限無しなら最小の大きさを返す。
    pub(crate) fn 大きさを見積もる(
        &self,
        _材料: &大きさを見積もる材料,
        範囲: 置ける範囲,
    ) -> 大きさの見積もり {
        範囲いっぱいの大きさを見積もる(範囲)
    }
}

impl<M: Clone> シーンビューの欄型<M> {
    pub(crate) fn 描画する(
        &self,
        ui: &mut egui::Ui,
        発行した応答: &mut Vec<M>,
    ) -> egui::Response {
        let 矩形 = ui.available_rect_before_wrap();
        let 識別 = 操作の途中を分ける鍵::識別子へ混ぜる(
            ui.ctx(),
            egui::Id::new(&self.識別子),
        );
        let 縁を掴める幅 = ui.style().interaction.resize_grab_radius_side;
        let 入力を受ける矩形 = 矩形.shrink(縁を掴める幅);
        let 反応 = ui.interact(入力を受ける矩形, 識別, egui::Sense::click_and_drag());
        ui.advance_cursor_after_rect(矩形);
        Self::キーの入力の行き先を決める(ui, &反応);
        let 様子 = シーンビューの欄の様子::eguiの反応から読む(
            論理画素の矩形::eguiの矩形から作る(矩形),
            &反応,
        );
        発行した応答.push((self.様子から応答を作る)(様子));
        反応
    }

    // 欄の上で押したら欄がキーを受け取り始める。欄の外を押したときは egui がフォーカスを外す。受け取っている間は、
    // 矢印キーを egui のフォーカスの移動に使わせずに欄へ残す（カメラの操作に矢印キーを使えるようにするため）。
    // Tab と Escape は egui に任せるため、Tab で次の部品へ移り、Escape で受け取るのをやめる。
    fn キーの入力の行き先を決める(ui: &egui::Ui, 反応: &egui::Response) {
        if 反応.is_pointer_button_down_on() {
            反応.request_focus();
        }
        if 反応.has_focus() {
            let 矢印キーを欄へ残す = egui::EventFilter {
                horizontal_arrows: true,
                vertical_arrows: true,
                ..Default::default()
            };
            ui.memory_mut(|記憶| 記憶.set_focus_lock_filter(反応.id, 矢印キーを欄へ残す));
        }
    }
}

impl<M: 'static> シーンビューの欄型<M> {
    pub(crate) fn 写す<N: 'static>(
        self,
        応答を変換する: Rc<dyn Fn(M) -> N>,
    ) -> シーンビューの欄型<N> {
        let 元の作る = self.様子から応答を作る;
        シーンビューの欄型 {
            識別子: self.識別子,
            様子から応答を作る: Box::new(move |様子| {
                応答を変換する(元の作る(様子))
            }),
        }
    }
}
