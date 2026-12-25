//! @contract 題の行は、中身の上に、題名を左右の中央に、閉じるボタンを右上の角に置く。大きさは描く前に測り、描くのは中身の後である。

use super::モーダルの置き場所def::題の行の矩形;
use super::題の行の寸法def::{題の行の寸法, 題名を測る前の題の行};
use crate::icon::アイコン;
use crate::measure::{置ける範囲, 論理画素, 長さの上限};
use crate::tree::display::文字表示型;
use crate::tree::input::ボタン型;
use crate::tree::大きさを見積もる材料;
use crate::ui::{アイコンのボタン, ボタン};
use crate::部品の描き手の差し替え::{図形の場所, 描かれた文字};

pub(super) struct モーダルの題の行<'描画, M> {
    題名: &'描画 文字表示型,
    閉じるボタン: Option<ボタン型<M>>,
}

impl<'描画, M: Clone> モーダルの題の行<'描画, M> {
    /// @contract 閉じたら の応答が無ければ、閉じるボタンも無い。印が無ければ、枠の無い「×」の字のボタンである。
    pub(super) fn from題名と閉じ方(
        題名: &'描画 文字表示型,
        閉じたら: Option<&M>,
        閉じる印: Option<&アイコン>,
    ) -> Self {
        let 閉じるボタン = 閉じたら.map(|応答| match 閉じる印 {
            Some(印) => アイコンのボタン(印, "閉じる", 応答.clone()),
            None => ボタン("×", 応答.clone()).枠なし(),
        });
        Self {
            題名, 閉じるボタン
        }
    }

    pub(super) fn calc寸法(&self, 内側: &egui::Ui, 置ける幅: f32) -> 題の行の寸法 {
        let 材料 = 大きさを見積もる材料::from描くui(内側);
        let 閉じるボタンの大きさ = self.閉じるボタン.as_ref().map(|ボタン| {
            ボタン
                .calc大きさ(&材料, 置ける範囲::上限無し)
                .eguiへ渡す値()
        });
        let 測る前 = 題名を測る前の題の行::from置ける幅と閉じるボタンの大きさ(
            置ける幅,
            閉じるボタンの大きさ,
        );
        let 題名の範囲 = 置ける範囲::生成する(
            長さの上限::上限(論理画素::生成する(測る前.題名の幅の上限())),
            長さの上限::上限無し,
        );
        測る前.into寸法(
            self.題名.calc大きさ(&材料, 題名の範囲).eguiへ渡す値(),
        )
    }

    /// @contract 描いた題名の矩形と、題名の最初の字が画面に出る色を返す。
    pub(super) fn 描く(
        &self,
        内側: &mut egui::Ui,
        矩形: &題の行の矩形,
        発行した応答: &mut Vec<M>,
    ) -> 描かれた文字 {
        if let Some(閉じるボタン) = &self.閉じるボタン {
            let mut 右上 = 内側.new_child(
                egui::UiBuilder::new()
                    .max_rect(矩形.行)
                    .layout(egui::Layout::right_to_left(egui::Align::Min)),
            );
            閉じるボタン.描画する(&mut 右上, 発行した応答);
        }
        let mut 題名の欄 = 内側.new_child(
            egui::UiBuilder::new()
                .max_rect(矩形.題名)
                .layout(egui::Layout::top_down(egui::Align::Center)),
        );
        // @contract 折り返さない題名の、置く矩形からはみ出した左右を、閉じるボタンと枠の外へ出さない。字の上下は、行の高さから少し出ることがあるので切らない。
        let 縦の余り = egui::vec2(0.0, 内側.visuals().clip_rect_margin);
        題名の欄.set_clip_rect(
            矩形
                .題名
                .expand2(縦の余り)
                .intersect(内側.clip_rect()),
        );
        let 場所 = 図形の場所::取る(題名の欄.painter().clone());
        let 反応 = self.題名.描画する(&mut 題名の欄);
        描かれた文字 {
            矩形: 反応.rect.intersect(矩形.題名),
            色: 場所
                .find予約後に描かれた最初の文字列()
                .and_then(|文字| 文字.色),
        }
    }
}
