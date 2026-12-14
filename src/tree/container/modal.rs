//! モーダル。画面全体を薄く覆い、その上に子を置く。開閉はアプリ状態で制御する。
//! 覆いの外側を押す・Escape を押す等で閉じようとしたときは、閉じたら の応答を発行する
//! （egui 自身は閉じない。利用側が応答を状態へ適用して次のフレームで閉じる）。
//! モーダルの本体は、浮かぶ物を置ける領域の中央に置く。覆いは画面の全体を覆う。
//! `画面に収める` を指定すると、中身の幅を浮かぶ物を置ける領域の幅に抑え、領域の高さに収まらない中身を縦にスクロールさせる。

use std::rc::Rc;

use super::浮かぶ物の置き場::浮かぶ物を置ける領域;
use crate::layer::重なりの層;
use crate::measure::論理画素;
use crate::tree::{ノード, 子を順に描画する};
use crate::部品の描き手の差し替え::ダイアログの描き手;

/// モーダル型とは、画面を覆って操作を独占する区画の記述のことである。
pub struct モーダル型<M> {
    識別子: String,
    開いている: bool,
    閉じたら指定: Option<M>,
    画面の端との間: Option<論理画素>,
    子一覧: Vec<ノード<M>>,
}

impl<M> モーダル型<M> {
    pub(crate) fn 新規(
        識別子: String, 開いている: bool, 子一覧: Vec<ノード<M>>
    ) -> Self {
        Self {
            識別子,
            開いている,
            閉じたら指定: None,
            画面の端との間: None,
            子一覧,
        }
    }

    /// 外側を押す・Escape で閉じようとしたときに発行する応答を設定する。
    pub fn 閉じたら(mut self, 応答: M) -> Self {
        self.閉じたら指定 = Some(応答);
        self
    }

    /// モーダルの枠を、浮かぶ物を置ける領域の4辺から指定の間隔を空けた範囲に収める。中身の幅はその範囲の幅を上限にし(文字は折り返す)、
    /// 中身の高さがその範囲の高さを超えるときは、中身を縦にスクロールさせる。行の多い設定の画面を小さなウインドウで開くときに使う。
    pub fn 画面に収める(mut self, 画面の端との間: 論理画素) -> Self {
        self.画面の端との間 = Some(画面の端との間);
        self
    }
}

impl<M: Clone> モーダル型<M> {
    /// モーダルを描く。部品の描き手が当たっていれば、枠の塗りと線と影を消して中身を描き、描き手の図形を枠の全体の矩形へ入れる。
    /// 描き手の図形は、覆いより上で、中身より下に描かれる。
    pub(crate) fn 描画する(
        &self,
        ui: &mut egui::Ui,
        発行した応答: &mut Vec<M>,
    ) -> egui::Response {
        if !self.開いている {
            return ui.response();
        }
        let ダイアログ =
            ダイアログの描き手::読む(ui, egui::Frame::popup(&ui.ctx().style()));
        let 識別子 = egui::Id::new(&self.識別子);
        let 領域 = 浮かぶ物を置ける領域::残りの範囲から取る(ui.ctx());
        let モーダル = ダイアログ.モーダルへ当てる(
            egui::Modal::new(識別子).area(領域の中央に置く面(識別子, 領域.中央())),
        );
        let 結果 = モーダル.show(ui.ctx(), |内側| {
            let 場所 = ダイアログ.場所を取る(内側);
            self.中身を描く(内側, 発行した応答);
            (場所, 内側.min_rect())
        });
        let 閉じようとしたか = 結果.should_close();
        let (場所, 中身の矩形) = 結果.inner;
        ダイアログ.モーダルの図形を入れる(場所, 中身の矩形);
        if 閉じようとしたか && let Some(応答) = &self.閉じたら指定 {
            発行した応答.push(応答.clone());
        }
        結果.response
    }

    /// 中身を描く。画面に収める指定があれば、中身を縦のスクロール領域に入れて描く。
    fn 中身を描く(&self, 内側: &mut egui::Ui, 発行した応答: &mut Vec<M>) {
        match self.画面の端との間 {
            None => 子を順に描画する(&self.子一覧, 内側, 発行した応答),
            Some(間) => self.画面に収めて描画する(内側, 間, 発行した応答),
        }
    }

    /// 中身の幅を画面に収まる幅までに抑え、中身を縦のスクロール領域に入れて描く。
    /// 収まる大きさは、浮かぶ物を置ける領域の大きさから4辺の間隔と、モーダルの枠(egui の既定の `Frame::popup`)の余白と線を引いたものである。
    fn 画面に収めて描画する(
        &self,
        内側: &mut egui::Ui,
        間: 論理画素,
        発行した応答: &mut Vec<M>,
    ) {
        let 枠の余白 = egui::Frame::popup(内側.style()).total_margin().sum();
        let 領域の大きさ = 浮かぶ物を置ける領域::残りの範囲から取る(内側.ctx())
            .矩形()
            .size();
        let 収まる大きさ = (領域の大きさ
            - egui::Vec2::splat(2.0 * 間.eguiへ渡す値())
            - 枠の余白)
            .max(egui::Vec2::ZERO);
        内側.set_max_width(収まる大きさ.x);
        内側.set_max_height(収まる大きさ.y);
        egui::ScrollArea::vertical()
            .id_salt(format!("{}の中身", self.識別子))
            .max_height(収まる大きさ.y)
            .auto_shrink([true, true])
            .show(内側, |内側| {
                子を順に描画する(&self.子一覧, 内側, 発行した応答)
            });
    }
}

// モーダルの本体の面。egui の既定の面から、置き場所だけを、画面の中央から引数で指定した中央の点へ替える。
fn 領域の中央に置く面(識別子: egui::Id, 中央: egui::Pos2) -> egui::Area {
    egui::Area::new(識別子)
        .kind(egui::UiKind::Modal)
        .sense(egui::Sense::hover())
        .pivot(egui::Align2::CENTER_CENTER)
        .fixed_pos(中央)
        .order(重なりの層::開いたメニューとモーダル.eguiへ渡す順位())
        .interactable(true)
}

impl<M: 'static> モーダル型<M> {
    pub(crate) fn 写す<N: 'static>(
        self,
        応答を変換する: Rc<dyn Fn(M) -> N>,
    ) -> モーダル型<N> {
        モーダル型 {
            識別子: self.識別子,
            開いている: self.開いている,
            閉じたら指定: self.閉じたら指定.map(&*応答を変換する),
            画面の端との間: self.画面の端との間,
            子一覧: crate::tree::map::子一覧を写す(self.子一覧, &応答を変換する),
        }
    }
}
