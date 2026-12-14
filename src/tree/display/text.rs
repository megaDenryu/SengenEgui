//! 文字表示。木は毎フレーム組み直すので、動的な値も `format!` 等でその場の文字列を渡す。

use crate::measure::{大きさの見積もり, 置ける範囲};
use crate::style::スタイル;
use crate::theme::選ばれた項目と範囲選択の色;
use crate::tree::{大きさを見積もる材料, 文字の折り返し方Kind};

/// 文字表示型とは、1つの文字列を表示する部品の記述のことである。
pub struct 文字表示型 {
    内容: String,
    装飾値: スタイル,
    折り返し禁止: bool,
    選択できる指定: bool,
}

impl 文字表示型 {
    pub(crate) fn 新規(内容: String) -> Self {
        Self {
            内容,
            装飾値: スタイル::無指定,
            折り返し禁止: false,
            選択できる指定: false,
        }
    }

    /// 装飾を適用する。装飾は名前付き定数として構造の外で定義する（lib.rs 方針3）。
    pub fn 装飾(mut self, 指定: スタイル) -> Self {
        self.装飾値 = 指定;
        self
    }

    /// 折り返さず、幅が足りなければ末尾を省略記号で切り詰める。
    /// 仮想化リストのように行高さが一定である前提の場所で使う。
    pub fn 折り返さない(mut self) -> Self {
        self.折り返し禁止 = true;
        self
    }

    /// 文字をドラッグで選んでコピーできるようにする。
    pub fn 選択できる(mut self) -> Self {
        self.選択できる指定 = true;
        self
    }

    // 大きさの見積もり。折り返し方は、折り返さない指定なら末尾を省く、指定が無ければ描く Ui から受け継ぐ既定である。
    pub(crate) fn 大きさを見積もる(
        &self,
        材料: &大きさを見積もる材料,
        範囲: 置ける範囲,
    ) -> 大きさの見積もり {
        let 折り返し方 = if self.折り返し禁止 {
            文字の折り返し方Kind::折り返さず末尾を省く
        } else {
            材料.文字の折り返し方の既定()
        };
        大きさの見積もり::大きさ(材料.calc文字の大きさ(
            &self.内容,
            &self.装飾値,
            折り返し方,
            範囲.幅,
        ))
    }

    pub(crate) fn 描画する(&self, ui: &mut egui::Ui) -> egui::Response {
        let 文字 = self
            .装飾値
            .文字へ適用する(egui::RichText::new(self.内容.clone()));
        let mut 部品 = egui::Label::new(文字).selectable(self.選択できる指定);
        if self.折り返し禁止 {
            部品 = 部品.truncate();
        }
        選ばれた項目と範囲選択の色::一時記憶から読む(ui)
            .範囲選択の地を差し替えて描く(ui, 部品)
    }
}
