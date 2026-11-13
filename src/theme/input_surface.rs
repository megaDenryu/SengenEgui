//! 入力欄の面の色と文字の基準の大きさ。テーマが決めた値を egui の見た目と様式へ書く。
//! 入力欄の面の色は、一行・複数行のテキスト入力の地（egui の窪んだ面）と、選択欄の閉じた欄の面へ効く。
//! egui の見た目には選択欄の閉じた欄だけの面の色の項目が無いため、選択欄の分は egui の一時記憶へ置き、選択欄が描くときに読む。

use crate::measure::論理画素;
use egui::Color32;

/// 入力欄の面とは、テーマが決めた、入力欄（選択欄の閉じた欄を含む）の地の色のことである。None なら egui の見た目から導いた色のまま描く。
#[derive(Clone, Copy, Default)]
pub(crate) struct 入力欄の面 {
    pub(super) 色: Option<Color32>,
}

impl 入力欄の面 {
    fn 識別子() -> egui::Id {
        egui::Id::new("sengen_egui_入力欄の面")
    }

    /// egui の一時記憶へ置く。テーマの適用から呼ぶ。
    pub(super) fn 一時記憶へ置く(self, eguiの本体: &egui::Context) {
        eguiの本体.data_mut(|記憶域| 記憶域.insert_temp(Self::識別子(), self));
    }

    /// egui の一時記憶から読む。テーマを適用していなければ、色が None の値を返す。
    pub(crate) fn 一時記憶から読む(ui: &egui::Ui) -> Self {
        ui.data(|記憶域| 記憶域.get_temp::<Self>(Self::識別子()))
            .unwrap_or_default()
    }

    /// テーマが決めた色。決めていなければ None を返す。
    pub(crate) fn 色(self) -> Option<Color32> {
        self.色
    }

    /// テキスト入力の地になる色の項目へ書く。色が None なら何も書かない。
    pub(super) fn 見た目へ書く(self, 見た目: &mut egui::Visuals) {
        if let Some(色) = self.色 {
            見た目.extreme_bg_color = 色;
            見た目.text_edit_bg_color = Some(色);
        }
    }
}

/// 文字の基準の大きさを、本文・ボタン・等幅の文字の大きさへ書く。見出しと小さい文字の大きさは変えない。
pub(super) fn 文字の基準サイズを様式へ書く(
    基準: 論理画素, 様式: &mut egui::Style
) {
    for 種類 in [
        egui::TextStyle::Body,
        egui::TextStyle::Button,
        egui::TextStyle::Monospace,
    ] {
        if let Some(書体) = 様式.text_styles.get_mut(&種類) {
            書体.size = 基準.eguiへ渡す値();
        }
    }
}
