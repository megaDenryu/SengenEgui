//! 描かれた文字。部品の文字を egui が実際に置いた矩形と、その文字が画面に出る色の組。

use crate::measure::論理画素の矩形;

/// 描かれた文字とは、部品の文字を egui が実際に置いた矩形と、その文字の最初の字が画面に出る色の組のことである。
/// 色は、字の形の区分の色・`override_text_color`・`fallback_color` のうち、egui が実際に使う1つである。
/// 色の不透明度は、部品を使えない状態にして薄める前の値である。
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct 描かれた文字 {
    pub(crate) 矩形: egui::Rect,
    pub(crate) 色: Option<egui::Color32>, // @contract 色が読めないのは、字の形を持たない空白だけの文字と、egui が文字を置かなかった折り畳み見出しである
}

impl 描かれた文字 {
    pub(crate) fn to論理画素の矩形(&self) -> 論理画素の矩形 {
        論理画素の矩形::eguiの矩形から作る(self.矩形)
    }
}
