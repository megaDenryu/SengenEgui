//! タブの帯。枠の上端に、枠に置いたパネルの題名のタブを左から並べる（1つのタブの描き方は tab.rs）。
//! タブを押すと前に出したことを、ドラッグし始めるとドラッグを始めたことを、「×」を押すと閉じたことを知らせる。並べ方は書き換えない。
//! 帯の幅に入りきらないタブは帯の右端で切り取る。

use super::contents::パネルの中身List;
use super::tab::一つのタブ;
use crate::panel_layout::{パネルの識別子, 枠};

/// タブの帯の高さ。
pub(super) const タブの帯の高さ: f32 = 24.0;

/// タブの出来事とは、タブの帯の上で利用者がしたことの区別のことである。
pub(super) enum タブの出来事<P> {
    前に出した(P),
    閉じた(P),
    ドラッグを始めた(P, egui::Pos2),
}

/// タブの帯とは、1つの枠のタブを描くための、部品の識別子と、枠と、帯の矩形と、題名を探す中身の組のことである。
pub(super) struct タブの帯<'描画, M, P> {
    pub(super) 部品の識別子: egui::Id,
    pub(super) 枠: &'描画 枠<P>,
    pub(super) 矩形: egui::Rect,
    pub(super) 中身: &'描画 パネルの中身List<M, P>,
}

impl<M, P: パネルの識別子> タブの帯<'_, M, P> {
    /// 帯を描き、利用者がしたことを返す。
    pub(super) fn 描く(&self, ui: &egui::Ui) -> Vec<タブの出来事<P>> {
        let 描き手 = ui
            .painter()
            .with_clip_rect(self.矩形.intersect(ui.clip_rect()));
        描き手.rect_filled(self.矩形, 0.0, ui.visuals().faint_bg_color);
        let mut 左端 = self.矩形.left();
        let mut 出来事の並び = Vec::new();
        for パネル in self.枠.タブ() {
            let タブ = 一つのタブ {
                部品の識別子: self.部品の識別子,
                パネル,
                題名: self.中身.題名(パネル),
                前に出ている: self.枠.前のパネル() == Some(パネル),
                左端,
                帯の矩形: self.矩形,
            };
            let (出来事, 右端) = タブ.描く(ui, &描き手);
            出来事の並び.extend(出来事);
            左端 = 右端;
        }
        出来事の並び
    }
}
