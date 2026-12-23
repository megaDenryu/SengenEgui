//! 前のアイコンを、egui の画像へ描く。ボタンと選択ボタンの前のアイコンと、部品が自分で描く印のアイコンが共有する。

use super::前のアイコンの描画error::前のアイコンの描画Error;
use crate::icon::アイコン;
use crate::measure::論理画素;
use crate::style::スタイル;
use crate::tree::display::icon::画像を組む;

/// アイコンを描いた画像と、描けなかった理由を返す。大きさは、呼ぶ側が渡す `一辺` の正方形に収まる大きさである。
/// 装飾に文字色があれば、その色で塗る。無ければ、塗る色は egui が文字の色から決める。
pub(super) fn 前のアイコンの画像を描く(
    ui: &egui::Ui,
    アイコン: &アイコン,
    装飾: &スタイル,
    一辺: 論理画素,
) -> (
    Option<egui::Image<'static>>,
    Option<前のアイコンの描画Error>,
) {
    match アイコン.テクスチャを得る(ui.ctx(), 一辺) {
        Ok(参照) => {
            let 画像 = 画像を組む(参照.into(), 一辺);
            let 画像 = match 装飾.文字色 {
                Some(色) => 画像.tint(色),
                None => 画像,
            };
            (Some(画像), None)
        }
        Err(不正) => (
            None,
            Some(前のアイコンの描画Error::アイコンを描けない(不正)),
        ),
    }
}
