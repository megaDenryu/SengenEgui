//! メニューバーとメニュー。メニューは押すと子の一覧を吹き出しで開くボタンであり、
//! メニューの中に置いたメニューは入れ子の小メニューになる。
//! メニューの中の部品が応答を発行したら、そのフレームでメニューを閉じる。

use std::rc::Rc;

use crate::theme::押せる部品の上のカーソル;
use crate::tree::{ノード, 子を順に描画する};
use crate::部品の描き手の差し替え::{
    取った場所, 指定された面, 見た目を変えて描く, 部品の種類, 部品の面を消す,
};

/// メニューバー型とは、メニューを横に並べる帯の記述のことである。
pub struct メニューバー型<M> {
    子一覧: Vec<ノード<M>>,
}

impl<M> メニューバー型<M> {
    pub(crate) fn 新規(子一覧: Vec<ノード<M>>) -> Self {
        Self { 子一覧 }
    }
}

impl<M: Clone> メニューバー型<M> {
    pub(crate) fn 描画する(
        &self,
        ui: &mut egui::Ui,
        発行した応答: &mut Vec<M>,
    ) -> egui::Response {
        egui::MenuBar::new()
            .ui(ui, |内側| {
                子を順に描画する(&self.子一覧, 内側, 発行した応答)
            })
            .response
    }
}

impl<M: 'static> メニューバー型<M> {
    pub(crate) fn 写す<N: 'static>(
        self,
        応答を変換する: Rc<dyn Fn(M) -> N>,
    ) -> メニューバー型<N> {
        メニューバー型 {
            子一覧: crate::tree::map::子一覧を写す(self.子一覧, &応答を変換する),
        }
    }
}

/// メニュー型とは、押すと子の一覧を吹き出しで開くボタンの記述のことである。
pub struct メニュー型<M> {
    表示文字列: String,
    子一覧: Vec<ノード<M>>,
}

impl<M> メニュー型<M> {
    pub(crate) fn 新規(表示文字列: String, 子一覧: Vec<ノード<M>>) -> Self {
        Self {
            表示文字列, 子一覧
        }
    }
}

impl<M: Clone> メニュー型<M> {
    pub(crate) fn 描画する(
        &self,
        ui: &mut egui::Ui,
        発行した応答: &mut Vec<M>,
    ) -> egui::Response {
        let 場所 = 取った場所::取る(ui);
        let mut 描く = |ui: &mut egui::Ui| {
            ui.menu_button(self.表示文字列.as_str(), |内側| {
                let 開く前の件数 = 発行した応答.len();
                子を順に描画する(&self.子一覧, 内側, 発行した応答);
                if 発行した応答.len() > 開く前の件数 {
                    内側.close();
                }
            })
        };
        let 結果 = if 場所.任せるか() {
            見た目を変えて描く(ui, 部品の面を消す, 描く)
        } else {
            描く(ui)
        };
        場所.反応から入れる(
            部品の種類::メニューを開くボタン,
            &結果.response,
            結果.inner.is_some(),
            指定された面::無し,
        );
        押せる部品の上のカーソル::ポインタが乗っていればカーソルの形にする(ui, &結果.response);
        結果.response
    }
}

impl<M: 'static> メニュー型<M> {
    pub(crate) fn 写す<N: 'static>(
        self,
        応答を変換する: Rc<dyn Fn(M) -> N>,
    ) -> メニュー型<N> {
        メニュー型 {
            表示文字列: self.表示文字列,
            子一覧: crate::tree::map::子一覧を写す(self.子一覧, &応答を変換する),
        }
    }
}
