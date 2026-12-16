//! 1つのウインドウの枠を描く工程。使える領域の全体へ枠の木を置き、各枠を描き（frame_view.rs）、枠と枠の境のドラッグを受け、
//! タブのドラッグを進める。利用者の操作は並べ方の操作として返し、並べ方は書き換えない。
//! 描いた枠の矩形はウインドウの枠の記憶として一時記憶へ置き、ほかのウインドウでタブを放したときの判定に使わせる。

use super::border::境のドラッグから操作を作る;
use super::contents::パネルの中身List;
use super::drag_drop::タブのドラッグの進め方;
use super::frame_memory::ウインドウの枠の記憶;
use super::frame_view::枠の描き方;
use super::screen_place::ビューポートの置き場所;
use super::tab_strip::タブの帯の指定;
use super::title_bar::{メインのウインドウの題の帯, 題の帯の役};
use super::window_edge::縁で大きさを変える;
use super::タブを足すメニュー::タブを足す候補;
use super::枠の描き手def::枠の描き手;
use crate::panel_layout::placement::木の配置;
use crate::panel_layout::{
    ウインドウの識別子, パネルの並べ方, パネルの識別子, 並べ方の操作
};

/// ウインドウの矩形の取り方とは、タブを放した点がそのウインドウの中かを判定する矩形を、何から取るかの区別のことである。
#[derive(Clone, Copy)]
pub(super) enum ウインドウの矩形の取り方 {
    /// OS のウインドウ1つを占めるビューポートの全体。メニューバーなどの上で放しても、ウインドウの中として扱う。
    ビューポートの全体,
    /// パネルを並べる領域だけ。OS のウインドウを開けず、ほかのウインドウの中へ重ねて描くときに使う。
    パネルを並べる領域,
}

/// 一つのウインドウの描き方とは、1つのウインドウの枠を描くための、部品の識別子と、並べ方と、描くウインドウと、パネルの中身と、ウインドウの矩形の取り方の組のことである。
pub(super) struct 一つのウインドウの描き方<'描画, M, P> {
    pub(super) 部品の識別子: egui::Id,
    pub(super) 並べ方: &'描画 パネルの並べ方<P>,
    pub(super) ウインドウ: ウインドウの識別子,
    pub(super) 中身: &'描画 パネルの中身List<M, P>,
    pub(super) タブを足す候補: &'描画 タブを足す候補<M, P>,
    pub(super) 帯の指定: タブの帯の指定,
    pub(super) 矩形の取り方: ウインドウの矩形の取り方,
    pub(super) 題の帯: メインのウインドウの題の帯,
    pub(super) 描き手: &'描画 dyn 枠の描き手<P>,
}

impl<M: Clone, P: パネルの識別子> 一つのウインドウの描き方<'_, M, P> {
    /// 使える領域の全体へ枠を描き、領域の反応と、利用者の操作から作った並べ方の操作を返す。中身が発した応答は引数へ積む。
    pub(super) fn 描く(
        &self,
        ui: &mut egui::Ui,
        発行した応答: &mut Vec<M>,
    ) -> (egui::Response, Vec<並べ方の操作<P>>) {
        let 領域 = ui.available_rect_before_wrap();
        let 反応 = ui.allocate_rect(領域, egui::Sense::hover());
        let 置き場所 = ビューポートの置き場所::from今のビューポート(ui.ctx());
        let mut 操作の並び = Vec::new();
        let mut 枠の並び = Vec::new();
        if let Some(木) = self.並べ方.ウインドウの木(self.ウインドウ) {
            let 配置 = 木の配置::from木と矩形(木, 領域);
            for 置いた in &配置.枠の並び {
                let 描き方 = 枠の描き方 {
                    部品の識別子: self.部品の識別子,
                    ウインドウ: self.ウインドウ,
                    置き場所,
                    置いた,
                    中身: self.中身,
                    タブを足す候補: self.タブを足す候補,
                    帯の指定: self.帯の指定.clone(),
                    題の帯の役: 題の帯の役::from枠の矩形(
                        self.題の帯,
                        self.ウインドウ,
                        置いた.矩形,
                        ui.ctx().screen_rect(),
                    ),
                    描き手: self.描き手,
                };
                操作の並び.extend(描き方.描く(ui, 発行した応答));
                if let Some(前のパネル) = 置いた.枠.前のパネル() {
                    枠の並び.push((前のパネル.clone(), 置いた.矩形));
                }
            }
            操作の並び.extend(境のドラッグから操作を作る(
                ui,
                self.部品の識別子,
                self.ウインドウ,
                &配置.境の並び,
            ));
        }
        if self.題の帯 == メインのウインドウの題の帯::タブの帯が兼ねる
            && self.ウインドウ == ウインドウの識別子::メイン
        {
            縁で大きさを変える(
                ui,
                self.部品の識別子.with("メインのウインドウの縁"),
                ui.ctx().screen_rect(),
            );
        }
        let ウインドウの矩形 = match self.矩形の取り方 {
            ウインドウの矩形の取り方::ビューポートの全体 => {
                ui.ctx().screen_rect()
            }
            ウインドウの矩形の取り方::パネルを並べる領域 => 領域,
        };
        let Some(置き場所) = 置き場所 else {
            ウインドウの枠の記憶::<P>::一時記憶から消す(
                ui.ctx(),
                self.部品の識別子,
                self.ウインドウ,
            );
            return (反応, 操作の並び);
        };
        let 記憶 = ウインドウの枠の記憶 {
            置き場所,
            ウインドウの矩形,
            領域の矩形: 領域,
            枠の並び,
        };
        記憶.一時記憶へ置く(ui.ctx(), self.部品の識別子, self.ウインドウ);
        let 進め方 = タブのドラッグの進め方 {
            部品の識別子: self.部品の識別子,
            並べ方: self.並べ方,
            ウインドウ: self.ウインドウ,
        };
        操作の並び.extend(進め方.進める(ui, 置き場所));
        (反応, 操作の並び)
    }
}
