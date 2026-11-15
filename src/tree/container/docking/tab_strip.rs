//! タブの帯。枠の上端に、枠に置いたパネルの題名のタブを左から並べる（1つのタブの描き方は tab.rs）。
//! タブを押すと前に出したことを、ドラッグし始めるとドラッグを始めたことを、「×」を押すと閉じたことを知らせる。並べ方は書き換えない。
//! 候補を渡したときは、最後のタブの直後に「+」を置く。帯の幅に入りきらないタブは、「+」が帯の右端に収まるように切り取る。

use super::contents::パネルの中身List;
use super::tab::一つのタブ;
use super::title_bar::{空きでウインドウを動かす, 題の帯の役};
use super::window_buttons::ウインドウのボタンを描く;
use super::タブを足すメニュー::{タブを足す一覧を描く, 候補を作る関数};
use crate::panel_layout::{パネルの識別子, 枠};

/// タブの帯の高さ。
pub(super) const タブの帯の高さ: f32 = 24.0;

const タブを足すボタンの幅: f32 = 24.0;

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
    pub(super) 候補を作る: Option<&'描画 候補を作る関数<M, P>>,
    pub(super) 題の帯の役: 題の帯の役,
}

impl<M, P: パネルの識別子> タブの帯<'_, M, P> {
    /// 帯を描き、利用者がしたことを返す。
    pub(super) fn 描く(
        &self,
        ui: &mut egui::Ui,
        発行した応答: &mut Vec<M>,
    ) -> Vec<タブの出来事<P>> {
        let 描き手 = ui
            .painter()
            .with_clip_rect(self.矩形.intersect(ui.clip_rect()));
        描き手.rect_filled(self.矩形, 0.0, ui.visuals().faint_bg_color);
        let mut タブの矩形 = self.矩形;
        let ボタンの幅 = self.題の帯の役.ボタンの幅();
        if ボタンの幅 > 0.0 {
            タブの矩形.max.x = (self.矩形.right() - ボタンの幅).max(self.矩形.left());
            let ボタンの矩形 =
                egui::Rect::from_min_max(タブの矩形.right_top(), self.矩形.right_bottom());
            ウインドウのボタンを描く(
                ui,
                self.部品の識別子.with("ウインドウのボタン"),
                ボタンの矩形,
            );
        }
        let 足す候補 = self.候補を作る.zip(self.枠.前のパネル());
        if 足す候補.is_some() {
            タブの矩形.max.x = (タブの矩形.right() - タブを足すボタンの幅).max(self.矩形.left());
        }
        let 描き手 = 描き手.with_clip_rect(タブの矩形.intersect(ui.clip_rect()));
        let mut 左端 = self.矩形.left();
        let mut 出来事の並び = Vec::new();
        for パネル in self.枠.タブ() {
            let タブ = 一つのタブ {
                部品の識別子: self.部品の識別子,
                パネル,
                題名: self.中身.題名(パネル),
                アイコン: self.中身.アイコン(パネル),
                前に出ている: self.枠.前のパネル() == Some(パネル),
                左端,
                帯の矩形: タブの矩形,
            };
            let (出来事, 右端) = タブ.描く(ui, &描き手);
            出来事の並び.extend(出来事);
            左端 = 右端.min(タブの矩形.right());
        }
        if let Some((候補を作る, 前のパネル)) = 足す候補 {
            let ボタンの矩形 = egui::Rect::from_min_size(
                egui::pos2(左端, self.矩形.top()),
                egui::vec2(タブを足すボタンの幅, タブの帯の高さ),
            );
            タブを足す一覧を描く(
                ui,
                self.部品の識別子.with(("タブを足す", 前のパネル)),
                ボタンの矩形,
                候補を作る(前のパネル),
                発行した応答,
            );
            左端 = ボタンの矩形.right();
        }
        if self.題の帯の役 != 題の帯の役::無い {
            let 空き = egui::Rect::from_min_max(
                egui::pos2(左端, self.矩形.top()),
                egui::pos2(
                    self.矩形.right() - self.題の帯の役.ボタンの幅(),
                    self.矩形.bottom(),
                ),
            );
            空きでウインドウを動かす(
                ui,
                self.部品の識別子
                    .with(("題の帯の空き", self.枠.前のパネル())),
                空き,
            );
        }
        出来事の並び
    }
}
