//! 描き手の内余白の答えを、ボタンと選択ボタンの egui の余白へ当てる。文字の1行の高さを描き手へ渡すために読む手順もここに置く。

use crate::measure::{縦横の論理画素, 論理画素};
use crate::style::スタイル;

/// ボタンの文字の1行の高さ（論理画素）を読む。egui のボタンの文字の書体と大きさと同じ決め方で、スタイルの文字サイズと等幅の指定を反映する。
/// 部品の大きさより先に決まる値であり、描き手へ余白を問うときに渡す。
pub(crate) fn ボタンの文字の行の高さ(ui: &egui::Ui, 装飾: &スタイル) -> 論理画素 {
    let 文字の様式 = if 装飾.等幅 == Some(true) {
        egui::TextStyle::Monospace
    } else {
        egui::TextStyle::Button
    };
    let mut 書体 = 文字の様式.resolve(ui.style());
    if let Some(大きさ) = 装飾.文字サイズ {
        書体.size = 大きさ.eguiへ渡す値();
    }
    論理画素::生成する(ui.fonts(|文字の書体| 文字の書体.row_height(&書体)))
}

/// 描き手の答えを、描く Ui の内余白へ当てる。答えが無ければ何もしない。
/// 内余白は、答えとその時点の内余白（スタイルかテーマで決まった値）の、横・縦ごとに大きいほうにする。
/// `小さい` ボタンは、egui が縦の余白を0にして高さの下限も外すので、縦は答えをそのまま使い、egui へ小さいを渡さず高さの下限だけを外す。
/// 呼ぶ側が、描き終えたら Ui の様式を元へ戻す（`見た目を変えて描く` の中で呼ぶ）。
pub(crate) fn 答えを当てる(ui: &mut egui::Ui, 答え: Option<縦横の論理画素>, 小さい: bool) {
    if let Some(答え) = 答え {
        let 元の余白 = 縦横の論理画素::eguiの大きさから作る(ui.spacing().button_padding);
        let 横 = 元の余白.横.大きい方(答え.横);
        let 縦 = if 小さい {
            ui.spacing_mut().interact_size.y = 0.0;
            答え.縦
        } else {
            元の余白.縦.大きい方(答え.縦)
        };
        let 内余白 = 縦横の論理画素::生成する(横, 縦);
        ui.spacing_mut().button_padding = 内余白.eguiへ渡す値();
    }
}
