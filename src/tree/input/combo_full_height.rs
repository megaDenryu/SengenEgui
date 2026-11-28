//! 検索つき選択欄の、絞り込む前の全項目を並べたときの高さの記憶。
//! 絞り込みで項目が減っても一覧の高さを変えないために、全項目を並べたときの高さを egui の一時記憶へ置き、スクロール領域をその高さで固定する。
//! 項目が減って一覧が縮むと、egui が覚える一覧の大きさも縮み、絞り込みを消しても一覧が元の高さへ戻らないためである。

use super::combo_size_key::開いた一覧の鍵;

/// 全項目の高さの記憶とは、検索つき選択欄の1つの鍵に対して、全項目を並べたときの高さを置く egui の一時記憶の場所のことである。
pub(super) struct 全項目の高さの記憶(egui::Id);

impl 全項目の高さの記憶 {
    /// 開いた一覧の鍵から、記憶の場所を作る。
    pub(super) fn from開いた一覧の鍵(鍵: &開いた一覧の鍵) -> Self {
        Self(鍵.eguiへ渡す値().with("全項目の高さ"))
    }

    /// 前に測った全項目の高さ。まだ測っていなければ None である。
    pub(super) fn 測った高さ(&self, ui: &egui::Ui) -> Option<f32> {
        ui.data(|記憶域| 記憶域.get_temp::<f32>(self.0))
    }

    /// 全項目を並べたときの高さを置く。
    pub(super) fn set測った高さ(&self, ui: &egui::Ui, 高さ: f32) {
        ui.data_mut(|記憶域| 記憶域.insert_temp(self.0, 高さ));
    }

    /// 縦にスクロールする領域へ中身を描く。領域の高さは、測った全項目の高さと上限の小さい方で固定し、中身が絞り込みで減っても縮めない。
    /// まだ測っていなければ上限で描く。絞り込んでいない間に、全項目の高さを測り直す。egui が覚えた領域の大きさより高くしても、領域は指定した高さになる。
    pub(super) fn スクロール領域を描く<R>(
        &self,
        ui: &mut egui::Ui,
        上限: f32,
        絞り込み中か: bool,
        中身: impl FnOnce(&mut egui::Ui) -> R,
    ) -> R {
        let 高さ = self.測った高さ(ui).map_or(上限, |測った| 測った.min(上限));
        let 出力 = egui::ScrollArea::vertical()
            .max_height(高さ)
            .min_scrolled_height(高さ)
            .auto_shrink([true, false])
            .show(ui, 中身);
        if !絞り込み中か {
            self.set測った高さ(ui, 出力.content_size.y);
        }
        出力.inner
    }
}
