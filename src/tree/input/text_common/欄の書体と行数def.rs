//! テキスト入力の欄の書体と行数。egui の `TextEdit` へ書体と行数を渡す所と、欄の高さの式へ書体の行の高さと行数を渡す所が、同じ値を読む。
//! 一行は1行、複数行は指定の行数（無ければ egui の既定の4行）で、等幅の指定があれば等幅の書体、無ければ本文の書体である。

use crate::measure::{上下左右の余白, 余白の画素, 余白画素, 論理画素};
use crate::部品の描き手の差し替え::部品の置き方;

/// 枠の内側の既定の余白（左右4論理画素・上下2論理画素）。egui の `TextEdit` の既定と同じ値である。描き手が内余白を答えない軸は、この値のままにする。
const 枠の内側の既定の余白: 上下左右の余白 = 余白画素(2).左右を置き換える(余白の画素::生成する(4));

/// 複数行の欄で行数を指定しなかったときの行数。egui 0.32 の `TextEdit::multiline` の既定と同じ値である。
const 複数行の既定の行数: usize = 4;

/// 欄の書体と行数とは、テキスト入力の欄が使う書体（等幅か本文か）と、欄の高さの下限になる行数の組のことである。
#[derive(Clone, Copy)]
pub(in crate::tree::input) struct 欄の書体と行数 {
    等幅か: bool,
    行数: usize,
}

impl 欄の書体と行数 {
    /// 一行テキスト入力の書体と行数。本文の書体で1行である。
    pub(in crate::tree::input) const fn 一行() -> Self {
        Self {
            等幅か: false,
            行数: 1,
        }
    }

    /// 複数行テキスト入力の書体と行数。行数を指定しなければ egui の既定の4行になる。
    pub(in crate::tree::input) fn 複数行(
        行数の指定: Option<usize>, 等幅か: bool
    ) -> Self {
        Self {
            等幅か,
            行数: 行数の指定.unwrap_or(複数行の既定の行数),
        }
    }

    /// 書体と行数を egui の部品へ写す。
    pub(super) fn 部品へ写す<'a>(
        self, 部品: egui::TextEdit<'a>
    ) -> egui::TextEdit<'a> {
        部品.font(self.書体の選び方()).desired_rows(self.行数)
    }

    /// egui の `TextEdit` が欄の高さに使う、書体の行の高さ。egui が物理画素へ丸めた値でなく、書体が答える行の高さをそのまま使う。
    pub(super) fn calc書体の行の高さ(self, ui: &egui::Ui) -> 論理画素 {
        let 書体 = self.書体の選び方().resolve(ui.style());
        論理画素::生成する(ui.fonts(|文字の書体| 文字の書体.row_height(&書体)))
    }

    /// 描き手へ内余白を問い、答えを当てた欄の内余白を返す。描き手に任せない置き方と、答えない軸は、既定の内余白のままである。
    pub(super) fn calc内余白(self, 置き方: 部品の置き方) -> 上下左右の余白 {
        置き方.テキスト入力の内余白を求める(self.行数, 枠の内側の既定の余白)
    }

    fn 書体の選び方(self) -> egui::FontSelection {
        if self.等幅か {
            egui::TextStyle::Monospace.into()
        } else {
            egui::FontSelection::Default
        }
    }
}
