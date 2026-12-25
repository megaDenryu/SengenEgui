//! @contract 中身は、置き場所が答えた矩形へ描き、画面に収める指定があれば、その矩形で切り取ってスクロールさせる。固定する部品の上で回したホイールも、中身を送る。

use super::モーダルの置き場所def::モーダルの置き場所;
use super::固定する部品の上のホイールdef::固定する部品の上のホイールを渡す;
use crate::tree::{ノード, 子を順に描画する};

// @contract モーダルの中身とは、題の行と固定する部品の下に置き、入りきらないときにスクロールする子の一覧のことである。
pub(super) struct モーダルの中身<'描画, M> {
    pub(super) 識別子: &'描画 str,
    pub(super) 子一覧: &'描画 [ノード<M>],
    pub(super) スクロールするか: bool,
}

impl<M: Clone> モーダルの中身<'_, M> {
    /// @contract 描いた幅を返す。
    pub(super) fn 描く(
        &self,
        内側: &mut egui::Ui,
        置き場所: &モーダルの置き場所,
        発行した応答: &mut Vec<M>,
    ) -> f32 {
        let 矩形 = 置き場所.中身の矩形();
        // @external `scope_builder` は親の自動の識別子を進めないので、識別子を与えないと、この後に `new_child` で作る閉じるボタンの Ui と重なる。
        let 中身の欄 = egui::UiBuilder::new().id_salt("中身").max_rect(矩形);
        let (幅, スクロール) = 内側
            .scope_builder(中身の欄, |中身| {
                中身.set_min_width(置き場所.中身の最小の幅());
                let スクロール = if self.スクロールするか {
                    Some(self.スクロールの中に描く(中身, 矩形, 発行した応答))
                } else {
                    子を順に描画する(self.子一覧, 中身, 発行した応答);
                    None
                };
                (中身.min_rect().width(), スクロール)
            })
            .inner;
        if let (Some(スクロール), Some(縦)) = (スクロール, 置き場所.calc固定した行の縦())
        {
            固定する部品の上のホイールを渡す(内側, スクロール, 縦);
        }
        幅
    }

    fn スクロールの中に描く(
        &self,
        中身: &mut egui::Ui,
        矩形: egui::Rect,
        発行した応答: &mut Vec<M>,
    ) -> egui::scroll_area::ScrollAreaOutput<()> {
        // @external 最小の大きさを0にしないと、egui は狭い矩形でも64論理画素まで領域を広げ、枠が範囲を超える。
        egui::ScrollArea::both()
            .id_salt(format!("{}の中身", self.識別子))
            .max_width(矩形.width())
            .max_height(矩形.height())
            .min_scrolled_width(0.0)
            .min_scrolled_height(0.0)
            .auto_shrink([true, true])
            .show(中身, |中身| {
                // @external egui は、縦の棒が出る途中で中身の幅を端数にし、丸めの差だけ範囲を超えた中身にも横の棒を出す。幅いっぱいの部品が範囲を超えないよう、幅を整数へ切り下げる。
                中身.set_max_width(中身.available_width().floor());
                子を順に描画する(self.子一覧, 中身, 発行した応答)
            })
    }
}
