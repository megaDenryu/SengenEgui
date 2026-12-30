//! 数値入力を egui の `DragValue` で置き、変わった値から応答を作る。部品の記述は親の `number` が持つ。

use std::ops::RangeInclusive;

use super::{打ちかけの枠, 数値入力型};
use crate::measure::論理画素;
use crate::style::calc書体の物理画素へ丸めた1行の高さ;
use crate::theme::選ばれた項目と範囲選択の色;
use crate::tree::input::erased::描画の結果;
use crate::tree::input::打った数を読む::parse打った数;
use crate::tree::typing_parts::文字を打つ部品の集まり;
use crate::部品の描き手の差し替え::{
    取った場所, 指定された面, 見た目を変えて描く, 部品の種類, 部品の置き方, 部品の面を消す,
};

impl<M, 数: egui::emath::Numeric> 数値入力型<M, 数> {
    /// 数値入力を描く。部品の描き手が当たっていれば、egui の地と枠の代わりに描き手の図形を、数値入力の矩形へ描く。
    /// 描き手へは、縦の内余白・部品の高さ・横の内余白の順に問い、答えを egui の `button_padding` へ当てる（`部品の置き方::ボタンの内余白を当てる`）。
    pub(super) fn 描画する(&self, ui: &mut egui::Ui) -> 描画の結果<M> {
        let 場所 = 取った場所::取る(ui);
        let 置き方 = 場所.置き方(部品の種類::入力欄);
        let 結果 = match &self.識別子指定 {
            Some(識別子) => {
                ui.push_id(識別子, |内側| self.部品を置く(内側, 置き方))
                    .inner
            }
            None => self.部品を置く(ui, 置き方),
        };
        場所.反応から入れる(部品の種類::入力欄, &結果.反応, false, 指定された面::無し);
        結果
    }

    /// egui の数値入力を置き、変わった値から応答を作る。置き方が描き手に任せるなら、egui の地と枠を消し、内余白を当てて置く。
    fn 部品を置く(
        &self, ui: &mut egui::Ui, 置き方: 部品の置き方
    ) -> 描画の結果<M> {
        let mut 値 = self.値;
        let mut 部品 = egui::DragValue::new(&mut 値)
            .range(self.範囲.clone())
            .clamp_existing_to_range(false)
            .custom_parser(parse打った数);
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
        // @external 渡した値を範囲へ収めない指定にした egui は、矢印キーで変えた値も収めない。
        if 値 != self.値 {
            値 = calc範囲へ収めた値(値, &self.範囲);
        }
        let 発行する応答 = self
            .応答の指定
            .calc発行する応答(ui.ctx(), &反応, self.値, 値);
        描画の結果 {
            発行する応答, 反応
        }
    }
}

/// 範囲の始めが終わりより大きい範囲は、入れ替えた範囲として扱う(egui の `DragValue` と同じ)。
fn calc範囲へ収めた値<数: egui::emath::Numeric>(
    値: 数,
    範囲: &RangeInclusive<数>,
) -> 数 {
    let (始め, 終わり) = (*範囲.start(), *範囲.end());
    let (下限, 上限) = if 始め <= 終わり {
        (始め, 終わり)
    } else {
        (終わり, 始め)
    };
    if 値 < 下限 {
        下限
    } else if 値 > 上限 {
        上限
    } else {
        値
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
