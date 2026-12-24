//! @contract ボタンと選択ボタンの文字の前か上に置く絵。大きさは、一辺の正方形へ縦横比を保って収めた大きさである。

use super::前のアイコンの描画error::前のアイコンの描画Error;
use super::前のアイコンの画像を描く::前のアイコンの画像を描く;
use crate::icon::アイコン;
use crate::measure::{縦横の論理画素, 論理画素};
use crate::style::スタイル;
use crate::texture::登録したテクスチャの参照;
use crate::tree::display::icon::画像を組む;
use crate::tree::アイコンの寸法の計測def::アイコンの寸法の計測;

/// 前の絵とは、部品の文字の前か上に置く絵のことである。SVG のアイコンは文字の色で塗り、登録したテクスチャの画像は画素の色のまま描く。
#[derive(Clone)]
pub(super) enum 前の絵Kind {
    アイコン(アイコン),
    画像(登録したテクスチャの参照),
}

impl 前の絵Kind {
    /// @contract アイコンを描けないときは、画像を返さず理由を返す。アイコンは、装飾に文字色があればその色で塗る。
    pub(super) fn 画像を組む(
        &self,
        ui: &egui::Ui,
        装飾: &スタイル,
        一辺: 論理画素,
    ) -> (
        Option<egui::Image<'static>>,
        Option<前のアイコンの描画Error>,
    ) {
        match self {
            Self::アイコン(アイコン) => {
                前のアイコンの画像を描く(ui, アイコン, 装飾, 一辺)
            }
            Self::画像(参照) => (Some(画像を組む(参照.into(), 一辺)), None),
        }
    }

    /// テクスチャを作らずに求めた、描く大きさ。アイコンの SVG が読めなければ無い。
    pub(super) fn find寸法(
        &self,
        計測: &アイコンの寸法の計測,
        一辺: 論理画素,
    ) -> Option<縦横の論理画素> {
        match self {
            Self::アイコン(アイコン) => {
                計測.アイコンの寸法を求める(アイコン, 一辺).ok()
            }
            Self::画像(参照) => {
                let 部品 = 画像を組む(参照.into(), 一辺);
                Some(縦横の論理画素::eguiの大きさから作る(
                    部品.calc_size(egui::Vec2::INFINITY, 部品.size()),
                ))
            }
        }
    }

    /// 装飾に文字色の無いアイコンは、ボタンの状態に応じた文字の色で塗る。画像は、どの状態でも塗らない。
    pub(super) fn 状態の文字の色で塗るか(
        &self, 装飾: &スタイル
    ) -> bool {
        matches!(self, Self::アイコン(_)) && 装飾.文字色.is_none()
    }
}
