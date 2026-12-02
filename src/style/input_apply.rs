//! スタイルの入力欄への適用。テキスト入力へは文字色と地の色を、選択欄の閉じた欄へは地の色を写す。
//! 文字色は選択欄の閉じた欄の文字へも効くが、それは選択欄が文字へ適用する側で行う。

use crate::style::スタイル;

impl スタイル {
    /// 背景色を除いたスタイルを返す。部品の描き手が地を描くとき、背景色を egui へ渡さないために使う。
    pub(crate) fn with背景色なし(self) -> スタイル {
        スタイル {
            背景色: None,
            背景色のテーマ指定: None,
            ..self
        }
    }

    /// 文字色と背景色の指定を、テキスト入力の文字の色と地の色へ写す。指定の無い項目は egui の既定（テーマ）のまま残す。
    pub(crate) fn テキスト入力へ重ねる<'a>(
        &self,
        部品: egui::TextEdit<'a>,
        見た目: &egui::Visuals,
    ) -> egui::TextEdit<'a> {
        let mut 結果 = 部品;
        if let Some(色) = self.文字色 {
            結果 = 結果.text_color(色);
        }
        if let Some(色) = self.塗る色を取得する(見た目) {
            結果 = 結果.background_color(色);
        }
        結果
    }

    /// 選択欄の閉じた欄の面の色を、渡された見た目へ書く。背景色の指定があれば、触っていないとき・マウスを乗せたとき・押したとき・
    /// 一覧を開いているときの全部をその色にする。無ければ、テーマの入力欄の面の色を触っていないときの面にだけ使い、
    /// マウスを乗せたときと押したときはテーマが導いた色のままにする。どちらも無ければ何も書かない。
    pub(crate) fn 選択欄の面を見た目へ書く(
        &self,
        見た目: &mut egui::Visuals,
        テーマの入力欄の面: Option<egui::Color32>,
    ) {
        if let Some(色) = self.塗る色を取得する(見た目) {
            for 状態 in [
                &mut 見た目.widgets.inactive,
                &mut 見た目.widgets.hovered,
                &mut 見た目.widgets.active,
                &mut 見た目.widgets.open,
            ] {
                状態.weak_bg_fill = 色;
            }
        } else if let Some(色) = テーマの入力欄の面 {
            見た目.widgets.inactive.weak_bg_fill = 色;
        }
    }
}
