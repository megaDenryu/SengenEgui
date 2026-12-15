//! ボタンの部品を組む。担当する工程は、ボタンの見た目と描く Ui と置き方から、枠・背景色・最小幅・小さいの指定まで当てた egui のボタンと、
//! 前のアイコンを描けなかった理由を返す1つの計算である。応答の型には依存しない。

use super::ボタンの見た目def::ボタンの見た目;
use super::前のアイコンの描画error::前のアイコンの描画Error;
use crate::icon::アイコン;
use crate::style::スタイル;
use crate::tree::display::icon::{アイコンの色, 一辺の大きさ, 画像を組む};
use crate::部品の描き手の差し替え::部品の置き方;

impl ボタンの見た目 {
    /// 枠・背景色・最小幅・小さいの指定まで当てた egui のボタンと、前のアイコンを描けなかった理由を返す。
    /// 置き方が描き手に任せるなら、背景色は egui へ渡さない（描き手が `指定された面` で読む）。
    /// `小さい` は、egui へ渡すかを置き方が決める（描き手が縦の内余白を答えるときは渡さない）。
    pub(super) fn 部品を作る(
        &self,
        ui: &egui::Ui,
        置き方: 部品の置き方,
    ) -> (egui::Button<'static>, Option<前のアイコンの描画Error>) {
        let (mut 部品, 描けなかった理由) = self.部品を組む(ui);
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
        (部品, 描けなかった理由)
    }

    /// 文字とアイコンを組んだ egui のボタンを返す。アイコンを描けなかったときは、アイコン無しのボタンと、ホバーで見せる理由を返す。
    /// アイコンを描けず文字も空のボタンは、押す場所が見えなくならないよう失敗の印の「?」を出す。
    fn 部品を組む(
        &self,
        ui: &egui::Ui,
    ) -> (egui::Button<'static>, Option<前のアイコンの描画Error>) {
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
        let (画像, 描けなかった理由) = self.前のアイコンを描く(ui, &アイコン, 文字色);
        let 置く文字 = (!self.表示文字列.is_empty() || 画像.is_none()).then(|| {
            if self.表示文字列.is_empty() {
                装飾.文字へ適用する(egui::RichText::new("?")).into()
            } else {
                文字.into()
            }
        });
        let 部品 = egui::Button::opt_image_and_text(画像, 置く文字)
            .image_tint_follows_text_color(文字色.is_none());
        (部品, 描けなかった理由)
    }

    /// 前のアイコンを描いた画像を返す。描けなかったときと、文字も説明も無いボタンのアイコンは、画像を作らず理由を返す。
    fn 前のアイコンを描く(
        &self,
        ui: &egui::Ui,
        アイコン: &アイコン,
        文字色: Option<egui::Color32>,
    ) -> (
        Option<egui::Image<'static>>,
        Option<前のアイコンの描画Error>,
    ) {
        if self.説明の無いアイコンだけか() {
            return (
                None,
                Some(前のアイコンの描画Error::説明の無いアイコンだけのボタン),
            );
        }
        let 大きさ = 一辺の大きさ(ui, &self.装飾値);
        match アイコン.テクスチャを得る(ui.ctx(), 大きさ) {
            Ok(参照) => {
                let 画像 = 画像を組む(参照.into(), 大きさ);
                let 画像 = match 文字色 {
                    Some(色) => 画像.tint(色),
                    None => 画像,
                };
                (Some(画像), None)
            }
            Err(不正) => (
                None,
                Some(前のアイコンの描画Error::アイコンを描けない(不正)),
            ),
        }
    }

    /// 文字とアイコンを固定の色で塗る指定。装飾の文字色か、強調色の上に置く指定から決まる。どちらも無ければ None（状態に応じた既定の色）。
    fn 文字の色指定(&self, ui: &egui::Ui) -> Option<egui::Color32> {
        (self.装飾値.文字色.is_some() || self.強調色の上)
            .then(|| アイコンの色(ui, &self.装飾値, self.強調色の上))
    }
}
