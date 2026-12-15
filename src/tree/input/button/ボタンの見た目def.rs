//! ボタンの見た目。ボタンの表示文字列・装飾・有効・大きさの指定と、それらから egui のボタンを組む手順である。応答の型には依存しない。

use crate::icon::{アイコン, アイコンの不正};
use crate::measure::論理画素;
use crate::style::スタイル;
use crate::tree::display::icon::{アイコンの色, 一辺の大きさ, 画像を組む};
use crate::tree::文字の折り返し方Kind;
use crate::部品の描き手の差し替え::{部品の種類, 部品の置き方};

/// ボタンの見た目とは、ボタンの表示文字列と、装飾と、有効・最小幅・小さい・枠なし・前のアイコン・強調色の上・文字の折り返し方の指定の組のことである。
/// 応答と写す文字列は持たない。
pub(super) struct ボタンの見た目 {
    pub(super) 表示文字列: String,
    pub(super) 装飾値: スタイル,
    pub(super) 有効指定: bool,
    pub(super) 最小幅指定: Option<論理画素>,
    pub(super) 小さい指定: bool,
    pub(super) 枠なし指定: bool,
    pub(super) 前のアイコン: Option<アイコン>,
    pub(super) 強調色の上: bool,
    pub(super) 折り返し方: 文字の折り返し方Kind,
    pub(super) アイコンの説明: Option<String>, // アイコンだけのボタンが必ず持つ説明。文字つきのボタンは持たない
}

impl ボタンの見た目 {
    pub(super) fn 新規(表示文字列: String) -> Self {
        Self {
            表示文字列,
            装飾値: スタイル::無指定,
            有効指定: true,
            最小幅指定: None,
            小さい指定: false,
            枠なし指定: false,
            前のアイコン: None,
            強調色の上: false,
            折り返し方: 文字の折り返し方Kind::折り返さない,
            アイコンの説明: None,
        }
    }

    /// アイコンの説明を、ポインタが乗ったときに出す。egui の `on_hover_text`(押せるときだけ出る)と `on_disabled_hover_text`(押せないときだけ出る)を両方呼ぶので、どちらの状態でも読める。
    /// 説明を持たないボタン(文字つきのボタン)には何もしない。
    pub(super) fn アイコンの説明を付ける(&self, 反応: egui::Response) -> egui::Response {
        match &self.アイコンの説明 {
            Some(文) => 反応
                .on_hover_text(文.clone())
                .on_disabled_hover_text(文.clone()),
            None => 反応,
        }
    }

    /// 描き手へ渡す種類。文字を持たずアイコンだけを持つボタンはアイコンのボタン、それ以外はボタンである。
    pub(super) fn 描き手へ渡す種類(&self) -> 部品の種類<'static> {
        if self.表示文字列.is_empty() && self.前のアイコン.is_some() {
            部品の種類::アイコンのボタン
        } else {
            部品の種類::ボタン
        }
    }

    /// 枠・背景色・最小幅・小さいの指定まで当てた egui のボタンと、アイコンの不正を返す。
    /// 置き方が描き手に任せるなら、背景色は egui へ渡さない（描き手が `指定された面` で読む）。
    /// `小さい` は、egui へ渡すかを置き方が決める（描き手が縦の内余白を答えるときは渡さない）。
    pub(super) fn 部品を作る(
        &self,
        ui: &egui::Ui,
        置き方: 部品の置き方,
    ) -> (egui::Button<'static>, Option<アイコンの不正>) {
        let (mut 部品, アイコンの不正) = self.部品を組む(ui);
        部品 = 部品.frame(!self.枠なし指定);
        if let Some(折り返し方) = self.折り返し方.to_egui() {
            部品 = 部品.wrap_mode(折り返し方);
        }
        if let Some(色) = self.装飾値.ボタンの直接の背景色(ui.visuals())
            && !置き方.任せるか()
        {
            部品 = 部品.fill(色);
        }
        if let Some(幅) = self.最小幅指定 {
            部品 = 部品.min_size(egui::vec2(幅.eguiへ渡す値(), 0.0));
        }
        if 置き方.eguiの小さいを使うか(self.小さい指定) {
            部品 = 部品.small();
        }
        (部品, アイコンの不正)
    }

    /// 文字とアイコンを組んだ egui のボタンを返す。アイコンを描けなかったときは、アイコン無しのボタンと、ホバーで見せる理由を返す。
    /// アイコンを描けず文字も空のボタンは、押す場所が見えなくならないよう「?」を出す。
    fn 部品を組む(
        &self,
        ui: &egui::Ui,
    ) -> (egui::Button<'static>, Option<アイコンの不正>) {
        let 文字色 = self.文字の色指定(ui);
        let 装飾 = match 文字色 {
            Some(色) => スタイル {
                文字色: Some(色),
                ..self.装飾値
            },
            None => self.装飾値,
        };
        let 文字 = 装飾.文字へ適用する(egui::RichText::new(self.表示文字列.clone()));
        let Some(アイコン) = self.前のアイコン else {
            return (egui::Button::new(文字), None);
        };
        let 大きさ = 一辺の大きさ(ui, &self.装飾値);
        let (画像, 不正) = match アイコン.テクスチャを得る(ui.ctx(), 大きさ) {
            Ok(参照) => {
                let 画像 = 画像を組む(参照.into(), 大きさ);
                (
                    Some(match 文字色 {
                        Some(色) => 画像.tint(色),
                        None => 画像,
                    }),
                    None,
                )
            }
            Err(不正) => (None, Some(不正)),
        };
        let 置く文字 = (!self.表示文字列.is_empty() || 画像.is_none()).then(|| {
            if self.表示文字列.is_empty() {
                装飾.文字へ適用する(egui::RichText::new("?")).into()
            } else {
                文字.into()
            }
        });
        let 部品 = egui::Button::opt_image_and_text(画像, 置く文字)
            .image_tint_follows_text_color(文字色.is_none());
        (部品, 不正)
    }

    /// 文字とアイコンを固定の色で塗る指定。装飾の文字色か、強調色の上に置く指定から決まる。どちらも無ければ None（状態に応じた既定の色）。
    fn 文字の色指定(&self, ui: &egui::Ui) -> Option<egui::Color32> {
        (self.装飾値.文字色.is_some() || self.強調色の上)
            .then(|| アイコンの色(ui, &self.装飾値, self.強調色の上))
    }
}
