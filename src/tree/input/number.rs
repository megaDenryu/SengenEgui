//! 数値入力。ドラッグと直接入力で数を変える。数の型は egui の `Numeric` を満たす型で汎用である。
//! ノードへ変換する時点で数の型を閉包へ閉じ込める（`erased` 参照）。

use std::ops::RangeInclusive;
use std::rc::Rc;

use crate::measure::論理画素;
use crate::style::{calc書体の物理画素へ丸めた1行の高さ, スタイル};
use crate::theme::選ばれた項目と範囲選択の色;
use crate::tree::input::erased::{型を消した入力型, 描画の結果};
use crate::tree::input::数の部品の応答def::数の部品の応答;
use crate::tree::input::入力の部品;
use crate::tree::typing_parts::文字を打つ部品の集まり;
use crate::tree::ノード;
use crate::tree::読み上げの名前def::読み上げの名前;
use crate::部品の描き手の差し替え::{
    取った場所, 指定された面, 見た目を変えて描く, 部品の種類, 部品の置き方, 部品の面を消す,
};

#[path = "number/大きさを見積もる.rs"]
mod 大きさを見積もる;
#[path = "number/打ちかけの枠.rs"]
mod 打ちかけの枠;

/// 数値入力型とは、範囲内の数をドラッグと直接入力で編集する部品の記述のことである。
pub struct 数値入力型<M, 数: egui::emath::Numeric> {
    値: 数,
    範囲: RangeInclusive<数>,
    応答の指定: 数の部品の応答<M, 数>,
    刻み指定: Option<数>,
    前置き指定: Option<String>,
    後置き指定: Option<String>,
    小数点以下の桁数指定: Option<usize>,
    読み上げの名前指定: Option<読み上げの名前>,
    打ちかけの装飾: Option<スタイル>,
}

impl<M, 数: egui::emath::Numeric> 数値入力型<M, 数> {
    pub(crate) fn 新規(
        値: 数,
        範囲: RangeInclusive<数>,
        新しい値から応答を作る: Box<dyn Fn(数) -> M>,
    ) -> Self {
        Self {
            値,
            範囲,
            応答の指定: 数の部品の応答::from値が変わったときの指定(
                新しい値から応答を作る,
            ),
            刻み指定: None,
            前置き指定: None,
            後置き指定: None,
            小数点以下の桁数指定: None,
            読み上げの名前指定: None,
            打ちかけの装飾: None,
        }
    }

    /// 1論理画素のドラッグで変わる量を指定する。
    pub fn 刻み(mut self, 刻み: 数) -> Self {
        self.刻み指定 = Some(刻み);
        self
    }

    /// 数の前に添える文字を指定する。
    pub fn 前置き(mut self, 文字: impl Into<String>) -> Self {
        self.前置き指定 = Some(文字.into());
        self
    }

    /// 数の後に添える文字（単位等）を指定する。
    pub fn 後置き(mut self, 文字: impl Into<String>) -> Self {
        self.後置き指定 = Some(文字.into());
        self
    }

    /// 小数点以下を常にこの桁数で表示する。秒を 1.50 のように揃えて見せるときに使う。
    pub fn 小数点以下の桁数(mut self, 桁数: usize) -> Self {
        self.小数点以下の桁数指定 = Some(桁数);
        self
    }

    /// 操作を終えたとき（ドラッグを放したとき、またはドラッグ以外の操作で値が変わったとき）に、その時点の値から作った応答を発する。
    /// ドラッグ以外の操作とは、直接入力の確定（Enter かフォーカスが外れたとき）と、フォーカスを持つ間の矢印キーである。
    /// この指定があると、直接入力は打鍵のたびでなく確定したときだけ値を変える。値が変わるたびの応答も今までどおり発し、
    /// 同じ回に両方が出るときは変わった応答が先に並ぶ。利用する側は、ドラッグの間の値の変化を1つの操作にまとめる区切りに使える。
    pub fn 操作を終えたら発する(
        mut self,
        値から応答を作る: impl Fn(数) -> M + 'static,
    ) -> Self {
        self.応答の指定.set操作を終えたとき(値から応答を作る);
        self
    }

    /// ドラッグを Escape で打ち切ったとき（取りやめたとき）に、ドラッグを始める前の値から作った応答を発する。
    /// 取りやめた描画では、値が変わった応答と操作を終えた応答を発しないので、利用する側は確定と取りやめを取り違えない。
    /// この指定が無い欄は、打ち切ったドラッグも、放したときと同じに操作を終えたものとして扱う。
    pub fn ドラッグを取りやめたら発する(
        mut self,
        始める前の値から応答を作る: impl Fn(数) -> M + 'static,
    ) -> Self {
        self.応答の指定.set取りやめたとき(始める前の値から応答を作る);
        self
    }

    /// `操作を終えたら発する` を指定した欄で、直接入力で数を打ち、まだ確定していない間（打ちかけの間）だけ、指定した装飾の枠線を欄の周りに描く。
    /// その指定が無い欄は打鍵のたびに値が入るので、打ちかけの間が無く、何も描かない。
    /// 枠線は、欄の矩形を装飾の内余白の分だけ外へ広げた矩形に描き、場所を取らないので、欄の大きさと並びは変わらない。
    /// 使う項目は内余白（線を引く位置）・枠線色・枠線太さ・枠線の線種・角丸・辺の枠線である。
    pub fn 打ちかけの間の装飾(mut self, 指定: スタイル) -> Self {
        self.打ちかけの装飾 = Some(指定);
        self
    }

