//! 1つのタブ。パネルの題名とアイコンと、題名の右の閉じるボタン「×」を描いて、押したことと、
//! ドラッグし始めたことと、「×」を押したことをタブの出来事にし、枠の描き手がタブの地を塗るための置いたタブを返す。
//! タブの地は塗らない（枠の描き手が塗る）。題名と印の色は枠の描き手が決める（色の聞き方は tab_color.rs）。入力は帯の矩形の中だけで受け、帯から外れた部分は押せない。

use std::sync::Arc;

use super::tab_icon;
use super::tab_strip::タブの出来事;
use super::枠の寸法def::枠の寸法;
use super::枠の描き手def::枠の描き手;
use super::置いたタブdef::置いたタブ;
use crate::icon::アイコン;
use crate::panel_layout::パネルの識別子;
use crate::theme::押せる部品の上のカーソル;

const 閉じるボタンの幅: f32 = 18.0;

/// 一つのタブとは、1つのタブを描くための、部品の識別子と、枠の寸法と、色を決める枠の描き手と、パネルと、題名と、題名の前のアイコンと、前に出ているかと、タブの左端と、タブを並べる帯の矩形の組のことである。
pub(super) struct 一つのタブ<'描画, P> {
    pub(super) 部品の識別子: egui::Id,
    pub(super) 寸法: 枠の寸法,
    pub(super) 枠の描き手: &'描画 dyn 枠の描き手<P>,
    pub(super) パネル: &'描画 P,
    pub(super) 題名: &'描画 str,
    pub(super) アイコン: Option<アイコン>,
    pub(super) 前に出ているか: bool,
    pub(super) 左端: f32,
    pub(super) 帯の矩形: egui::Rect,
}

/// タブの描画結果とは、1つのタブを描いて得た、タブの出来事と、タブの右端の位置と、枠の描き手へ渡す置いたタブの組のことである。
pub(super) struct タブの描画結果<'描画, P> {
    pub(super) 出来事list: Vec<タブの出来事<P>>,
    pub(super) 右端: f32,
    pub(super) 置いたタブ: 置いたタブ<'描画, P>,
}

