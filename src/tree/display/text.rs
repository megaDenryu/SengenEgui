//! @contract 木は毎フレーム組み直すので、動的な値も `format!` 等でその場の文字列を渡す。

use crate::measure::{大きさの見積もり, 縦横の論理画素, 置ける範囲};
use crate::style::スタイル;
use crate::theme::選ばれた項目と範囲選択の色;
use crate::tree::{大きさを見積もる材料, 文字の折り返し方Kind};

/// @contract 文字表示型とは、1つの文字列を表示する部品の記述のことである。
pub struct 文字表示型 {
    内容: String,
    装飾値: スタイル,
    折り返し方指定: 文字の折り返し方Kind,
    選択できる指定: bool,
}

impl 文字表示型 {
    pub(crate) fn 新規(内容: String) -> Self {
        Self {
            内容,
            装飾値: スタイル::無指定,
            折り返し方指定:
                文字の折り返し方Kind::外のUiの折り返し方に従う,
            選択できる指定: false,
        }
    }

    /// @contract 装飾を適用する。装飾は名前付き定数として構造の外で定義する（lib.rs 方針3）。
    pub fn 装飾(mut self, 指定: スタイル) -> Self {
        self.装飾値 = 指定;
        self
    }

    /// @contract 文字が置ける幅に入りきらないときの折り返し方を選ぶ。
    /// 仮想化リストのように行高さが一定である前提の場所では、`折り返さず末尾を省く` を選ぶ(幅が足りなければ末尾を省略記号で切り詰める)。
    /// 選ばなければ `外のUiの折り返し方に従う` になり、文字は置かれた Ui の折り返し方で置かれる(スタイルが折り返し方を指定していればそれに従い、無ければ配置の既定に従う。縦の配置と折り返す横並びでは語の切れ目で折り返し、折り返さない横並びでは折り返さない)。
    pub fn 折り返し方(mut self, 折り返し方: 文字の折り返し方Kind) -> Self {
        self.折り返し方指定 = 折り返し方;
        self
    }

    /// @purpose 文字をドラッグで選んでコピーできるようにする。
    pub fn 選択できる(mut self) -> Self {
        self.選択できる指定 = true;
        self
    }

    pub(crate) fn 大きさを見積もる(
        &self,
        材料: &大きさを見積もる材料,
        範囲: 置ける範囲,
    ) -> 大きさの見積もり {
        大きさの見積もり::大きさ(self.calc大きさ(材料, 範囲))
    }

    /// @contract 文字は、描く前に必ず測れる。折り返し方の `外のUiの折り返し方に従う` は、材料が持つ既定の折り返し方で決める。
    pub(crate) fn calc大きさ(
        &self,
        材料: &大きさを見積もる材料,
        範囲: 置ける範囲,
    ) -> 縦横の論理画素 {
        材料.calc文字の大きさ(
            &self.内容,
            &self.装飾値,
            self.折り返し方指定,
            範囲.幅,
        )
    }

    pub(crate) fn 描画する(&self, ui: &mut egui::Ui) -> egui::Response {
        let 文字 = self
            .装飾値
            .文字へ適用する(egui::RichText::new(self.内容.clone()));
        let mut 部品 = egui::Label::new(文字).selectable(self.選択できる指定);
        if let Some(折り返し方) = self.折り返し方指定.to_egui() {
            部品 = 部品.wrap_mode(折り返し方);
        }
        選ばれた項目と範囲選択の色::一時記憶から読む(ui)
            .範囲選択の地を差し替えて描く(ui, 部品)
    }
}
