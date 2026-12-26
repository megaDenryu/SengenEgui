//! 描かれた文字。部品の文字を egui が実際に置いた矩形と、その文字が画面に出る色の組。

use crate::measure::論理画素の矩形;

/// 描かれた文字とは、部品の文字を egui が実際に置いた矩形と、その文字の最初の字が画面に出る色の組のことである。
/// 色は、字の形の区分の色・`override_text_color`・`fallback_color` のうち、egui が実際に使う1つである。
/// 部品を使えない状態では、egui が色を薄めてから描き先へ積むので、色は薄めた後の値である。描き手が `使えないときの文字の色` を答えた単独のボタンでは、薄めず、答えた色である(`重ね型` が覆った下地では、覆いの薄めを掛けた後の色である)。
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
