//! 枠のタブを足すボタンと候補の一覧。候補の応答を直接積み、並べ方の操作は作らない。
//! 候補を作る関数は私有の部分型で保持し、容器には設定と描画時の参照だけを提供する。

use super::パネルを並べる型;
use super::枠の描き手def::枠の描き手;
use crate::icon::アイコン;
use crate::theme::押せる部品の上のカーソル;
use crate::tree::input::選択肢;

pub(super) type 候補を作る関数<M, P> = dyn Fn(&P) -> Vec<選択肢<M>>;

// タブを足す候補とは、「+」の候補と説明と、「+」の代わりに描くアイコンの組のことである。
pub(super) struct タブを足す候補<M, P> {
    候補を作る: Option<Box<候補を作る関数<M, P>>>,
    説明: Option<String>,
    印のアイコン: Option<アイコン>,
}

impl<M, P> タブを足す候補<M, P> {
    pub(super) fn 新規() -> Self {
        Self {
            候補を作る: None,
            説明: None,
            印のアイコン: None,
        }
    }

    pub(super) fn 作る関数(&self) -> Option<&候補を作る関数<M, P>> {
        self.候補を作る.as_deref()
    }
}

impl<M, P: PartialEq> パネルを並べる型<M, P> {
    /// 各枠のタブの帯の最後のタブの直後に「+」を出し、押すとタブを足す候補の一覧を開く。「+」はポインタを乗せたときだけ地を塗る。
    /// 描画のたびに各枠の前に出ているパネルを関数へ渡す。候補は `選択肢(題名, 応答)` で作る。
    /// 候補が空の枠では「+」を無効にする。タブが帯に入りきらないときは、既定では「+」の手前で切り取る(扱いは `入りきらないタブをメニューにまとめる` で選べる)。
    /// 選ぶと候補の応答だけを発して一覧を閉じ、並べ方は変えない。応答には必要な枠の情報を利用する側で含める。
    /// メインでないウインドウにも適用する。このメソッドを呼ばなければ「+」を描かない。
    pub fn タブを足す候補を出す(
        mut self,
        候補を作る: impl Fn(&P) -> Vec<選択肢<M>> + 'static,
    ) -> Self {
        self.タブを足す候補.候補を作る = Some(Box::new(候補を作る));
        self
    }

    /// 「+」を、字でなくアイコンで描く。色は「+」を塗るはずだった色(枠の描き手の `タブを足す印の色`、決めていなければ egui が決める色)である。
    /// 大きさは本文の文字の大きさである。押せる範囲・地・説明・押せないときの見た目は変わらない。説明は `タブを足すボタンの説明` で渡す。
    /// このメソッドを呼ぶだけでは「+」は出ない(`タブを足す候補を出す` を呼ぶ)。メインでないウインドウにも適用する。
    pub fn タブを足す印にアイコンを使う(mut self, アイコン: &アイコン) -> Self {
        self.タブを足す候補.印のアイコン = Some(*アイコン);
        self
    }

    /// 「+」にポインタを乗せたときの説明を指定する。候補が空で押せないときも表示する。
    /// 指定はすべての枠に適用され、タブを足す候補が設定されているときに使う。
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
                super::タブを足す印を描く::ボタンを描く(ui, 矩形, 描き手, "+", self.印のアイコン)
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
