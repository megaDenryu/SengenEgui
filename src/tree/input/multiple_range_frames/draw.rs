//! 複数の範囲枠の描画と操作の読み取りの順。下地を描いてから、基準の矩形の周りの余白を含む全体で押下とドラッグを受け取る
//! 反応を作る。egui は後に登録した部品を上として押下を配るため、反応を下地の後に作り、下地の中の部品より先に押されるようにする。
//! 枠は反応の後に描いて下地の上に重ね、複数の範囲枠で読み取った出来事を応答にする。ノードへの変換（鍵の型をクロージャへ閉じ込める）もここに置く。

use std::rc::Rc;

use super::drag::{
    複数の範囲枠で読み取った出来事, 複数の範囲枠のドラッグの読み取り手
};
use super::hit::{画面上の枠, 画面上の枠の並び};
use super::paint::複数の範囲枠の描き方;
use super::{
    つまみの当たりの半径, 複数の範囲枠の周りの余白, 複数の範囲枠の鍵, 複数の範囲枠型
};
use crate::tree::input::erased::{型を消した入力型, 描画の結果};
use crate::tree::input::入力の部品;
use crate::tree::ノード;

impl<M: Clone, 鍵: 複数の範囲枠の鍵> 複数の範囲枠型<M, 鍵> {
    fn 描画する(&self, ui: &mut egui::Ui) -> 描画の結果<M> {
        let mut 発行する応答 = Vec::new();
        let 余白 = egui::Vec2::splat(複数の範囲枠の周りの余白.eguiへ渡す値());
        let 大きさ = self.占める大きさ();
        let (確保した矩形, 確保した領域の応答) =
            ui.allocate_exact_size(大きさ, egui::Sense::hover());
        let 基準の矩形 = 確保した矩形.shrink2(余白);
        self.下地を描く(ui, 基準の矩形, &mut 発行する応答);
        let 反応 = ui.interact(
            確保した矩形,
            確保した領域の応答.id.with("複数の範囲枠"),
            egui::Sense::drag(),
        );
        let 枠の並び = self.画面上の枠の並びを作る(基準の矩形);
        複数の範囲枠の描き方::装飾と見た目から作る(self.装飾値, ui.visuals())
            .描く(ui.painter(), &枠の並び);
        let 読み取り手 = 複数の範囲枠のドラッグの読み取り手 {
            反応: &反応,
            基準の矩形,
            枠の並び: &枠の並び,
            縦横比の扱いの決め方: self.縦横比の扱いの決め方,
            つまみの当たりの半径,
        };
        読み取り手.カーソルを変える(ui);
        for 出来事 in 読み取り手.出来事を読み取る(ui) {
            match 出来事 {
                複数の範囲枠で読み取った出来事::枠の操作(鍵, 操作) => {
                    発行する応答.push((self.操作から応答を作る)(鍵, 操作));
                }
                複数の範囲枠で読み取った出来事::何も無い所を押した => {
                    発行する応答.extend(self.何も無い所を押したときの応答.clone());
                }
            }
        }
        描画の結果 {
            反応, 発行する応答
        }
    }

    /// 下地を基準の矩形へ描く。はみ出して描く分は基準の矩形で切り取る。
    fn 下地を描く(
        &self,
        ui: &mut egui::Ui,
        基準の矩形: egui::Rect,
        発行する応答: &mut Vec<M>,
    ) {
        let 下地の領域の設定 = egui::UiBuilder::new()
            .max_rect(基準の矩形)
            .layout(egui::Layout::top_down(egui::Align::Min));
        let mut 下地の領域 = ui.new_child(下地の領域の設定);
        下地の領域.set_clip_rect(基準の矩形.intersect(ui.clip_rect()));
        self.下地.描画する(&mut 下地の領域, 発行する応答);
    }

    fn 画面上の枠の並びを作る(
        &self,
        基準の矩形: egui::Rect,
    ) -> 画面上の枠の並び<'_, 鍵> {
        画面上の枠の並び::置いた順の一覧から作る(
            self.枠一覧
                .iter()
                .map(|枠| 画面上の枠 {
                    鍵: &枠.鍵,
                    矩形: 枠.矩形.画面の矩形へ写す(基準の矩形),
                    選択状態: 枠.選択状態,
                })
                .collect(),
        )
    }
}

impl<M: Clone + 'static, 鍵: 複数の範囲枠の鍵> From<複数の範囲枠型<M, 鍵>> for 入力の部品<M> {
    fn from(値: 複数の範囲枠型<M, 鍵>) -> Self {
        let 値 = Rc::new(値);
        let 見積もる値 = Rc::clone(&値);
        let 消去済み = 型を消した入力型::新規(
            Box::new(move |ui| 値.描画する(ui)),
            Box::new(move |材料, 範囲| 見積もる値.大きさを見積もる(材料, 範囲)),
        );
        Self::複数の範囲枠(消去済み)
    }
}

impl<M: Clone + 'static, 鍵: 複数の範囲枠の鍵> From<複数の範囲枠型<M, 鍵>> for ノード<M> {
    fn from(値: 複数の範囲枠型<M, 鍵>) -> Self {
        Self::入力(入力の部品::from(値))
    }
}
