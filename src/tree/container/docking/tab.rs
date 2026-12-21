//! 1つのタブ。パネルの題名とアイコンと、題名の右の閉じるボタン「×」を描いて、押したことと、
//! ドラッグし始めたことと、「×」を押したことをタブの出来事にし、枠の描き手がタブの地を塗るための置いたタブを返す。
//! タブの地は塗らない（枠の描き手が塗る）。題名と印の色は枠の描き手が決める（色の聞き方は tab_color.rs）。
//! タブは、入力を帯の矩形の中だけで受け、帯から外れた部分は押せない。

use std::sync::Arc;

use super::tab_icon;
use super::tab_strip::タブの出来事;
use super::枠の寸法def::枠の寸法;
use super::枠の描き手def::枠の描き手;
use super::置いたタブdef::置いたタブ;
use super::閉じるボタンdef::{閉じるボタン, 閉じるボタンの幅};
use crate::icon::アイコン;
use crate::panel_layout::パネルの識別子;
use crate::tree::読み上げの名前def::読み上げの名前;
use crate::部品の描き手の差し替え::部品の状態;

/// 一つのタブとは、1つのタブを描くための、部品の識別子と、寸法と色を決める枠の描き手と、パネルと、題名と、題名の前のアイコンと、「×」の代わりに描くアイコンと、「×」の説明と、前に出ているかと、タブの左端と、タブを並べる帯の矩形の組のことである。
pub(super) struct 一つのタブ<'描画, P> {
    pub(super) 部品の識別子: egui::Id,
    pub(super) 枠の描き手: &'描画 dyn 枠の描き手<P>,
    pub(super) パネル: &'描画 P,
    pub(super) 題名: &'描画 str,
    pub(super) アイコン: Option<アイコン>,
    pub(super) 閉じる印のアイコン: Option<アイコン>,
    pub(super) 閉じる印の説明: Option<Arc<str>>,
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
        let 高さ = self.寸法().タブバーの高さ().eguiへ渡す値();
        let 題名 = self.題名を配置する(ui, 描き手);
        let アイコンの幅 = tab_icon::占める幅(ui, self.アイコン);
        let 題名の矩形 = egui::Rect::from_min_size(
            egui::pos2(self.左端, self.帯の矩形.top()),
            egui::vec2(self.閉じるボタンを除いた幅(アイコンの幅, &題名), 高さ),
        );
        let タブの反応 = self.押せる範囲で反応を得る(
            ui,
            題名の矩形,
            "タブ",
            egui::Sense::click_and_drag(),
        );
        let 閉じるボタン = 閉じるボタン::置く(
            ui,
            self.部品の識別子.with(("閉じる", self.パネル)),
            題名の矩形,
            self.帯の矩形,
        );
        読み上げの名前::新規(self.題名).反応へ付ける(&タブの反応, egui::WidgetType::Button);
        読み上げの名前::新規(format!("{}を閉じる", self.題名))
            .反応へ付ける(閉じるボタン.反応(), egui::WidgetType::Button);
        let タブに乗っているか = 部品の状態::from反応(&タブの反応, false).乗っているか();
        self.題名を描く(ui, 描き手, 題名, アイコンの幅, タブに乗っているか);
        self.アイコンを描く(ui, 描き手, タブに乗っているか);
        閉じるボタン.描く(
            ui,
            描き手,
            self.帯の矩形,
            self.印の色(
                ui,
                閉じるボタン.ポインタが乗っているか(),
                閉じるボタン.地の色(ui),
            ),
            self.閉じる印のアイコン,
        );
        if let Some(説明) = &self.閉じる印の説明 {
            egui::Tooltip::for_enabled(閉じるボタン.反応()).show(|ui| ui.label(&**説明));
        }
        タブの描画結果 {
            出来事list: self.calc出来事list(&タブの反応, 閉じるボタン.押したか()),
            右端: 閉じるボタン.矩形().right(),
            置いたタブ: 置いたタブ {
                パネル: self.パネル,
                矩形: 題名の矩形
                    .union(閉じるボタン.矩形())
                    .intersect(self.帯の矩形),
                ポインタが乗っているか: タブに乗っているか
                    || 閉じるボタン.ポインタが乗っているか(),
            },
        }
    }

    /// タブの幅。アイコンと題名と閉じるボタンを含み、左端の位置に左右されない。描くときの右端から左端を引いた幅と同じである。
    pub(super) fn 幅を測る(&self, ui: &egui::Ui, 描き手: &egui::Painter) -> f32 {
        let 題名 = self.題名を配置する(ui, 描き手);
        let アイコンの幅 = tab_icon::占める幅(ui, self.アイコン);
        self.閉じるボタンを除いた幅(アイコンの幅, &題名) + 閉じるボタンの幅
    }

    /// 枠の描き手が決めた寸法。タブは寸法を持たず、枠の描き手へ聞く。
    fn 寸法(&self) -> 枠の寸法 {
        self.枠の描き手.枠の寸法()
    }

    /// 題名の左の余白の長さ。
    fn 左の余白(&self) -> f32 {
        self.寸法().題名の左の余白().eguiへ渡す値()
    }

    /// 題名を折り返さずに配置する。文字の色は、ポインタが乗っているかが分かる後で決めるため、色の未定を表す値で配置する。
    fn 題名を配置する(&self, ui: &egui::Ui, 描き手: &egui::Painter) -> Arc<egui::Galley> {
        let フォント = egui::TextStyle::Body.resolve(ui.style());
        描き手.layout_no_wrap(self.題名.to_owned(), フォント, egui::Color32::PLACEHOLDER)
    }

    /// 閉じるボタンを除いたタブの幅。アイコンの幅と、題名の幅と、題名の左の余白と右の余白の和である。
    fn 閉じるボタンを除いた幅(
        &self, アイコンの幅: f32, 題名: &egui::Galley
    ) -> f32 {
        self.左の余白() + アイコンの幅 + 題名.size().x + self.寸法().題名の右の余白().eguiへ渡す値()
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
        タブに乗っているか: bool,
    ) {
        let 色 = self.題名の色(ui, タブに乗っているか);
        let 左上 = egui::pos2(
            self.左端 + self.左の余白() + アイコンの幅,
            self.帯の矩形.center().y - 題名.size().y / 2.0,
        );
        描き手.galley(左上, 題名, 色);
    }

    /// 題名の前のアイコンを、枠の描き手が決めた印の色で描く。
    fn アイコンを描く(
        &self,
        ui: &egui::Ui,
        描き手: &egui::Painter,
        タブに乗っているか: bool,
    ) {
        let Some(アイコン) = self.アイコン else {
            return;
        };
        tab_icon::描く(
            ui,
            描き手,
            アイコン,
            self.左端 + self.左の余白(),
            self.帯の矩形.center().y,
            self.印の色(ui, タブに乗っているか, None),
        );
    }

    /// タブの反応と閉じるボタンを押したかから、タブの出来事を作る。ドラッグを始めたときは、前に出す出来事を作らない。
    fn calc出来事list(
        &self,
        タブの反応: &egui::Response,
        閉じたか: bool,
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
        if 閉じたか {
            出来事list.push(タブの出来事::閉じた(self.パネル.clone()));
        }
        出来事list
    }
}
