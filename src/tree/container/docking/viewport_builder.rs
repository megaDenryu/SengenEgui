//! メインでないウインドウのビューポートの設定。位置と大きさは最初に開く1回だけ渡し、開いたことを egui の一時記憶へ覚える。
//! egui のバックエンドは前の設定と違う値を見ると OS のウインドウを動かす命令を出すため、毎回渡すと、利用者が動かしたウインドウを
//! 1フレーム古い並べ方の位置へ引き戻す。最小の大きさは木のどの枠も最小の長さを保つ大きさであり、木の形が変わったときだけ変わる。

use super::contents::パネルの中身List;
use crate::panel_layout::placement::最小の大きさ;
use crate::panel_layout::{パネルの識別子, メインでないウインドウ};

/// ビューポートの設定の作り方とは、1つのメインでないウインドウのビューポートの設定を作るための、部品の識別子と、ウインドウと、題名を探す中身の組のことである。
pub(super) struct ビューポートの設定の作り方<'描画, M, P> {
    pub(super) 部品の識別子: egui::Id,
    pub(super) ウインドウ: &'描画 メインでないウインドウ<P>,
    pub(super) 中身: &'描画 パネルの中身List<M, P>,
}

impl<M, P: パネルの識別子> ビューポートの設定の作り方<'_, M, P> {
    /// このフレームの設定。最初に開くフレームだけ、並べ方の位置と大きさを含める。
    pub(super) fn 作る(
        &self,
        eguiの本体: &egui::Context,
        識別子: egui::ViewportId,
    ) -> egui::ViewportBuilder {
        let 設定 = egui::ViewportBuilder::default()
            .with_title(self.中身.最初の枠の題名(self.ウインドウ.木()))
            .with_min_inner_size(最小の大きさ(self.ウインドウ.木()));
        let 開いた記録 = self.部品の識別子.with(("開いたビューポート", 識別子));
        let 開いたことがある = eguiの本体
            .data(|記憶域| 記憶域.get_temp::<bool>(開いた記録))
            .is_some();
        if 開いたことがある {
            return 設定;
        }
        eguiの本体.data_mut(|記憶域| 記憶域.insert_temp(開いた記録, true));
        let 位置と大きさ = self.ウインドウ.位置と大きさ();
        設定
            .with_position(位置と大きさ.外側の左上().eguiの位置へ渡す値())
            .with_inner_size(位置と大きさ.中の大きさ().eguiへ渡す値())
    }
}
