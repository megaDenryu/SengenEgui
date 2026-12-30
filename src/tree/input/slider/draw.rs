//! スライダーの描画と応答の判定。egui のスライダーを組んで描き、発行する応答は `数の部品の応答` が決める。

use super::track::{縦の軌道の高さを書く, 軌道の横に並ぶもの};
use super::{スライダーの向き, スライダー型};
use crate::tree::input::erased::描画の結果;
use crate::tree::input::打った数を読む::parse打った数;
use crate::tree::input::直接入力の経過def::直接入力の経過;

impl<M, 数: egui::emath::Numeric> スライダー型<M, 数> {
    /// 軌道の幅を egui の間隔の設定へ書くので、後ろの部品に効かないように、自分の Ui の中で描く。
    pub(super) fn 自分のuiの中で描画する(&self, ui: &mut egui::Ui) -> 描画の結果<M> {
        let 作り = match &self.識別子指定 {
            Some(識別子) => egui::UiBuilder::new().id_salt(識別子),
            None => egui::UiBuilder::new(),
        };
        ui.scope_builder(作り, |内側| self.描画する(内側)).inner
    }

    fn 描画する(&self, ui: &mut egui::Ui) -> 描画の結果<M> {
        let mut 値 = self.値;
        let mut 部品 = egui::Slider::new(&mut 値, self.範囲.clone())
            .orientation(self.向き.eguiの向き())
            .clamping(egui::SliderClamping::Edits)
            .show_value(self.数値を表示する)
            .logarithmic(self.桁ごとの目盛りにする)
            .custom_parser(parse打った数);
        if let Some(文字) = &self.添える文字 {
            部品 = 部品.text(文字.clone());
        }
        if let Some(刻み) = self.刻み指定 {
            部品 = 部品.step_by(刻み.to_f64());
        }
        if self.応答の指定.確定したときだけ値を変えるか() {
            部品 = 部品.update_while_editing(false);
        }
        let 塗り = self.基準からの塗りを始める(ui);
        if 塗り.is_some() {
            部品 = 部品.trailing_fill(false);
        }
        let 横に並ぶもの = 軌道の横に並ぶもの {
            数値を表示する: self.数値を表示する,
            添える文字: self.添える文字.as_deref(),
        };
        match self.向き {
            スライダーの向き::横 => {
                self.軌道の幅.間隔の設定へ書く(ui, 横に並ぶもの)
            }
            スライダーの向き::縦 => 縦の軌道の高さを書く(ui, self.軌道の高さ),
        }
        let 矢印キーを押した =
            直接入力の経過::値を変える矢印キーを押したか(ui.ctx());
        let 反応 = ui.add(部品);
        if 矢印キーを押した {
            直接入力の経過::欄の字を作り直させる(ui.ctx(), 反応.id);
        }
        if let Some(塗り) = 塗り {
            塗り.描く(ui);
        }
        let 発行する応答 =
            self.応答の指定
                .calc発行する応答(ui.ctx(), &反応, &self.範囲, self.値, 値);
        描画の結果 {
            発行する応答, 反応
        }
    }
}
