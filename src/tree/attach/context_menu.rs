//! 右クリックメニュー。子を右クリックすると子一覧を吹き出しで開く。
//!
//! 注意: 右クリックの判定を子の上に重ねると、子のボタン等の左クリックを横取りする。
//! そのため判定は子を包む Ui 自身に持たせる（`UiBuilder::sense`。Ui の判定は中の部品より
//! 後ろに置かれ、部品が受け取らなかった押下だけを拾う）。子が自分で押下を受け取る部品
//! （ボタン等）のときは子自身の反応の右クリックも拾えるよう、2つの反応を合わせて判定する。
//! メニューの中の部品が応答を発行したら、そのフレームでメニューを閉じる。
//! メニューは、右クリックしたポインタの位置の近くに、子の矩形を避けて、浮かぶ物を置ける領域の中へ置く。
//! 置き場所は、メニューを開いている間、前の描画で測ったメニューの大きさから毎回決め直す(開いた位置は覚える)。
//! メニューの大きさに見積もりを使わないのは、egui が最初の1回を測るための見えない描画にする都合である。

use std::rc::Rc;

use crate::measure::{大きさの見積もり, 置ける範囲};
use crate::tree::container::浮かぶ物を置ける領域;
use crate::tree::大きさを見積もる材料;
use crate::tree::{ノード, 子を順に描画する};

/// 右クリックメニュー型とは、子と、右クリックで開くメニューの子一覧の組の記述のことである。
pub struct 右クリックメニュー型<M> {
    子: ノード<M>,
    メニューの子一覧: Vec<ノード<M>>,
}

impl<M> 右クリックメニュー型<M> {
    pub(crate) fn 新規(子: ノード<M>, メニューの子一覧: Vec<ノード<M>>) -> Self {
        Self {
            子,
            メニューの子一覧,
        }
    }
}

impl<M> 右クリックメニュー型<M> {
    /// 包んでいる子のノード。使った範囲に矩形を数えるかを、子に合わせるのに使う。
    pub(super) fn 子(&self) -> &ノード<M> {
        &self.子
    }

    // 大きさの見積もり。この付け足しは子の大きさを変えないので、子の見積もりをそのまま返す。
    pub(crate) fn 大きさを見積もる(
        &self,
        材料: &大きさを見積もる材料,
        範囲: 置ける範囲,
    ) -> 大きさの見積もり {
        self.子.大きさを見積もる(材料, 範囲)
    }
}

impl<M: Clone> 右クリックメニュー型<M> {
    pub(crate) fn 描画する(
        &self,
        ui: &mut egui::Ui,
        発行した応答: &mut Vec<M>,
    ) -> egui::Response {
        let 領域 = ui.scope_builder(egui::UiBuilder::new().sense(egui::Sense::click()), |内側| {
            self.子.描画する(内側, 発行した応答)
        });
        let 合わせた反応 = 領域.response.union(領域.inner);
        egui::Popup::context_menu(&合わせた反応)
            .anchor(メニューを置く矩形を決める(ui.ctx(), &合わせた反応).min)
            .align(egui::RectAlign::BOTTOM_START)
            .align_alternatives(&[])
            .gap(0.0)
            .show(|内側| {
                let 開く前の件数 = 発行した応答.len();
                子を順に描画する(&self.メニューの子一覧, 内側, 発行した応答);
                if 発行した応答.len() > 開く前の件数 {
                    内側.close();
                }
            });
        合わせた反応
    }
}

// メニューを置く矩形を決める。開いた位置は、右クリックしたフレームのポインタの位置を一時記憶へ置いて覚える。
// メニューの大きさは、前の描画で測った大きさである(最初の描画は、egui が大きさを測るだけで見えない)。
fn メニューを置く矩形を決める(
    eguiの本体: &egui::Context,
    子の反応: &egui::Response,
) -> egui::Rect {
    let ポップアップの識別子 = egui::Popup::default_response_id(子の反応);
    if let Some(位置) = 子の反応
        .interact_pointer_pos()
        .filter(|_| 子の反応.secondary_clicked())
    {
        eguiの本体.data_mut(|記憶域| 記憶域.insert_temp(ポップアップの識別子, 位置));
    }
    let 開いた位置 = eguiの本体
        .data(|記憶域| 記憶域.get_temp::<egui::Pos2>(ポップアップの識別子))
        .unwrap_or(子の反応.rect.left_top());
    let 大きさ = eguiの本体
        .memory(|記憶| 記憶.area_rect(ポップアップの識別子))
        .map_or(egui::Vec2::ZERO, |矩形| 矩形.size());
    浮かぶ物を置ける領域::from残りの範囲(eguiの本体).calc点の近くに置く矩形(
        開いた位置,
        大きさ,
        Some(子の反応.rect),
    )
}

impl<M: 'static> 右クリックメニュー型<M> {
    pub(crate) fn 写す<N: 'static>(
        self,
        応答を変換する: Rc<dyn Fn(M) -> N>,
    ) -> 右クリックメニュー型<N> {
        右クリックメニュー型 {
            子: self.子.rcで写す(Rc::clone(&応答を変換する)),
            メニューの子一覧: crate::tree::map::子一覧を写す(
                self.メニューの子一覧,
                &応答を変換する,
            ),
        }
    }
}
