//! 閉じるボタン。タブの題名の右にある「×」の矩形と反応を持ち、「×」を描き、押したかを答える。

use super::tab_icon;
use crate::icon::アイコン;
use crate::theme::押せる部品の上のカーソル;
use crate::部品の描き手の差し替え::部品の状態;

/// 閉じるボタンの幅。
pub(super) const 閉じるボタンの幅: f32 = 18.0;
const 地の大きさ: f32 = 16.0;
const 地の角丸: f32 = 3.0;

/// 閉じるボタンとは、タブの題名の右に置く「×」の、矩形と反応の組のことである。
/// 押せる範囲は、タブを並べる帯の矩形の中だけである。
pub(super) struct 閉じるボタン {
    矩形: egui::Rect,
    反応: egui::Response,
}

impl 閉じるボタン {
    /// 題名の矩形の右に、閉じるボタンを置いて反応を得る。矩形のうち帯の矩形の中だけで、押したことを受ける。
    pub(super) fn 置く(
        ui: &egui::Ui,
        識別子: egui::Id,
        題名の矩形: egui::Rect,
        帯の矩形: egui::Rect,
    ) -> Self {
        let 矩形 = egui::Rect::from_min_size(
            題名の矩形.right_top(),
            egui::vec2(閉じるボタンの幅, 題名の矩形.height()),
        );
        let 反応 = ui.interact(矩形.intersect(帯の矩形), 識別子, egui::Sense::click());
        Self { 矩形, 反応 }
    }

    /// 閉じるボタンの反応。
    pub(super) fn 反応(&self) -> &egui::Response {
        &self.反応
    }

    /// 閉じるボタンの矩形。
    pub(super) fn 矩形(&self) -> egui::Rect {
        self.矩形
    }

    /// ポインタが閉じるボタンに乗っているか。範囲を限って部品の見た目を固定していれば、固定した状態の乗っているかも足す。
    pub(super) fn ポインタが乗っているか(&self) -> bool {
        部品の状態::from反応(&self.反応, false).乗っているか()
    }

    pub(super) fn 地の色(&self, ui: &egui::Ui) -> Option<egui::Color32> {
        self.ポインタが乗っているか()
            .then_some(ui.visuals().widgets.active.weak_bg_fill)
    }

    /// 閉じるボタンを押したか。
    pub(super) fn 押したか(&self) -> bool {
        self.反応.clicked()
    }

    /// 「×」を描く。ポインタが乗っていれば「×」の下に小さな地を塗り、カーソルを押せる形にする。地は帯の矩形で切り取る。
    /// アイコンを渡したときは、字の「×」の代わりに、矩形の中央へ本文の文字の大きさのアイコンを同じ印の色で描く。
    pub(super) fn 描く(
        &self,
        ui: &egui::Ui,
        描き手: &egui::Painter,
        帯の矩形: egui::Rect,
        印の色: egui::Color32,
        アイコン: Option<アイコン>,
    ) {
        if let Some(色) = self.地の色(ui) {
            let 地 = egui::Rect::from_center_size(
                self.矩形.center(),
                egui::vec2(地の大きさ, 地の大きさ),
            );
            描き手.rect_filled(地.intersect(帯の矩形), 地の角丸, 色);
        }
        押せる部品の上のカーソル::ポインタが乗っていればカーソルの形にする(ui, &self.反応);
        if let Some(アイコン) = アイコン {
            let 中心 = self.矩形.center();
            tab_icon::描く(
                ui,
                描き手,
                アイコン,
                中心.x - tab_icon::一辺(ui) / 2.0,
                中心.y,
                印の色,
            );
            return;
        }
        let フォント = egui::TextStyle::Body.resolve(ui.style());
        描き手.text(
            self.矩形.center(),
            egui::Align2::CENTER_CENTER,
            "×",
            フォント,
            印の色,
        );
    }
}
