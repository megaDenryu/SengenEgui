//! 印の描き手の検索の失敗。印を付けた部品を描くときに、その印の型の描き手がその範囲に当たっていなかった。
//! 部品は、印の無い部品と同じに描いた上で、赤い破線で囲み、ポインタを乗せると理由を見せる。黙って egui の地で描くと、付け忘れに誰も気づけないためである。

use std::fmt;

const 破線の太さ: f32 = 1.5;
const 破線の長さ: f32 = 4.0;
const 破線の間: f32 = 2.0;

/// 印の描き手の検索Errorとは、印を付けた部品を描く範囲に、その印の型の `印ごとの描き手` が当たっていないことである。
#[derive(Clone, Copy, Debug)]
pub(crate) struct 印の描き手の検索Error;

impl fmt::Display for 印の描き手の検索Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("この部品に付けた印の型の描き手が、この範囲に当たっていません。`印ごとの描き手を当てる` で範囲を包んでください。")
    }
}

impl 印の描き手の検索Error {
    /// 部品の矩形を赤い破線で囲み、理由を吹き出しで見せる反応を返す。
    pub(crate) fn 反応へ付ける(
        self,
        ui: &egui::Ui,
        反応: egui::Response,
    ) -> egui::Response {
        let 矩形 = 反応.rect;
        let 角 = [
            矩形.left_top(),
            矩形.right_top(),
            矩形.right_bottom(),
            矩形.left_bottom(),
            矩形.left_top(),
        ];
        ui.painter().extend(egui::Shape::dashed_line(
            &角,
            egui::Stroke::new(破線の太さ, ui.visuals().error_fg_color),
            破線の長さ,
            破線の間,
        ));
        反応
            .on_hover_text(self.to_string())
            .on_disabled_hover_text(self.to_string())
    }
}
