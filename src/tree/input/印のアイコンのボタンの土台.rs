//! 部品が自分で描く小さな印のボタン(パネルを並べる容器の「+」と「…」・横並びとメニューの「…」)を、アイコンで描くときの egui のボタンの土台を組む。

use super::前のアイコンの描画error::前のアイコンの描画Error;
use super::前のアイコンの画像を描く::前のアイコンの画像を描く;
use crate::icon::アイコン;
use crate::measure::論理画素;
use crate::style::スタイル;
use crate::tree::display::icon::一辺の大きさ;

/// アイコンだけを置いた egui のボタンの土台と、アイコンを描けなかった理由を返す。アイコンを描けなければ、押す場所が見えなくならないよう「?」を置く。
/// アイコンの一辺は、指定が無ければ本文の文字の大きさで、色は、状態に応じた文字の色に従う。ボタンの説明は、呼び出す側が別に持つ。
pub(crate) fn 印のアイコンのボタンの土台を組む(
    ui: &egui::Ui,
    アイコン: &アイコン,
    一辺指定: Option<論理画素>,
) -> (egui::Button<'static>, Option<前のアイコンの描画Error>) {
    let (画像, 描けなかった理由) = 前のアイコンの画像を描く(
        ui,
        アイコン,
        &スタイル::無指定,
        一辺指定.unwrap_or_else(|| 一辺の大きさ(ui, &スタイル::無指定)),
    );
    let 置く文字 = 画像.is_none().then(|| egui::RichText::new("?").into());
    let 土台 = egui::Button::opt_image_and_text(画像, 置く文字).image_tint_follows_text_color(true);
    (土台, 描けなかった理由)
}
