//! 1つのタブ。パネルの題名を描き、前に出ているタブを選択の色で、ポインタが乗った前に出ていないタブをポインタが乗った部品の色で塗り、題名の右に閉じるボタン「×」を描いて、押したことと、
//! ドラッグし始めたことと、「×」を押したことをタブの出来事にする。入力は帯の矩形の中だけで受け、帯から外れた部分は押せない。

use super::tab_color::{
    乗ったタブの塗り, 前に出ているタブの文字の色, 印の色
};
use super::tab_icon;
use super::tab_strip::{タブの出来事, タブの帯の高さ};
use crate::icon::アイコン;
use crate::panel_layout::パネルの識別子;
use crate::theme::押せる部品の上のカーソル;

const 題名の左右の空き: f32 = 8.0;
const 閉じるボタンの幅: f32 = 18.0;

/// 一つのタブとは、1つのタブを描くための、部品の識別子と、パネルと、題名と、題名の前のアイコンと、前に出ているかと、タブの左端と、タブを並べる帯の矩形の組のことである。
pub(super) struct 一つのタブ<'描画, P> {
    pub(super) 部品の識別子: egui::Id,
    pub(super) パネル: &'描画 P,
    pub(super) 題名: &'描画 str,
    pub(super) アイコン: Option<アイコン>,
    pub(super) 前に出ている: bool,
    pub(super) 左端: f32,
    pub(super) 帯の矩形: egui::Rect,
}

impl<P: パネルの識別子> 一つのタブ<'_, P> {
    /// タブを描き、タブの出来事と、タブの右端の位置を返す。
    pub(super) fn 描く(
        &self,
        ui: &egui::Ui,
        描き手: &egui::Painter,
    ) -> (Vec<タブの出来事<P>>, f32) {
        let (題名の幅, 地の場所) = self.題名を描く(ui, 描き手);
        let 題名の矩形 = egui::Rect::from_min_size(
            egui::pos2(self.左端, self.帯の矩形.top()),
            egui::vec2(題名の幅, タブの帯の高さ),
        );
        let 閉じる矩形 = egui::Rect::from_min_size(
            題名の矩形.right_top(),
            egui::vec2(閉じるボタンの幅, タブの帯の高さ),
        );
        let 押せる範囲 = |矩形: egui::Rect| 矩形.intersect(self.帯の矩形);
        let タブの反応 = ui.interact(
            押せる範囲(題名の矩形),
            self.部品の識別子.with(("タブ", self.パネル)),
            egui::Sense::click_and_drag(),
        );
        let 閉じるの反応 = ui.interact(
            押せる範囲(閉じる矩形),
            self.部品の識別子.with(("閉じる", self.パネル)),
            egui::Sense::click(),
        );
        self.アイコンを描く(ui, 描き手, &タブの反応);
        let 塗り = 乗ったタブの塗り {
            地の場所,
            帯の矩形: self.帯の矩形,
            前に出ている: self.前に出ている,
        };
        塗り.塗る(
            ui,
            描き手,
            題名の矩形.union(閉じる矩形),
            タブの反応.hovered() || 閉じるの反応.hovered(),
        );
        塗り.閉じるの地を塗る(ui, 描き手, 閉じる矩形, 閉じるの反応.hovered());
        押せる部品の上のカーソル::ポインタが乗っていればカーソルの形にする(ui, &閉じるの反応);
        let 閉じるの色 = 印の色(ui, self.前に出ている, 閉じるの反応.hovered());
        let 字 = egui::TextStyle::Body.resolve(ui.style());
        描き手.text(
            閉じる矩形.center(),
            egui::Align2::CENTER_CENTER,
            "×",
            字,
            閉じるの色,
        );
        let mut 出来事の並び = Vec::new();
        if let Some(押した点) = タブの反応
            .interact_pointer_pos()
            .filter(|_| タブの反応.drag_started())
        {
            出来事の並び.push(タブの出来事::ドラッグを始めた(
                self.パネル.clone(),
                押した点,
            ));
        } else if タブの反応.clicked() && !self.前に出ている {
            出来事の並び.push(タブの出来事::前に出した(self.パネル.clone()));
        }
        if 閉じるの反応.clicked() {
            出来事の並び.push(タブの出来事::閉じた(self.パネル.clone()));
        }
        (出来事の並び, 閉じる矩形.right())
    }

    /// 題名の前のアイコンを、題名の文字と同じ色で描く。前に出ているタブは強調色の上の文字色、そうでなければ弱い文字色で、ポインタが乗れば強い文字色にする。
    fn アイコンを描く(
        &self,
        ui: &egui::Ui,
        描き手: &egui::Painter,
        タブの反応: &egui::Response,
    ) {
        let Some(アイコン) = self.アイコン else {
            return;
        };
        let 色 = 印の色(ui, self.前に出ている, タブの反応.hovered());
        tab_icon::描く(
            ui,
            描き手,
            アイコン,
            self.左端 + 題名の左右の空き,
            self.帯の矩形.center().y,
            色,
        );
    }

    /// タブの地と題名を描き、閉じるボタンを除いたタブの幅と、地の図形の場所を返す。前に出ているタブは選択の色で塗る。
    /// 前に出ていないタブの地は、ポインタが乗ったと分かった後で塗れるように、題名より下に場所だけを取っておく。
    fn 題名を描く(
        &self,
        ui: &egui::Ui,
        描き手: &egui::Painter,
    ) -> (f32, egui::layers::ShapeIdx) {
        let 文字の色 = if self.前に出ている {
            前に出ているタブの文字の色(ui)
        } else {
            ui.visuals().text_color()
        };
        let 字 = egui::TextStyle::Body.resolve(ui.style());
        let 題名 = 描き手.layout_no_wrap(self.題名.to_owned(), 字, 文字の色);
        let アイコンの幅 = tab_icon::占める幅(ui, self.アイコン);
        let 幅 = アイコンの幅 + 題名.size().x + 題名の左右の空き * 2.0;
        let 地の場所 = 描き手.add(egui::Shape::Noop);
        if self.前に出ている {
            let タブの矩形 = egui::Rect::from_min_size(
                egui::pos2(self.左端, self.帯の矩形.top()),
                egui::vec2(幅 + 閉じるボタンの幅, タブの帯の高さ),
            );
            描き手.set(
                地の場所,
                egui::epaint::RectShape::filled(タブの矩形, 0.0, ui.visuals().selection.bg_fill),
            );
        }
        let 題名の左上 = egui::pos2(
            self.左端 + 題名の左右の空き + アイコンの幅,
            self.帯の矩形.center().y - 題名.size().y / 2.0,
        );
        描き手.galley(題名の左上, 題名, 文字の色);
        (幅, 地の場所)
    }
}
