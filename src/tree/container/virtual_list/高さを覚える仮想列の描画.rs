//! 高さを覚える仮想列の描画。記憶を取り出して並びに合わせ、見える範囲の項目だけを覚えた高さの位置に描き、描いた高さを覚え直す。
//! 描画する手続きは、型の定義(`高さを覚える仮想列def.rs`)とは別の軸であるため、別のファイルに置く。

use super::高さの記憶def::高さの記憶;
use super::高さを覚える仮想列型;

impl<M: Clone> 高さを覚える仮想列型<M> {
    pub(crate) fn 描画する(
        &self,
        ui: &mut egui::Ui,
        発行した応答: &mut Vec<M>,
    ) -> egui::Response {
        let 記憶の識別子 = ui.id().with(("高さを覚える仮想列", self.共通.識別子()));
        let 前の記憶 = ui
            .data_mut(|記憶域| 記憶域.remove_temp::<高さの記憶>(記憶の識別子))
            .unwrap_or_default();
        let mut 記憶 = 前の記憶.並びに合わせる(self.並びの版, self.項目数, &*self.項目の鍵);
        let 反応 = ui
            .scope(|内側| {
                self.共通
                    .スクロール領域()
                    .show_viewport(内側, |中身, 見える範囲| {
                        self.見える範囲の項目を描く(
                            中身,
                            見える範囲,
                            &mut 記憶,
                            発行した応答,
                        );
                    });
            })
            .response;
        ui.data_mut(|記憶域| 記憶域.insert_temp(記憶の識別子, 記憶));
        反応
    }

    fn 見える範囲の項目を描く(
        &self,
        中身: &mut egui::Ui,
        見える範囲: egui::Rect,
        記憶: &mut 高さの記憶,
        発行した応答: &mut Vec<M>,
    ) {
        let 領域 = 中身.max_rect();
        記憶.幅に合わせる(領域.width(), self.幅が変わると忘れるか);
        if self.項目数 == 0 {
            return;
        }
        let 間隔 = self
            .項目のあいだの空き
            .map_or(中身.spacing().item_spacing.y, |空き| 空き.eguiへ渡す値());
        let 見込み = self.見込みの高さ.eguiへ渡す値();
        let 測り = 記憶.測る(
            見込み,
            間隔,
            見える範囲.min.y,
            見える範囲.max.y,
            self.いつも組む項目,
        );
        中身.set_min_height(測り.全体の高さ);
        let mut 測った高さが変わったか = false;
        let mut 上端 = 領域.top() + 測り.最初の上端;
        for 番号 in 測り.最初..=測り.最後 {
            let (高さ, 変わったか) =
                self.項目を描く(中身, 領域, 番号, 上端, 記憶, 発行した応答);
            測った高さが変わったか |= 変わったか;
            上端 += 高さ + 間隔;
        }
        let 見えない位置で組む項目 = self
            .いつも組む項目
            .filter(|番号| !(測り.最初..=測り.最後).contains(番号))
            .zip(測り.並べておく項目の上端);
        if let Some((番号, 相対の上端)) = 見えない位置で組む項目 {
            let (_, 変わったか) = self.項目を描く(
                中身,
                領域,
                番号,
                領域.top() + 相対の上端,
                記憶,
                発行した応答,
            );
            測った高さが変わったか |= 変わったか;
        }
        self.共通
            .見えている行を積む(測り.最初..測り.最後 + 1, 発行した応答);
        if self.描いた幅を保つか {
            中身.set_min_width(記憶.描いた幅の最大());
        }
        if 測った高さが変わったか {
            中身.set_min_height(記憶.全体の高さ(見込み, 間隔));
            中身.ctx().request_repaint();
        }
        let 見せる項目の位置 = self.見せる項目.as_ref().and_then(|求め| {
            let 番号 = 求め.find残っている番号(self.項目数)?;
            let この描画で組んだか = (測り.最初..=測り.最後).contains(&番号);
            Some((
                求め,
                記憶.find項目の位置(番号, 見込み, 間隔)?,
                この描画で組んだか,
            ))
        });
        if let Some((求め, 位置, この描画で組んだか)) = 見せる項目の位置 {
            求め.apply(中身, 領域, 位置, この描画で組んだか);
        }
    }

    // 項目を覚えた高さの矩形に組んで描き、描いた高さを覚える。描いた高さと、覚えていた高さと違ったかを返す。
    fn 項目を描く(
        &self,
        中身: &mut egui::Ui,
        領域: egui::Rect,
        番号: usize,
        上端: f32,
        記憶: &mut 高さの記憶,
        発行した応答: &mut Vec<M>,
    ) -> (f32, bool) {
        let 見込み = self.見込みの高さ.eguiへ渡す値();
        let 鍵 = (self.項目の鍵)(番号);
        let 矩形 = egui::Rect::from_min_size(
            egui::pos2(領域.left(), 上端),
            egui::vec2(領域.width(), 記憶.高さ(番号, 見込み)),
        );
        let 作り = egui::UiBuilder::new().max_rect(矩形).id_salt(鍵);
        let 結果 = 中身.scope_builder(作り, |項目の領域| {
            (self.項目を組む)(番号).描画する(項目の領域, 発行した応答);
        });
        let 高さ = 結果.response.rect.height();
        記憶.幅を覚える(結果.response.rect.width());
        (高さ, 記憶.覚える(番号, 鍵, 高さ, 見込み))
    }
}
