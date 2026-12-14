//! 枠のタブを足すボタンと候補の一覧。候補の応答を直接積み、並べ方の操作は作らない。
//! 候補を作る関数は私有の部分型で保持し、容器には設定と描画時の参照だけを提供する。

use super::パネルを並べる型;
use super::枠の描き手def::枠の描き手;
use super::tab_strip::タブの帯の入りきらない子の扱い;
use crate::theme::押せる部品の上のカーソル;
use crate::tree::input::選択肢;

pub(super) type 候補を作る関数<M, P> = dyn Fn(&P) -> Vec<選択肢<M>>;

// タブを足す候補とは、「+」の候補と説明の組であり、タブの帯に入りきらないタブの扱いも一緒に持つ。
pub(super) struct タブを足す候補<M, P> {
    候補を作る: Option<Box<候補を作る関数<M, P>>>,
    説明: Option<String>,
    pub(super) 入りきらないタブの扱い: タブの帯の入りきらない子の扱い, // 「+」と同じく全部の帯に当たる指定を一緒に運ぶ(帯へ渡す参照を増やさないため)
}

impl<M, P> タブを足す候補<M, P> {
    pub(super) fn 新規() -> Self {
        Self {
            候補を作る: None,
            説明: None,
            入りきらないタブの扱い: タブの帯の入りきらない子の扱い::切り取る,
        }
    }

    pub(super) fn 作る関数(&self) -> Option<&候補を作る関数<M, P>> {
        self.候補を作る.as_deref()
    }
}

impl<M, P: PartialEq> パネルを並べる型<M, P> {
    /// 各枠のタブの帯の最後のタブの直後に「+」を出し、押すとタブを足す候補の一覧を開く。「+」はポインタを乗せたときだけ地を塗る。
    /// 描画のたびに各枠の前に出ているパネルを関数へ渡す。候補は `選択肢(題名, 応答)` で作る。
    /// 候補が空の枠では「+」を無効にする。タブが帯に入りきらなくても「+」の手前で切り取る。
    /// 選ぶと候補の応答だけを発して一覧を閉じ、並べ方は変えない。応答には必要な枠の情報を利用する側で含める。
    /// メインでないウインドウにも適用する。このメソッドを呼ばなければ「+」を描かない。
    pub fn タブを足す候補を出す(
        mut self,
        候補を作る: impl Fn(&P) -> Vec<選択肢<M>> + 'static,
    ) -> Self {
        self.タブを足す候補.候補を作る = Some(Box::new(候補を作る));
        self
    }

    /// 「+」にポインタを乗せたときの説明を指定する。候補が空で押せないときも表示する。
    /// 指定はすべての枠に当たり、タブを足す候補が設定されているときに使う。
    pub fn タブを足すボタンの説明(mut self, 説明: impl Into<String>) -> Self {
        self.タブを足す候補.説明 = Some(説明.into());
        self
    }
}

impl<M, P> タブを足す候補<M, P> {
    pub(super) fn 一覧を描く(
        &self,
        ui: &mut egui::Ui,
        識別子: egui::Id,
        矩形: egui::Rect,
        候補: Vec<選択肢<M>>,
        描き手: &dyn 枠の描き手<P>,
        発行した応答: &mut Vec<M>,
    ) {
        let mut 内側 = ui.new_child(egui::UiBuilder::new().id_salt(識別子).max_rect(矩形));
        内側.set_clip_rect(矩形.intersect(ui.clip_rect()));
        let ボタン = 内側
            .add_enabled_ui(!候補.is_empty(), |ui| {
                super::タブを足す印を描く::ボタンを描く(ui, 矩形, 描き手, "+")
            })
            .inner;
        押せる部品の上のカーソル::ポインタが乗っていればカーソルの形にする(&内側, &ボタン);
        if let Some(説明) = &self.説明 {
            egui::Tooltip::for_enabled(&ボタン).show(|ui| ui.label(説明));
            egui::Tooltip::for_disabled(&ボタン).show(|ui| ui.label(説明));
        }
        egui::Popup::menu(&ボタン).show(|ui| {
            for 項目 in 候補 {
                let (表示文字列, 応答) = 項目.into表示文字列と応答();
                let 候補の反応 = ui.button(表示文字列);
                押せる部品の上のカーソル::ポインタが乗っていればカーソルの形にする(ui, &候補の反応);
                if 候補の反応.clicked() {
                    発行した応答.push(応答);
                    ui.close();
                    break;
                }
            }
        });
    }
}
