//! スタイルのボタンへの適用。ボタンの文字と縁の間の余白と、ボタンの面の塗り・枠線・角丸を、egui のボタンへ写す。
//! egui のボタンは文字と縁の間の余白を Ui の間隔の設定から読むため、余白はその設定を置き換えた内側の領域で描いて当てる。

use crate::measure::画素;
use crate::style::スタイル;

impl スタイル {
    /// ボタンの内余白の指定があれば、その余白を当てた内側の領域で描き、無ければそのまま描く。
    /// 内側の領域だけの設定を置き換えるため、後に並ぶ部品の余白へは漏れない。
    pub(crate) fn ボタンの内余白を当てて描く(
        &self,
        ui: &mut egui::Ui,
        描く: impl FnOnce(&mut egui::Ui) -> egui::Response,
    ) -> egui::Response {
        let Some(余白) = self.ボタンの内余白 else {
            return 描く(ui);
        };
        ui.scope(|内側| {
            内側.spacing_mut().button_padding = 余白.eguiへ渡す値();
            描く(内側)
        })
        .inner
    }

    /// 背景色・枠線色と枠線太さ・角丸の指定を、egui のボタンの面の塗り・枠線・角丸へ写す。指定の無い項目は egui の既定のまま残す。
    pub(crate) fn ボタンの枠を重ねる<'文字>(
        &self,
        元のボタン: egui::Button<'文字>,
        見た目: &egui::Visuals,
    ) -> egui::Button<'文字> {
        let mut ボタン = 元のボタン;
        if let Some(色) = self.背景色 {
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
