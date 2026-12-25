//! @purpose 選ばれているかと装飾を当て終えて、置くだけになった選択ボタン。アイコンを前に置くか上に置くかで変わる置き方を、選択ボタンの描き方(`selectable.rs`)から隠す。

use super::アイコンを上に置いた中身def::アイコンを上に置いた中身;
use crate::measure::論理画素;
use crate::style::スタイル;
use crate::tree::input::ボタンの中身の寄せkind::寄せを決めたボタン;

pub(super) struct 組んだ選択ボタン<'a> {
    pub(super) 土台: 寄せを決めたボタン, // @contract `上に置く中身` があるときは、中身の無いボタンである
    pub(super) 上に置く中身: Option<アイコンを上に置いた中身<'a>>,
    pub(super) 最小幅: 論理画素,
}

impl 組んだ選択ボタン<'_> {
    pub(super) fn with枠(self, 装飾: &スタイル, 見た目: &egui::Visuals) -> Self {
        Self {
            土台: self
                .土台
                .with土台(|部品| 装飾.ボタンの枠を重ねる(部品, 見た目)),
            ..self
        }
    }

    /// @purpose 部品の描き手へ渡す部品の高さを、アイコンを上に置いたボタンでも、実際に描く矩形の高さにする。
    pub(super) fn calc中身の1行の高さ(
        &self, 文字の1行の高さ: 論理画素
    ) -> 論理画素 {
        self.上に置く中身.as_ref().map_or(文字の1行の高さ, |中身| {
            中身.画像の寸法.calc中身の高さ(文字の1行の高さ)
        })
    }

    pub(super) fn 置く(self, ui: &mut egui::Ui) -> egui::Response {
        match self.上に置く中身 {
            Some(中身) => 中身.土台へ置く(self.土台, self.最小幅, ui),
            None => {
                let 最小の大きさ = egui::vec2(self.最小幅.eguiへ渡す値(), 0.0);
                self.土台
                    .with土台(|部品| 部品.min_size(最小の大きさ))
                    .置く(ui, true)
            }
        }
    }
}