    /// 画面の読み上げの道具が、この欄を呼ぶ名前を指定する。数値入力は、指定しなければ値だけを出し、名前を出さない。
    pub fn 読み上げの名前(mut self, 名前: impl Into<String>) -> Self {
        self.読み上げの名前指定 = Some(読み上げの名前::新規(名前));
        self
    }

    /// 数値入力を描く。部品の描き手が当たっていれば、egui の地と枠の代わりに描き手の図形を、数値入力の矩形へ描く。
    /// 描き手へは、縦の内余白・部品の高さ・横の内余白の順に問い、答えを egui の `button_padding` へ当てる（`部品の置き方::ボタンの内余白を当てる`）。
    fn 描画する(&self, ui: &mut egui::Ui) -> 描画の結果<M> {
        let 場所 = 取った場所::取る(ui);
        let 置き方 = 場所.置き方(部品の種類::入力欄);
        let 結果 = self.部品を置く(ui, 置き方);
        場所.反応から入れる(部品の種類::入力欄, &結果.反応, false, 指定された面::無し);
        結果
    }

    /// egui の数値入力を置き、変わった値から応答を作る。置き方が描き手に任せるなら、egui の地と枠を消し、内余白を当てて置く。
    fn 部品を置く(
        &self, ui: &mut egui::Ui, 置き方: 部品の置き方
    ) -> 描画の結果<M> {
        let mut 値 = self.値;
        let mut 部品 = egui::DragValue::new(&mut 値).range(self.範囲.clone());
        if let Some(刻み) = self.刻み指定 {
            部品 = 部品.speed(刻み.to_f64());
        }
        if let Some(文字) = &self.前置き指定 {
            部品 = 部品.prefix(文字);
        }
        if let Some(文字) = &self.後置き指定 {
            部品 = 部品.suffix(文字);
        }
        if let Some(桁数) = self.小数点以下の桁数指定 {
            部品 = 部品.fixed_decimals(桁数);
        }
        if self.応答の指定.確定したときだけ値を変えるか() {
            部品 = 部品.update_while_editing(false);
        }
        let 選択の色 = 選ばれた項目と範囲選択の色::一時記憶から読む(ui);
        let 反応 = if 置き方.任せるか() {
            見た目を変えて描く(ui, 数値入力の地と枠を消す, |内側| {
                置き方.ボタンの内余白を当てる(
                    内側,
                    false,
                    calc数値入力の文字の1行の高さ,
                );
                選択の色.範囲選択の地を差し替えて描く(内側, 部品)
            })
        } else {
            選択の色.範囲選択の地を差し替えて描く(ui, 部品)
        };
        // 数値入力はフォーカスを持つ間、直接入力の欄になるため、文字を打つ部品として知らせる。
        文字を打つ部品の集まり::知らせる(ui.ctx(), &反応);
        if let Some(名前) = &self.読み上げの名前指定 {
            名前.反応へ付ける(&反応, egui::WidgetType::DragValue);
        }
        // 打鍵のたびに値を変える欄には打ちかけが無いので、描くと打つたびに点いたり消えたりする。
        if let Some(装飾) = self.打ちかけの装飾
            && self.応答の指定.確定したときだけ値を変えるか()
        {
            打ちかけの枠::打ちかけなら枠を描く(ui, &反応, 値 != self.値, 装飾);
        }
        let 発行する応答 = self
            .応答の指定
            .calc発行する応答(ui.ctx(), &反応, self.値, 値);
        描画の結果 {
            発行する応答, 反応
        }
    }
}

/// 数値入力の文字の1行の高さ。egui の `DragValue` は、押せる姿も直接入力の編集中も、`drag_value_text_style` の書体で文字を並べる。
/// 押せる姿はボタンと同じ丸めで文字を並べるので、ボタンと同じ式（`calc書体の物理画素へ丸めた1行の高さ`）で求める。
fn calc数値入力の文字の1行の高さ(ui: &egui::Ui) -> 論理画素 {
    let 書体 = ui.style().drag_value_text_style.resolve(ui.style());
    calc書体の物理画素へ丸めた1行の高さ(ui, &書体)
}

/// 数値入力の地と枠を消した見た目を作る。普段はボタンの見た目で描かれ、直接入力の編集中は入力欄の地と焦点の枠線で描かれるため、
/// どちらも消す。範囲選択の地（`selection.bg_fill`）は消さない。
fn 数値入力の地と枠を消す(見た目: &mut egui::Visuals) {
    部品の面を消す(見た目);
    見た目.extreme_bg_color = egui::Color32::TRANSPARENT;
    見た目.text_edit_bg_color = Some(egui::Color32::TRANSPARENT);
    見た目.selection.stroke = egui::Stroke::NONE;
}

impl<M: 'static, 数: egui::emath::Numeric> From<数値入力型<M, 数>> for 入力の部品<M> {
    fn from(値: 数値入力型<M, 数>) -> Self {
        let 値 = Rc::new(値);
        let 見積もる値 = Rc::clone(&値);
        let 消去済み = 型を消した入力型::新規(
            Box::new(move |ui| 値.描画する(ui)),
            Box::new(move |材料, 範囲| 見積もる値.大きさを見積もる(材料, 範囲)),
        );
        Self::数値入力(消去済み)
    }
}

impl<M: 'static, 数: egui::emath::Numeric> From<数値入力型<M, 数>> for ノード<M> {
    fn from(値: 数値入力型<M, 数>) -> Self {
        Self::入力(入力の部品::from(値))
    }
}
