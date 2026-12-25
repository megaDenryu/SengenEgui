//! @contract 子の描いた矩形の中のどこを右クリックしても開き、子の中の部品の上でも開く。内側に別の右クリックメニューがあれば、内側だけが開く。
//! @contract 右クリックの判定の面を子の上に重ねない。重ねると子のボタンの左クリックを横取りする。
//! @contract メニューの中の部品が応答を発行した描画で、メニューを閉じる。
//! @contract メニューは、右クリックした位置の近くに、子の矩形を避けて、浮かぶ物を置ける領域の中へ置く。
//! @external 置き場所は前の描画で測ったメニューの大きさから決め直す。egui が最初の1回を大きさを測るための見えない描画にするため、大きさの見積もりは使わない。

#[path = "context_menu/受けた右クリックの数def.rs"]
mod 受けた右クリックの数def;
#[path = "context_menu/開閉の合図def.rs"]
mod 開閉の合図def;

use std::rc::Rc;

use crate::measure::{大きさの見積もり, 置ける範囲};
use crate::tree::container::浮かぶ物を置ける領域;
use crate::tree::大きさを見積もる材料;
use crate::tree::{ノード, 子を順に描画する};
use 受けた右クリックの数def::受けた右クリックの数;
use 開閉の合図def::メニューの開閉の合図;

/// @contract 子と、子の右クリックで開くメニューの子一覧の組。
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
    /// @contract 使った範囲に矩形を数えるかを、子に合わせるのに使う。
    pub(super) fn 子(&self) -> &ノード<M> {
        &self.子
    }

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
        let 子を描く前の数 = 受けた右クリックの数::from一時記憶(ui.ctx());
        let 領域 = ui.scope_builder(egui::UiBuilder::new().sense(egui::Sense::click()), |内側| {
            self.子.描画する(内側, 発行した応答)
        });
        let 合わせた反応 = 領域.response.union(領域.inner);
        let 内側が受けたか = 受けた右クリックの数::from一時記憶(ui.ctx()) != 子を描く前の数;
        let 合図 = メニューの開閉の合図::判定する(ui, &合わせた反応, 内側が受けたか);
        if let メニューの開閉の合図::開く(_) = 合図 {
            受けた右クリックの数::一件を数える(ui.ctx());
        }
        egui::Popup::menu(&合わせた反応)
            .open_memory(合図.to開閉の命令())
            .anchor(メニューを置く矩形を決める(ui.ctx(), &合わせた反応, 合図).min)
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

// @contract 開いた位置は、開いた描画で一時記憶へ置いて覚える。
fn メニューを置く矩形を決める(
    eguiの本体: &egui::Context,
    子の反応: &egui::Response,
    合図: メニューの開閉の合図,
) -> egui::Rect {
    let ポップアップの識別子 = egui::Popup::default_response_id(子の反応);
    if let メニューの開閉の合図::開く(位置) = 合図 {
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
