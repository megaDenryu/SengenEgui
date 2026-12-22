//! パネルを並べる容器の描画。置いた区画へメインのウインドウの枠を描き、メインでないウインドウはビューポートを開いて描き、
//! 起きた操作を受け取った並べ方へ起きた順に適用して、並べ方の変更を応答にする。ノードへの変換（パネルを見分ける型を閉包へ閉じ込める）もここに置く。

use super::component_id::容器の部品の識別子;
use super::erased::型を消した容器型;
use super::viewport_builder::開いたウインドウの記録;
use super::viewport_window::メインでないウインドウの開き方;
use super::window_area::{
    ウインドウの矩形の取り方, 一つのウインドウの描き方
};
use super::ウインドウごとの部品の様子def::{
    入力の焦点を失ったウインドウのメニューを閉じる, 部品の様子の控え,
};
use super::パネルを並べる型;
use crate::panel_layout::{ウインドウの識別子, パネルの識別子, 並べ方の変更};
use crate::tree::container::容器;
use crate::tree::input::erased::描画の結果;
use crate::tree::ノード;

impl<M: Clone, P: パネルの識別子> パネルを並べる型<M, P> {
    fn 描画する(&self, ui: &mut egui::Ui) -> 描画の結果<M> {
        入力の焦点を失ったウインドウのメニューを閉じる(ui.ctx());
        let mut 発行する応答 = Vec::new();
        let 部品 = 容器の部品の識別子::from容器の識別子(&self.識別子);
        let 部品の識別子 = 部品.eguiの識別子();
        let 描き方 = 一つのウインドウの描き方 {
            部品の識別子,
            並べ方: &self.並べ方,
            ウインドウ: ウインドウの識別子::メイン,
            中身: &self.中身,
            タブを足す候補: &self.タブを足す候補,
            帯の指定: self.タブの帯の指定.clone(),
            矩形の取り方: ウインドウの矩形の取り方::ビューポートの全体,
            題の帯: self.題の帯,
            描き手: self.枠の描き手.as_ref(),
        };
        let (反応, mut 操作の並び) = 描き方.描く(ui, &mut 発行する応答);
        開いたウインドウの記録::並べ方に無い番号を忘れる(
            ui.ctx(),
            部品の識別子,
            &self.並べ方,
        );
        let mut 部品の様子list = Vec::new();
        for ウインドウ in self.並べ方.メインでないウインドウ() {
            let 開き方 = メインでないウインドウの開き方 {
                部品,
                並べ方: &self.並べ方,
                ウインドウ,
                中身: &self.中身,
                タブを足す候補: &self.タブを足す候補,
                帯の指定: self.タブの帯の指定.clone(),
                重なり: self.重なり,
                描き手: self.枠の描き手.as_ref(),
                重ねる物list: &self.メインでないウインドウへ重ねる物list,
            };
            let 結果 = 開き方.開く(ui.ctx(), &mut 発行する応答);
            操作の並び.extend(結果.操作の並び);
            部品の様子list.push(結果.部品の様子);
        }
        部品の様子の控え::一時記憶へ置く(ui.ctx(), 部品, 部品の様子list);
        let 変更の並び = 並べ方の変更::from操作を順に当てる(&self.並べ方, 操作の並び);
        発行する応答.extend(変更の並び.into_iter().map(&self.変更から応答を作る));
        描画の結果 {
            反応, 発行する応答
        }
    }
}

impl<M: Clone + 'static, P: パネルの識別子> From<パネルを並べる型<M, P>> for 容器<M> {
    fn from(値: パネルを並べる型<M, P>) -> Self {
        let 消去済み = 型を消した容器型::新規(Box::new(move |ui| 値.描画する(ui)));
        Self::パネルを並べる(消去済み)
    }
}

impl<M: Clone + 'static, P: パネルの識別子> From<パネルを並べる型<M, P>> for ノード<M> {
    fn from(値: パネルを並べる型<M, P>) -> Self {
        Self::容器(容器::from(値))
    }
}
