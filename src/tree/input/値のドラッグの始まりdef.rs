//! @external egui は Escape でドラッグを打ち切り、放したときと同じ「ドラッグの終わり」を出すため、ボタンを放していないことで打ち切りを見分ける
//! （egui 0.32.3 の `interaction.rs` は、Escape を押した描画の始めにドラッグ中の部品を手放す）。

use super::色のドラッグdef::色のドラッグ;

/// 値のドラッグの始まりとは、ドラッグされた数の部品の、egui の識別子と始める前の値の組のことである。
#[derive(Clone, Copy)]
pub(super) struct 値のドラッグの始まり {
    部品: egui::Id,
    始める前の値: f64,
}

impl 値のドラッグの始まり {
    fn 記憶の識別子() -> egui::Id {
        egui::Id::new("SengenEgui の値のドラッグの始まり")
    }

    /// この描画で `反応` の部品のドラッグが始まったなら、描く前の値と一緒に覚える。ドラッグは同時に1つだけなので、覚えるのも1つである。
    /// 部品の識別子は `反応.id` でなく egui が答える識別子を使う。つまみの反応の識別子は、数値の欄をドラッグしてもつまみの軌道のものだからである。
    pub(super) fn 始まっていれば覚える(
        eguiの本体: &egui::Context,
        反応: &egui::Response,
        始める前の値: f64,
    ) {
        if 反応.drag_started()
            && let Some(部品) = eguiの本体.dragged_id()
        {
            let 始まり = Self {
                部品, 始める前の値
            };
            eguiの本体.data_mut(|記憶域| 記憶域.insert_temp(Self::記憶の識別子(), 始まり));
        }
    }

    /// この描画で打ち切られた（ボタンを放さずに終わった）ドラッグの始まり。無ければ None である。
    pub(super) fn find打ち切られた(eguiの本体: &egui::Context) -> Option<Self> {
        let 始まり = eguiの本体.data(|記憶域| 記憶域.get_temp::<Self>(Self::記憶の識別子()))?;
        let 打ち切られた = eguiの本体.drag_stopped_id() == Some(始まり.部品)
            && !eguiの本体.input(|入力| 入力.pointer.any_released());
        打ち切られた.then_some(始まり)
    }

    pub(super) fn 始める前の値(self) -> f64 {
        self.始める前の値
    }
}

/// `ドラッグを取りやめたら発する` を指定した数値入力・スライダー・色選択のドラッグが、この描画で打ち切られた（Escape を押した）か。
/// 利用する側は、同じ Escape を画面のほかの操作に使わないために読む。この描画でまだ部品を描いていなくても読める。
pub fn 値のドラッグがこの描画で取りやめられたか(
    eguiの本体: &egui::Context,
) -> bool {
    値のドラッグの始まり::find打ち切られた(eguiの本体).is_some()
        || 色のドラッグ::この描画で取りやめられたか(eguiの本体)
}
