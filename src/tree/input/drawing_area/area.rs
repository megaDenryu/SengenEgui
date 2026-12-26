//! 二次元の描画の欄型。欄の識別子・視点・そのフレームに描く図形の並び・出来事から応答を作る関数を持ち、
//! 描画のたびに図形を描いてから、置かれた様子とポインタの入力の出来事を応答として発する。部品の全体の説明は mod.rs にある。

use std::rc::Rc;

use super::coordinate_map::欄の座標の写し;
use super::egui_pointer_input::フレームのポインタの入力;
use super::event::{二次元の描画の欄の出来事, 二次元の描画の欄の様子};
use super::placement::欄の置き場;
use super::pointer_input::欄のポインタの読み取り;
use super::shapes::図形;
use super::view::二次元の視点;
use crate::measure::{大きさの見積もり, 置ける範囲, 論理画素の矩形};
use crate::tree::input::範囲いっぱいの見積もり::範囲いっぱいの大きさを見積もる;
use crate::tree::大きさを見積もる材料;
use crate::tree::操作の途中を分ける鍵def::操作の途中を分ける鍵;

type 出来事から応答を作る手続き<M> = Box<dyn Fn(二次元の描画の欄の出来事) -> M>;

/// 二次元の描画の欄型とは、欄の識別子と、視点と、そのフレームに描く図形の並びと、欄の出来事から応答を作る関数の記述のことである。
pub struct 二次元の描画の欄型<M> {
    識別子: String,
    視点: 二次元の視点,
    図形の並び: Vec<図形>,
    出来事から応答を作る: 出来事から応答を作る手続き<M>,
}

impl<M> 二次元の描画の欄型<M> {
    pub(crate) fn 新規(
        識別子: String,
        出来事から応答を作る: 出来事から応答を作る手続き<M>,
    ) -> Self {
        Self {
            識別子,
            視点: 二次元の視点::等倍,
            図形の並び: Vec::new(),
            出来事から応答を作る,
        }
    }

    /// 図の座標を欄の位置へ写す視点を指定する。指定しなければ、図の座標が欄の論理画素と一致する `二次元の視点::等倍` である。
    pub fn 視点(mut self, 視点: 二次元の視点) -> Self {
        self.視点 = 視点;
        self
    }

    /// 図形を1つ置く。後に置いた図形ほど上に重なる。
    pub fn 図形を置く(mut self, 置く図形: impl Into<図形>) -> Self {
        self.図形の並び.push(置く図形.into());
        self
    }

    /// 図形の並びを、書いた順に置く。後に置いた図形ほど上に重なる。
    pub fn 図形を並べて置く<図形の元: Into<図形>>(
        mut self,
        並び: impl IntoIterator<Item = 図形の元>,
    ) -> Self {
        self.図形の並び.extend(並び.into_iter().map(Into::into));
        self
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

impl<M: Clone> 二次元の描画の欄型<M> {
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
        let 置き場 = 欄の置き場::生成する(
            欄の座標の写し::生成する(self.視点, 矩形.min),
            入力を受ける矩形,
            反応.contains_pointer(),
        );
        let 筆 = ui.painter_at(矩形);
        self.図形の並び
            .iter()
            .enumerate()
            .for_each(|(番号, 置いた図形)| {
                置いた図形.描く(&筆, 置き場.写し(), 識別.with(番号));
            });
        let mut 読み取り = 欄のポインタの読み取り::一時記憶から作る(
            置き場,
            ui,
            識別.with("欄のポインタの記憶"),
        );
        let 入力 = フレームのポインタの入力::eguiから写し取る(ui);
        let 出来事の並び = 読み取り.出来事へ直す(&入力);
        let 様子 = 二次元の描画の欄の様子::生成する(
            論理画素の矩形::eguiの矩形から作る(矩形),
            読み取り.様子のポインタの位置(&入力),
        );
        読み取り.記憶を一時記憶へ置く(ui);
        発行した応答.push((self.出来事から応答を作る)(
            二次元の描画の欄の出来事::置かれた(様子),
        ));
        発行した応答.extend(出来事の並び.into_iter().map(&self.出来事から応答を作る));
        反応
    }
}

impl<M: 'static> 二次元の描画の欄型<M> {
    pub(crate) fn 写す<N: 'static>(
        self,
        応答を変換する: Rc<dyn Fn(M) -> N>,
    ) -> 二次元の描画の欄型<N> {
        let 元の作る = self.出来事から応答を作る;
        二次元の描画の欄型 {
            識別子: self.識別子,
            視点: self.視点,
            図形の並び: self.図形の並び,
            出来事から応答を作る: Box::new(move |出来事| {
                応答を変換する(元の作る(出来事))
            }),
        }
    }
}
