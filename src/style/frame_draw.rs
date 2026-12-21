//! 枠での包み込み。枠系の指定（背景色・余白・角丸・枠線・影）に加え、ポインタが乗ったときの背景色と、
//! 辺ごとの枠線・破線の枠を、中身を描いた後の枠の矩形へ当てる。
//! ポインタが乗ったときの背景色は、本物のポインタが矩形に乗っているときと、`部品の見た目を固定する` が乗っている状態を固定している範囲の中で描くときに塗る。

use crate::style::スタイル;

impl スタイル {
    /// 枠系の指定があれば枠で包んで中身を描画し、無ければそのまま描画する。部品の間隔の指定があれば、中身を描く内側の Ui だけの
    /// 間隔を置き換える（枠が無いときは内側の領域を1つ作って置き換え、後に並ぶ部品へ漏らさない）。
    /// 中身が返した反応（枠が無いとき）か、枠の反応（枠があるとき）を返す。
    /// `乗っている状態に固定中か` は、`部品の見た目を固定する` が乗っている状態を固定している範囲の中で描くかである。真なら、ポインタが乗っているときの背景色を、本物のポインタが乗っていなくても塗る。
    pub(crate) fn 枠で包んで描画する(
        &self,
        ui: &mut egui::Ui,
        乗っている状態に固定中か: bool,
        中身: impl FnOnce(&mut egui::Ui) -> egui::Response,
    ) -> egui::Response {
        let 間隔を当てて描く = |内側: &mut egui::Ui| {
            self.部品の間隔を適用する(内側);
            中身(内側)
        };
        if self.枠が要る() {
            let 枠 = self.枠の指定を重ねる(egui::Frame::new(), ui.visuals());
            let mut 準備 = 枠.begin(ui);
            間隔を当てて描く(&mut 準備.content_ui);
            let 見える矩形 = 準備.frame.widget_rect(準備.content_ui.min_rect());
            if let Some(色) = self.ホバーの背景色
                && (乗っている状態に固定中か || ui.rect_contains_pointer(見える矩形))
            {
                準備.frame.fill = 色;
            }
            準備.paint(ui);
            self.辺の線と破線の枠を描く(ui.painter(), 見える矩形, ui.visuals());
            return 準備.allocate_space(ui);
        }
        match self.部品の間隔 {
            None => 間隔を当てて描く(ui),
            Some(_) => ui.scope(間隔を当てて描く).inner,
        }
    }
}
