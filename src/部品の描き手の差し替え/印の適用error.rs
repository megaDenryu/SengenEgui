//! 印の適用の失敗。印を付けたボタンに、その印が効かなかった。
//! ボタンは、印の無いボタンと同じに描いた上で、赤い破線で囲み、ポインタを乗せると理由を見せる。黙って印の無い見た目で描くと、付け忘れと効かない指定に誰も気づけないためである。

use std::fmt;

const 破線の太さ: f32 = 1.5;
const 破線の長さ: f32 = 4.0;
const 破線の間: f32 = 2.0;

/// 印の適用Errorとは、ボタンに付けた印が効かなかった理由のことである。
#[derive(Clone, Copy, Debug)]
pub(crate) enum 印の適用Error {
    描き手が当たっていない, // 印の型の `印ごとの描き手` が、部品を描く範囲に当たっていない
    枠なしのボタン,
    群の項目, // 連結したボタンの項目
}

impl fmt::Display for 印の適用Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::描き手が当たっていない => "この部品に付けた印の型の描き手が、この範囲に当たっていません。`印ごとの描き手を当てる` で範囲を包んでください。",
            Self::枠なしのボタン => "このボタンは `枠なし` なので描き手を呼ばず、付けた印は効きません。印か `枠なし` のどちらかを外してください。",
            Self::群の項目 => "連結したボタンの項目は描き手を呼ばないので、付けた印は効きません。印を外すか、単独のボタンにしてください。",
        })
    }
}

impl 印の適用Error {
    /// 部品の矩形を赤い破線で囲み、理由を吹き出しで見せる反応を返す。
    pub(crate) fn 反応へ付ける(
        self, ui: &egui::Ui, 反応: egui::Response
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
