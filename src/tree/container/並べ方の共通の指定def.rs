//! 並べ方の共通の指定。縦積み・横並び・折り返す横並びがどれも持つ、子一覧・装飾・寄せ・有効・幅・最小幅の組と、
//! それらを描くときと見積もるときに適用する式を、この1か所に置く。向きごとの指定(残りの幅・残りの高さ・行の高さ)は向きごとの型が持つ。

use std::rc::Rc;

use crate::measure::{
    大きさの見積もり, 縦横の論理画素, 置ける範囲, 論理画素, 長さの上限
};
use crate::style::スタイル;
use crate::tree::container::layout::寄せ;
use crate::tree::入れ物の薄めdef::有効の指定を当てて描く;
use crate::tree::{ノード, 大きさを見積もる材料};
use crate::部品の描き手の差し替え::{
    固定中の見た目の状態, 部品の見た目の状態Kind
};

// 並べ方の共通の指定とは、どの向きの並べ方も持つ、子一覧と、子の外側に適用する装飾・寄せ・有効・幅の指定の組のことである。
pub(super) struct 並べ方の共通の指定<M> {
    pub(super) 子一覧: Vec<ノード<M>>,
    pub(super) 装飾値: スタイル,
    pub(super) 寄せ指定: 寄せ,
    pub(super) 有効指定: bool,
    pub(super) 幅指定: Option<論理画素>,
    pub(super) 最小幅指定: Option<論理画素>,
}

impl<M> 並べ方の共通の指定<M> {
    pub(super) fn new(子一覧: Vec<ノード<M>>) -> Self {
        Self {
            子一覧,
            装飾値: スタイル::無指定,
            寄せ指定: 寄せ::既定,
            有効指定: true,
            幅指定: None,
            最小幅指定: None,
        }
    }

    // 並べる Ui へ、幅と最小幅の指定を適用する。
    pub(super) fn 幅を適用する(&self, ui: &mut egui::Ui) {
        if let Some(幅) = self.幅指定 {
            ui.set_width(幅.eguiへ渡す値());
        }
        if let Some(幅) = self.最小幅指定 {
            ui.set_min_width(幅.eguiへ渡す値());
        }
    }

    // 装飾の枠で包み、有効の指定を適用した Ui で、並べる処理を呼ぶ。
    pub(super) fn 枠と有効を適用して描く(
        &self,
        ui: &mut egui::Ui,
        並べる: impl FnOnce(&mut egui::Ui) -> egui::Response,
    ) -> egui::Response {
        let 乗っている状態に固定中か =
            固定中の見た目の状態::read固定中の状態(ui.ctx())
                .is_some_and(部品の見た目の状態Kind::乗っている状態にするか);
        self.装飾値
            .枠で包んで描画する(ui, 乗っている状態に固定中か, |内側| {
                有効の指定を当てて描く(内側, self.有効指定, 並べる)
            })
    }

    // 子を並べた中身の見積もりへ、装飾の枠の余白と幅の指定を適用した見積もりを返す。中身の見積もりは、中身を描く Ui の材料と、枠の内側の範囲を受け取る。
    // 装飾が部品の間隔を指定するときは、描くとき(`スタイル::部品の間隔を適用する`)と同じ間隔へ置き換えた材料を渡す。
    pub(super) fn 枠と幅を適用して見積もる(
        &self,
        材料: &大きさを見積もる材料,
        範囲: 置ける範囲,
        中身を見積もる: impl FnOnce(&大きさを見積もる材料, 置ける範囲) -> 大きさの見積もり,
    ) -> 大きさの見積もり {
        let 間隔を置き換えた材料 =
            self.装飾値.部品の間隔.map(|間隔| 材料.with部品の間隔(間隔));
        let 中身の材料 = 間隔を置き換えた材料.as_ref().unwrap_or(材料);
        let 枠の余白 = 縦横の論理画素::eguiの大きさから作る(
            self.装飾値
                .枠の指定を重ねる(egui::Frame::new(), &材料.eguiのスタイル().visuals)
                .total_margin()
                .sum(),
        );
        let 内側の幅 = match self.幅指定 {
            Some(幅) => 長さの上限::上限(幅),
            None => 範囲.幅.長さを除く(枠の余白.横),
        };
        let 内側の範囲 = 置ける範囲::生成する(内側の幅, 範囲.高さ.長さを除く(枠の余白.縦));
        let 大きさの見積もり::大きさ(中身) = 中身を見積もる(中身の材料, 内側の範囲)
        else {
            return 大きさの見積もり::見積もれない;
        };
        let 幅 = [self.幅指定, self.最小幅指定]
            .into_iter()
            .flatten()
            .fold(中身.横, 論理画素::大きい方);
        大きさの見積もり::大きさ(縦横の論理画素::生成する(
            幅 + 枠の余白.横,
            中身.縦 + 枠の余白.縦,
        ))
    }
}

impl<M: 'static> 並べ方の共通の指定<M> {
    pub(super) fn 写す<N: 'static>(
        self,
        応答を変換する: &Rc<dyn Fn(M) -> N>,
    ) -> 並べ方の共通の指定<N> {
        並べ方の共通の指定 {
            子一覧: crate::tree::map::子一覧を写す(self.子一覧, 応答を変換する),
            装飾値: self.装飾値,
            寄せ指定: self.寄せ指定,
            有効指定: self.有効指定,
            幅指定: self.幅指定,
            最小幅指定: self.最小幅指定,
        }
    }
}

// 並べ方の型へ、装飾・有効・幅・最小幅の指定のメソッドを足す。どの向きの並べ方でも意味が同じ指定であり、説明も同じである。
// 寄せの指定(中央寄せ・右寄せ)は向きで意味が違うので、向きごとの型が書く。
macro_rules! 並べ方の共通の指定のメソッドを足す {
    ($型:ident) => {
        impl<M> $型<M> {
            /// 装飾を適用する。装飾は名前付き定数として構造の外で定義する（lib.rs 方針3）。
            pub fn 装飾(mut self, 指定: $crate::style::スタイル) -> Self {
                self.共通.装飾値 = 指定;
                self
            }

            /// 中の部品をまとめて有効・無効にする。false の間は淡色になり操作できない。
            pub fn 有効(mut self, 有効: bool) -> Self {
                self.共通.有効指定 = 有効;
                self
            }

            /// 容器の幅を固定する。
            pub fn 幅(mut self, 幅: $crate::measure::論理画素) -> Self {
                self.共通.幅指定 = Some(幅);
                self
            }

            /// 容器の幅の下限を指定する。
            pub fn 最小幅(mut self, 幅: $crate::measure::論理画素) -> Self {
                self.共通.最小幅指定 = Some(幅);
                self
            }
        }
    };
}
pub(super) use 並べ方の共通の指定のメソッドを足す;