impl<'描画, P: パネルの識別子> 一つのタブ<'描画, P> {
    /// タブの題名とアイコンと「×」を描き、タブの出来事と、タブの右端の位置と、置いたタブを返す。タブの地は塗らない。
    pub(super) fn 描く(
        &self,
        ui: &egui::Ui,
        描き手: &egui::Painter,
    ) -> タブの描画結果<'描画, P> {
        let 高さ = self.寸法.タブバーの高さ().eguiへ渡す値();
        let 題名 = self.題名を配置する(ui, 描き手);
        let アイコンの幅 = tab_icon::占める幅(ui, self.アイコン);
        let 題名の矩形 = egui::Rect::from_min_size(
            egui::pos2(self.左端, self.帯の矩形.top()),
            egui::vec2(self.閉じるボタンを除いた幅(アイコンの幅, &題名), 高さ),
        );
        let 閉じるボタンの矩形 =
            egui::Rect::from_min_size(題名の矩形.right_top(), egui::vec2(閉じるボタンの幅, 高さ));
        let タブの反応 = self.押せる範囲で反応を得る(
            ui,
            題名の矩形,
            "タブ",
            egui::Sense::click_and_drag(),
        );
        let 閉じるボタンの反応 = self.押せる範囲で反応を得る(
            ui,
            閉じるボタンの矩形,
            "閉じる",
            egui::Sense::click(),
        );
        self.題名を描く(ui, 描き手, 題名, アイコンの幅, &タブの反応);
        self.アイコンを描く(ui, 描き手, &タブの反応);
        self.閉じるボタンを描く(ui, 描き手, 閉じるボタンの矩形, &閉じるボタンの反応);
        タブの描画結果 {
            出来事list: self.calc出来事list(&タブの反応, &閉じるボタンの反応),
            右端: 閉じるボタンの矩形.right(),
            置いたタブ: 置いたタブ {
                パネル: self.パネル,
                矩形: 題名の矩形
                    .union(閉じるボタンの矩形)
                    .intersect(self.帯の矩形),
                ポインタが乗っているか: タブの反応.hovered()
                    || 閉じるボタンの反応.hovered(),
            },
        }
    }

    /// 題名を折り返さずに配置する。文字の色は、ポインタが乗っているかが分かる後で決めるため、色の未定を表す値で配置する。
    fn 題名を配置する(&self, ui: &egui::Ui, 描き手: &egui::Painter) -> Arc<egui::Galley> {
        let フォント = egui::TextStyle::Body.resolve(ui.style());
        描き手.layout_no_wrap(self.題名.to_owned(), フォント, egui::Color32::PLACEHOLDER)
    }

    /// 閉じるボタンを除いたタブの幅。アイコンの幅と、題名の幅と、題名の左の空きと右の空きの和である。
    fn 閉じるボタンを除いた幅(
        &self, アイコンの幅: f32, 題名: &egui::Galley
    ) -> f32 {
        self.寸法.題名の左の空き().eguiへ渡す値()
            + アイコンの幅
            + 題名.size().x
            + self.寸法.題名の右の空き().eguiへ渡す値()
    }

    /// 矩形のうち帯の矩形の中だけで、押したこととドラッグを受ける。帯から外れた部分は押せない。
    fn 押せる範囲で反応を得る(
        &self,
        ui: &egui::Ui,
        矩形: egui::Rect,
        名前: &str,
        感じる操作: egui::Sense,
    ) -> egui::Response {
        ui.interact(
            矩形.intersect(self.帯の矩形),
            self.部品の識別子.with((名前, self.パネル)),
            感じる操作,
        )
    }

    /// 題名を、枠の描き手が決めた色で描く。
    fn 題名を描く(
        &self,
        ui: &egui::Ui,
        描き手: &egui::Painter,
        題名: Arc<egui::Galley>,
        アイコンの幅: f32,
        タブの反応: &egui::Response,
    ) {
        let 色 = self.題名の色(ui, タブの反応.hovered());
        let 左上 = egui::pos2(
            self.左端 + self.寸法.題名の左の空き().eguiへ渡す値() + アイコンの幅,
            self.帯の矩形.center().y - 題名.size().y / 2.0,
        );
        描き手.galley(左上, 題名, 色);
    }

    /// 題名の前のアイコンを、枠の描き手が決めた印の色で描く。
    fn アイコンを描く(
        &self,
        ui: &egui::Ui,
        描き手: &egui::Painter,
        タブの反応: &egui::Response,
    ) {
        let Some(アイコン) = self.アイコン else {
            return;
        };
        tab_icon::描く(
            ui,
            描き手,
            アイコン,
            self.左端 + self.寸法.題名の左の空き().eguiへ渡す値(),
            self.帯の矩形.center().y,
            self.印の色(ui, タブの反応.hovered()),
        );
    }

    /// 閉じるボタン「×」を描く。ポインタが乗っていれば「×」の下に小さな地を塗り、カーソルを押せる形にする。
    fn 閉じるボタンを描く(
        &self,
        ui: &egui::Ui,
        描き手: &egui::Painter,
        閉じるボタンの矩形: egui::Rect,
        閉じるボタンの反応: &egui::Response,
    ) {
        self.閉じるボタンの地を塗る(
            ui,
            描き手,
            閉じるボタンの矩形,
            閉じるボタンの反応.hovered(),
        );
        押せる部品の上のカーソル::ポインタが乗っていればカーソルの形にする(ui, 閉じるボタンの反応);
        let フォント = egui::TextStyle::Body.resolve(ui.style());
        描き手.text(
            閉じるボタンの矩形.center(),
            egui::Align2::CENTER_CENTER,
            "×",
            フォント,
            self.印の色(ui, 閉じるボタンの反応.hovered()),
        );
    }

    /// タブと閉じるボタンの反応から、タブの出来事を作る。ドラッグを始めたときは、前に出す出来事を作らない。
    fn calc出来事list(
        &self,
        タブの反応: &egui::Response,
        閉じるボタンの反応: &egui::Response,
    ) -> Vec<タブの出来事<P>> {
        let mut 出来事list = Vec::new();
        if let Some(押した点) = タブの反応
            .interact_pointer_pos()
            .filter(|_| タブの反応.drag_started())
        {
            出来事list.push(タブの出来事::ドラッグを始めた(
                self.パネル.clone(),
                押した点,
            ));
        } else if タブの反応.clicked() && !self.前に出ているか {
            出来事list.push(タブの出来事::前に出した(self.パネル.clone()));
        }
        if 閉じるボタンの反応.clicked() {
            出来事list.push(タブの出来事::閉じた(self.パネル.clone()));
        }
        出来事list
    }
}
