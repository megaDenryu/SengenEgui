//! @contract モーダルの枠は、開いたときに枠を置く範囲の中央に置き、開いているあいだは上端を動かさずに下へ伸び縮みする。左右はいつも中央に置く。
//! @contract 下へ伸びて範囲の下端を超える分は上端を上げ、縮んでも下げない。範囲より高い枠は中央に置く。範囲が変わったときと、閉じて開き直したときは、中央から置き直す。
//! @external 一時記憶は全部のウインドウで共有され、描画の回の番号(`cumulative_pass_nr`)はウインドウごとに数える。鍵にウインドウを持たせ、値の回の番号が今の回でも1つ前の回でもなければ、閉じていたと読む。

use super::super::wrapping::{
    描き直しの要求の数, 置き直すので描き直しを求める
};
use super::枠の面def::モーダルの枠の面;

// @contract 開いているモーダルの控えとは、直近に描いた回の番号と、そのときの範囲と、大きさが落ち着いた回に決まった上端の組のことである。
#[derive(Clone, Copy)]
struct 開いているモーダルの控え {
    描いた回: u64,
    範囲: egui::Rect,
    上端: Option<f32>,
}

/// @contract モーダルの枠を置く回とは、描画の実行1回の中で、枠を置く位置を決めてから、描き終えた大きさを見て次の回へ持ち越す上端を決めるまでのことである。
#[must_use]
pub(super) struct モーダルの枠を置く回 {
    面: モーダルの枠の面,
    範囲: egui::Rect,
    開いてからの上端: Option<f32>,
    前の大きさ: Option<egui::Vec2>,
    描く前の要求の数: 描き直しの要求の数,
}

impl モーダルの枠を置く回 {
    pub(super) fn from面と範囲(
        eguiの本体: &egui::Context,
        面: モーダルの枠の面,
        範囲: egui::Rect,
    ) -> Self {
        let 回 = eguiの本体.cumulative_pass_nr();
        let 識別子 = Self::控えの識別子(eguiの本体, 面);
        let 開いてからの上端 = eguiの本体
            .data(|記憶| 記憶.get_temp::<開いているモーダルの控え>(識別子))
            .filter(|控え| 回.wrapping_sub(控え.描いた回) <= 1 && 控え.範囲 == 範囲)
            .and_then(|控え| 控え.上端);
        Self {
            面,
            範囲,
            開いてからの上端,
            前の大きさ: 面.read覚えた大きさ(eguiの本体),
            描く前の要求の数: 描き直しの要求の数::from今の回(eguiの本体),
        }
    }

    pub(super) fn to置くarea(&self) -> egui::Area {
        let 中央 = self.範囲.center();
        match self.calc合わせる上端() {
            Some(上端) => self
                .面
                .to位置を指定したarea(egui::Align2::CENTER_TOP, egui::pos2(中央.x, 上端)),
            None => self
                .面
                .to位置を指定したarea(egui::Align2::CENTER_CENTER, 中央),
        }
    }

    pub(super) fn 描き終える(self, eguiの本体: &egui::Context, 枠の矩形: egui::Rect) {
        // @external egui は、前の回の枠の大きさから位置を決め、大きさが変わっても描き直しを求めない。
        if self.面.read覚えた大きさ(eguiの本体) != self.前の大きさ {
            置き直すので描き直しを求める(eguiの本体);
        }
        // @contract 大きさが落ち着いていない回と、捨てられる回の矩形からは、上端を決めない。
        let 落ち着いたか =
            !self.描く前の要求の数.増えたか(eguiの本体) && !eguiの本体.will_discard();
        let 控え = 開いているモーダルの控え {
            描いた回: eguiの本体.cumulative_pass_nr(),
            範囲: self.範囲,
            上端: if 落ち着いたか {
                Some(枠の矩形.top())
            } else {
                self.開いてからの上端
            },
        };
        let 識別子 = Self::控えの識別子(eguiの本体, self.面);
        eguiの本体.data_mut(|記憶| 記憶.insert_temp(識別子, 控え));
    }

    // @contract 範囲より高い枠では、下限が中央に置くときの上端になり、中央に置くのと同じ位置になる。
    fn calc合わせる上端(&self) -> Option<f32> {
        self.開いてからの上端
            .zip(self.前の大きさ)
            .map(|(上端, 大きさ)| {
                let 下限 = self.範囲.top().min(self.範囲.center().y - 大きさ.y * 0.5);
                上端.min(self.範囲.bottom() - 大きさ.y).max(下限)
            })
    }

    fn 控えの識別子(
        eguiの本体: &egui::Context, 面: モーダルの枠の面
    ) -> egui::Id {
        egui::Id::new((
            "sengen_egui::開いているモーダルの控え",
            eguiの本体.viewport_id(),
            面.0,
        ))
    }
}
