//! 結び付いた浮き窓。子の部品のすぐ上（上に入らなければ下）に、画面の最前面の層へ重ねて出す浮き窓である。
//! 親の容器の矩形で切り取られず、浮かぶ物を置ける領域の内側に置く。開いている間も、ほかの部品とキーの入力を止めない（モーダルではない）。
//! 開け閉めは利用側の状態で決め、外を押しても閉じない。egui の `Popup` を使わないのは、
//! `Popup` を開くと、同じ層の部品のツールチップを egui が出さなくなるためである。
//! 置き場所は、浮かぶ物を置ける領域が決める(`calc上か下の中央に置く矩形`)。浮き窓の大きさは、egui が最初の1回を測るための見えない描画にする都合で、
//! 見積もりでなく前の回の描画で測った値を使う。まだ測っていない最初の回は、大きさ0として置く。

use std::rc::Rc;

use crate::layer::重なりの層;
use crate::measure::{大きさの見積もり, 置ける範囲};
use crate::tree::container::浮かぶ物を置ける領域;
use crate::tree::大きさを見積もる材料;
use crate::tree::操作の途中を分ける鍵def::操作の途中を分ける鍵;
use crate::tree::{ノード, 子を順に描画する};

/// 結び付いた浮き窓型とは、子の部品と、その部品のすぐ上に重ねて出す浮き窓の子一覧の組の記述のことである。
pub struct 結び付いた浮き窓型<M> {
    子: ノード<M>,
    識別子: String,
    開いている: bool,
    浮き窓の子一覧: Vec<ノード<M>>,
}

impl<M> 結び付いた浮き窓型<M> {
    pub(crate) fn 新規(
        子: ノード<M>,
        識別子: String,
        開いている: bool,
        浮き窓の子一覧: Vec<ノード<M>>,
    ) -> Self {
        Self {
            子,
            識別子,
            開いている,
            浮き窓の子一覧,
        }
    }
}

impl<M> 結び付いた浮き窓型<M> {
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

impl<M: Clone> 結び付いた浮き窓型<M> {
    pub(crate) fn 描画する(
        &self,
        ui: &mut egui::Ui,
        発行した応答: &mut Vec<M>,
    ) -> egui::Response {
        let 子の反応 = self.子.描画する(ui, 発行した応答);
        if self.開いている {
            self.浮き窓を描く(ui.ctx(), 子の反応.rect, 発行した応答);
        }
        子の反応
    }

    fn 浮き窓を描く(
        &self,
        eguiの本体: &egui::Context,
        基準: egui::Rect,
        発行した応答: &mut Vec<M>,
    ) {
        let eguiの識別子 = egui::Id::new(&self.識別子);
        let 前の回の大きさ = eguiの本体
            .memory(|記憶| 記憶.area_rect(eguiの識別子))
            .map(|矩形| 矩形.size());
        let 領域 = 浮かぶ物を置ける領域::from残りの範囲(eguiの本体);
        let 置く矩形 = 領域.calc上か下の中央に置く矩形(
            基準,
            前の回の大きさ.unwrap_or(egui::Vec2::ZERO),
        );
        egui::Area::new(eguiの識別子)
            .order(重なりの層::吹き出しとお知らせ.eguiへ渡す順位())
            .fixed_pos(置く矩形.min)
            .constrain_to(領域.矩形())
            .show(eguiの本体, |内側| {
                egui::Frame::popup(内側.style()).show(内側, |枠の中| {
                    操作の途中を分ける鍵::浮かぶ物の中身を描く(
                        枠の中,
                        |枠の中| {
                            子を順に描画する(&self.浮き窓の子一覧, 枠の中, 発行した応答)
                        },
                    )
                });
            });
    }
}

impl<M: 'static> 結び付いた浮き窓型<M> {
    pub(crate) fn 写す<N: 'static>(
        self,
        応答を変換する: Rc<dyn Fn(M) -> N>,
    ) -> 結び付いた浮き窓型<N> {
        結び付いた浮き窓型 {
            子: self.子.rcで写す(Rc::clone(&応答を変換する)),
            識別子: self.識別子,
            開いている: self.開いている,
            浮き窓の子一覧: crate::tree::map::子一覧を写す(
                self.浮き窓の子一覧,
                &応答を変換する,
            ),
        }
    }
}
