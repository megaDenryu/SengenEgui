//! 1つの枠を描く工程。前に出しているパネルの中身とタブの帯と縁の線を描き、タブの出来事を並べ方の操作にする。
//! タブのドラッグを始めたことは操作にせず、タブのドラッグの記憶へ置く。ドラッグを放したときの操作はドラッグを進める工程が作る。

use super::contents::パネルの中身List;
use super::drag_memory::タブのドラッグ;
use super::screen_place::ビューポートの置き場所;
use super::tab_strip::{タブの出来事, タブの帯, タブの帯の高さ};
use super::title_bar::題の帯の役;
use super::タブを足すメニュー::候補を作る関数;
use crate::panel_layout::placement::置いた枠;
use crate::panel_layout::{ウインドウの識別子, パネルの識別子, 並べ方の操作};

/// 枠の描き方とは、1つの枠を描くための、部品の識別子と、枠のあるウインドウとその置き場所と、置いた枠と、パネルの中身の組のことである。
/// 置き場所の分からないウインドウ（最小化中など）では、タブのドラッグを始めない。
pub(super) struct 枠の描き方<'描画, M, P> {
    pub(super) 部品の識別子: egui::Id,
    pub(super) ウインドウ: ウインドウの識別子,
    pub(super) 置き場所: Option<ビューポートの置き場所>,
    pub(super) 置いた: &'描画 置いた枠<'描画, P>,
    pub(super) 中身: &'描画 パネルの中身List<M, P>,
    pub(super) 候補を作る: Option<&'描画 候補を作る関数<M, P>>,
    pub(super) 題の帯の役: 題の帯の役,
}

impl<M: Clone, P: パネルの識別子> 枠の描き方<'_, M, P> {
    /// 枠を描き、タブの操作から作った並べ方の操作を返す。中身が発した応答は引数へ積む。
    pub(super) fn 描く(
        &self,
        ui: &mut egui::Ui,
        発行した応答: &mut Vec<M>,
    ) -> Vec<並べ方の操作<P>> {
        let 枠の矩形 = self.置いた.矩形;
        let (帯の矩形, 中身の矩形) =
            枠の矩形.split_top_bottom_at_y(枠の矩形.top() + タブの帯の高さ);
        if let Some(中身) = self
            .置いた
            .枠
            .前のパネル()
            .and_then(|パネル| self.中身.find(パネル))
        {
            中身.描く(ui, 中身の矩形, 発行した応答);
        }
        let 帯 = タブの帯 {
            部品の識別子: self.部品の識別子,
            枠: self.置いた.枠,
            矩形: 帯の矩形,
            中身: self.中身,
            候補を作る: self.候補を作る,
            題の帯の役: self.題の帯の役,
        };
        let 出来事の並び = 帯.描く(ui, 発行した応答);
        let 縁の線 = ui.visuals().widgets.noninteractive.bg_stroke;
        ui.painter()
            .rect_stroke(枠の矩形, 0.0, 縁の線, egui::StrokeKind::Inside);
        let mut 操作の並び = Vec::new();
        for 出来事 in 出来事の並び {
            match 出来事 {
                タブの出来事::前に出した(パネル) => {
                    操作の並び.push(並べ方の操作::前に出す(パネル))
                }
                タブの出来事::閉じた(パネル) => {
                    操作の並び.push(並べ方の操作::パネルを閉じる(パネル))
                }
                タブの出来事::ドラッグを始めた(パネル, 点) => {
                    self.ドラッグを始める(ui.ctx(), パネル, 点)
                }
            }
        }
        操作の並び
    }

    /// タブのドラッグを始めたことを、押した点の画面の点と、元の枠の大きさとともに記憶へ置く。
    fn ドラッグを始める(
        &self, eguiの本体: &egui::Context, パネル: P, 位置: egui::Pos2
    ) {
        let Some(置き場所) = self.置き場所 else {
            return;
        };
        let ドラッグ = タブのドラッグ {
            パネル,
            元のウインドウ: self.ウインドウ,
            元の置き場所: 置き場所,
            元の枠の大きさ: self.置いた.矩形.size(),
            画面の点: 置き場所.to画面の点(位置),
        };
        ドラッグ.一時記憶へ置く(eguiの本体, self.部品の識別子);
    }
}
