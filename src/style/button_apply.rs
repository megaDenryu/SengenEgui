//! スタイルのボタンへの適用。ボタンの文字と縁の間の余白と、ボタンの面の塗り・枠線・角丸を、egui のボタンへ写す。
//! egui のボタンは文字と縁の間の余白を Ui の間隔の設定から読むため、余白はその設定を置き換えた内側の領域で描いて適用する。

use crate::measure::{画素, 縦横の論理画素};
use crate::style::スタイル;

impl スタイル {
    /// 背景色とホバーの背景色を除いたスタイルを返す。部品の描き手が面を描くとき、余白と文字の指定だけを egui へ渡すために使う。
    pub(crate) fn with背景色とホバーの背景色なし(self) -> スタイル {
        スタイル {
            背景色: None,
            背景色のテーマ指定: None,
            ホバーの背景色: None,
            ..self
        }
    }

    /// この装飾を適用した Ui の、ボタンの文字と縁の間の余白。装飾にボタンの内余白があればその値、無ければ Ui の `button_padding` である。
    /// `ボタンのスタイルを適用して描く` が内側の領域へ設定する余白と同じ値を、領域を作らずに読むために使う。
    pub(crate) fn calcボタンの内余白(&self, ui: &egui::Ui) -> 縦横の論理画素 {
        self.calcボタンの内余白または既定(縦横の論理画素::eguiの大きさから作る(
            ui.spacing().button_padding,
        ))
    }

    /// `calcボタンの内余白` を、描く Ui の既定の内余白を渡して計算する。Ui を持たない見積もりが使う。
    pub(crate) fn calcボタンの内余白または既定(
        &self,
        既定の内余白: 縦横の論理画素,
    ) -> 縦横の論理画素 {
        self.ボタンの内余白.unwrap_or(既定の内余白)
    }

    /// ボタンの内余白かホバーの背景色の指定があれば、それを適用した内側の領域で描き、無ければそのまま描く。
    /// 内側の領域だけの設定を置き換えるため、後に並ぶ部品の余白と色へは漏れない。
    /// ホバーの背景色があるときは、egui がボタンの状態ごとの面の色を見た目から読むことを使い、触っていないときの面を背景色に、
    /// マウスを乗せたときと押したときの面をホバーの背景色にする。
    pub(crate) fn ボタンのスタイルを適用して描く(
        &self,
        ui: &mut egui::Ui,
        描く: impl FnOnce(&mut egui::Ui) -> egui::Response,
    ) -> egui::Response {
        if self.ボタンの内余白.is_none() && self.ホバーの背景色.is_none() {
            return 描く(ui);
        }
        ui.scope(|内側| {
            let 余白 = self.calcボタンの内余白(内側);
            内側.spacing_mut().button_padding = 余白.eguiへ渡す値();
            self.ホバーの面を見た目へ書く(内側.visuals_mut());
            描く(内側)
        })
        .inner
    }

    fn ホバーの面を見た目へ書く(&self, 見た目: &mut egui::Visuals) {
        let Some(ホバーの色) = self.ホバーの背景色 else {
            return;
        };
        if let Some(色) = self.塗る色を取得する(見た目) {
            見た目.widgets.inactive.weak_bg_fill = 色;
        }
        for 状態 in [&mut 見た目.widgets.hovered, &mut 見た目.widgets.active] {
            状態.weak_bg_fill = ホバーの色;
        }
    }

    /// ボタンの面へ直接塗る背景色。ホバーの背景色があるときは、状態ごとの面の色（`ボタンのスタイルを適用して描く`）で塗るため None を返す。
    pub(crate) fn ボタンの直接の背景色(
        &self,
        見た目: &egui::Visuals,
    ) -> Option<egui::Color32> {
        match self.ホバーの背景色 {
            Some(_) => None,
            None => self.塗る色を取得する(見た目),
        }
    }

    /// 背景色・枠線色と枠線太さ・角丸の指定を、egui のボタンの面の塗り・枠線・角丸へ写す。指定の無い項目は egui の既定のまま残す。
    pub(crate) fn ボタンの枠を重ねる<'文字>(
        &self,
        元のボタン: egui::Button<'文字>,
        見た目: &egui::Visuals,
    ) -> egui::Button<'文字> {
        let mut ボタン = 元のボタン;
        if let Some(色) = self.ボタンの直接の背景色(見た目) {
            ボタン = ボタン.fill(色);
        }
        if let Some(色) = self.枠線の色を決める(見た目) {
            let 太さ = self.枠線太さ.unwrap_or(画素(1.0));
            ボタン = ボタン.stroke(egui::Stroke::new(太さ.eguiへ渡す値(), 色));
        }
        if let Some(丸み) = self.角丸 {
            ボタン = ボタン.corner_radius(egui::CornerRadius::same(丸み.eguiへ渡す値()));
        }
        ボタン
    }
}
