//! ボタンの部品を組む。担当する工程は、ボタンの見た目と描く Ui と置き方から、枠・背景色・最小幅・小さいの指定まで当てた egui のボタンと、
//! 前のアイコンを描けなかった理由を返す1つの計算である。応答の型には依存しない。

use super::ボタンの見た目def::ボタンの見た目;
use crate::style::スタイル;
use crate::tree::input::前のアイコンの描画error::前のアイコンの描画Error;
use crate::tree::display::icon::アイコンの色;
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
    /// 文字とアイコンの組み方は選択ボタンと共有する(`前のアイコン付きの文字::土台を組む`)。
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
        self.前のアイコン付き().土台を組む(
            ui,
            &self.装飾値,
            文字色,
            &|文字| 装飾.文字へ適用する(egui::RichText::new(文字)),
        )
    }

    /// 文字とアイコンを固定の色で塗る指定。装飾の文字色か、強調色の上に置く指定から決まる。どちらも無ければ None（状態に応じた既定の色）。
    fn 文字の色指定(&self, ui: &egui::Ui) -> Option<egui::Color32> {
        (self.装飾値.文字色.is_some() || self.強調色の上)
            .then(|| アイコンの色(ui, &self.装飾値, self.強調色の上))
    }
}
