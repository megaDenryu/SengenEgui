//! テキスト入力の欄の組み方。一行か複数行かと、それぞれの egui への指定（伏せ字・行数・等幅）を1つの値で持つ。
//! egui の `TextEdit` を作る所と、欄の高さの式へ書体の行の高さと行数を渡す所が、同じ値を読む。
//! 一行か複数行かの取り違えと、行数0は、この型の値として作れない。

use std::num::NonZeroUsize;

use crate::measure::{上下左右の余白, 余白の画素, 余白画素, 論理画素};
use crate::部品の描き手の差し替え::{
    テキスト入力の縦の材料, 部品の置き方
};

/// 枠の内側の既定の余白（左右4論理画素・上下2論理画素）。egui の `TextEdit` の既定と同じ値である。描き手が内余白を答えない軸は、この値のままにする。
pub(super) const 枠の内側の既定の余白: 上下左右の余白 =
    余白画素(2).左右を置き換える(余白の画素::生成する(4));

/// 複数行の欄で行数を指定しなかったときの行数。egui 0.32 の `TextEdit::multiline` の既定と同じ値である。
const 複数行の既定の行数: usize = 4;

/// 欄の組み方とは、テキスト入力の欄が一行か複数行かと、それぞれの egui への指定の組のことである。
/// 一行は1行で、伏せ字を指定できる。複数行は1以上の行数（欄の高さの下限）を持ち、等幅の書体を指定できる。
#[derive(Clone, Copy)]
pub(in crate::tree::input) enum 欄の組み方 {
    /// 一行。本文の書体で1行である。
    一行 { 伏せ字か: bool },
    /// 複数行。文字の行が行数より多ければ、欄は文字の行に合わせて伸びる。
    複数行 {
        行数: NonZeroUsize, 等幅か: bool
    },
}

impl 欄の組み方 {
    /// 一行の欄の組み方。
    pub(in crate::tree::input) const fn from一行の指定(伏せ字か: bool) -> Self {
        Self::一行 { 伏せ字か }
    }

    /// 複数行の欄の組み方。行数を指定しなければ egui の既定の4行になり、0を指定すれば egui と同じく1行にそろえる。
    pub(in crate::tree::input) fn from複数行の指定(
        行数の指定: Option<usize>,
        等幅か: bool,
    ) -> Self {
        let 行数 = 行数の指定.unwrap_or(複数行の既定の行数).max(1);
        Self::複数行 {
            行数: NonZeroUsize::new(行数).unwrap_or(NonZeroUsize::MIN),
            等幅か,
        }
    }

    /// 編集中の文字列から、この組み方の egui の `TextEdit` を作る。書体と行数もここで指定する。
    pub(super) fn toテキスト入力の部品(self, 値: &mut String) -> egui::TextEdit<'_> {
        let 部品 = match self {
            Self::一行 { 伏せ字か } => egui::TextEdit::singleline(値).password(伏せ字か),
            Self::複数行 { 行数, .. } => {
                egui::TextEdit::multiline(値).desired_rows(行数.get())
            }
        };
        部品.font(self.書体())
    }

    /// 描き手へ内余白を問い、答えを当てた欄の内余白を返す。描き手に任せない置き方と、答えない軸は、既定の内余白のままである。
    /// 書体の行の高さは、描き手に任せるときだけ求める。
    pub(super) fn calc内余白(
        self,
        置き方: 部品の置き方,
        ui: &egui::Ui,
    ) -> 上下左右の余白 {
        置き方
            .calcテキスト入力の内余白(枠の内側の既定の余白, || self.calc縦の材料(ui))
    }

    fn calc縦の材料(self, ui: &egui::Ui) -> テキスト入力の縦の材料 {
        let 書体 = self.書体().resolve(ui.style());
        let 書体の丸めない行の高さ =
            論理画素::生成する(ui.fonts(|文字の書体| 文字の書体.row_height(&書体)));
        テキスト入力の縦の材料::from書体の丸めない行の高さと行数(
            書体の丸めない行の高さ,
            self.行数(),
        )
    }

    pub(super) fn 行数(self) -> NonZeroUsize {
        match self {
            Self::一行 { .. } => NonZeroUsize::MIN,
            Self::複数行 { 行数, .. } => 行数,
        }
    }

    pub(super) fn 書体(self) -> egui::FontSelection {
        match self {
            Self::複数行 {
                等幅か: true, ..
            } => egui::TextStyle::Monospace.into(),
            Self::一行 { .. }
            | Self::複数行 {
                等幅か: false, ..
            } => egui::FontSelection::Default,
        }
    }
}
