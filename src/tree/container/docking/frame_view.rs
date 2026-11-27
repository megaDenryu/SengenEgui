//! 1つの枠を描く工程。中身を描く前に枠の描き手の下の層の場所を取り、前に出しているパネルの中身とタブの帯を描いた後、
//! 枠の描き手の図形を下の層へ入れ、上の層を足す。タブの出来事を並べ方の操作にする。
//! タブのドラッグを始めたことは操作にせず、タブのドラッグの記憶へ置く。ドラッグを放したときの操作はドラッグを進める工程が作る。

use super::contents::{パネルの中身List, 中身の見せ方};
use super::drag_memory::タブのドラッグ;
use super::screen_place::ビューポートの置き場所;
use super::tab_strip::{タブの出来事, タブの帯, タブバーの描画結果};
use super::title_bar::題の帯の役;
use super::タブを足すメニュー::候補を作る関数;
use super::枠の寸法def::枠の寸法;
use super::枠の描き手def::枠の描き手;
use super::枠を描く材料def::枠を描く材料;
use crate::measure::拡大率;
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
    pub(super) 描き手: &'描画 dyn 枠の描き手<P>,
}

impl<'描画, M: Clone, P: パネルの識別子> 枠の描き方<'描画, M, P> {
    /// 枠を描き、タブの操作から作った並べ方の操作を返す。中身が発した応答は引数へ積む。
    pub(super) fn 描く(
        &self,
        ui: &mut egui::Ui,
        発行した応答: &mut Vec<M>,
    ) -> Vec<並べ方の操作<P>> {
        let 寸法 = self.描き手.枠の寸法();
        let 枠の矩形 = self.置いた.矩形;
        let (帯の矩形, 中身の矩形) = 寸法.calcタブバーと中身の矩形(枠の矩形);
        let 前のパネルの中身 = self
            .置いた
            .枠
            .前のパネル()
            .and_then(|パネル| self.中身.find(パネル));
        let 枠を描く先 = ui
            .painter()
            .with_clip_rect(枠の矩形.intersect(ui.clip_rect()));
        let 下の図形の場所 = 枠を描く先.add(egui::Shape::Noop);
        if let Some(中身) = 前のパネルの中身 {
            中身.描く(ui, 中身の矩形, 発行した応答);
        }
        let タブバーの描画結果 = self.タブバーを描く(ui, 寸法, 帯の矩形, 発行した応答);
        let 材料 = 枠を描く材料 {
            枠の矩形,
            タブバーの矩形: 帯の矩形,
            前のタブ: タブバーの描画結果.前のタブ,
            奥のタブlist: タブバーの描画結果.奥のタブlist,
            前のパネル: self.置いた.枠.前のパネル(),
            中身の矩形,
            中身の地を塗るか: 前のパネルの中身.is_some_and(|中身| {
                中身.見せ方 == 中身の見せ方::地を塗ってスクロールする
            }),
            見た目: ui.visuals(),
            拡大率: 拡大率::範囲外なら等倍にして生成する(
                ui.ctx().pixels_per_point(),
            ),
        };
        self.描き手の図形を足す(&枠を描く先, 下の図形の場所, &材料);
        タブバーの描画結果
            .出来事list
            .into_iter()
            .filter_map(|出来事| self.出来事を操作にする(ui.ctx(), 出来事))
            .collect()
    }

    /// タブの帯を描き、タブバーの描画結果を返す。
    fn タブバーを描く(
        &self,
        ui: &mut egui::Ui,
        寸法: 枠の寸法,
        帯の矩形: egui::Rect,
        発行した応答: &mut Vec<M>,
    ) -> タブバーの描画結果<'描画, P> {
        let 帯 = タブの帯 {
            部品の識別子: self.部品の識別子,
            寸法,
            枠の描き手: self.描き手,
            枠: self.置いた.枠,
            矩形: 帯の矩形,
            中身: self.中身,
            候補を作る: self.候補を作る,
            題の帯の役: self.題の帯の役,
        };
        帯.描く(ui, 発行した応答)
    }

    /// 枠の描き手の図形を、中身より下の場所へ入れ、中身より上へ足す。
    fn 描き手の図形を足す(
        &self,
        枠を描く先: &egui::Painter,
        下の図形の場所: egui::layers::ShapeIdx,
        材料: &枠を描く材料<'_, P>,
    ) {
        let mut 下のeguiの図形list = Vec::new();
        self.描き手.中身の下に描く(材料, &mut 下のeguiの図形list);
        枠を描く先.set(下の図形の場所, egui::Shape::Vec(下のeguiの図形list));
        let mut 上のeguiの図形list = Vec::new();
        self.描き手.中身の上に描く(材料, &mut 上のeguiの図形list);
        枠を描く先.extend(上のeguiの図形list);
    }

    /// タブの出来事を並べ方の操作にする。ドラッグを始めたことは操作にせず、記憶へ置く。
    fn 出来事を操作にする(
        &self,
        eguiの本体: &egui::Context,
        出来事: タブの出来事<P>,
    ) -> Option<並べ方の操作<P>> {
        match 出来事 {
            タブの出来事::前に出した(パネル) => Some(並べ方の操作::前に出す(パネル)),
            タブの出来事::閉じた(パネル) => Some(並べ方の操作::パネルを閉じる(パネル)),
            タブの出来事::ドラッグを始めた(パネル, 点) => {
                self.ドラッグを始める(eguiの本体, パネル, 点);
                None
            }
        }
    }

    /// タブのドラッグを始めたことを、押した位置と、元の枠の大きさとともに記憶へ置く。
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
