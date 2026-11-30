use crate::{ノード, 区間スライダー, 帯の値, 帯の全体の範囲, 画素};

#[test]
fn 指定した高さは描画と応答の写像の後も保たれ最小値より縮まない() {
    for (高さ, 期待) in [(44.0, 44.0), (12.0, 12.0), (0.0, 8.0)] {
        let 値 = 帯の値::倍精度の小数から生成する;
        let 範囲 = 帯の全体の範囲::生成する(値(0.0), 値(10.0))
            .unwrap_or_else(|理由| panic!("範囲: {理由}"));
        let 部品: ノード<()> = 区間スライダー(範囲, 値(2.0), 値(5.0), |_| ())
            .高さ(画素(高さ))
            .into();
        let 写した = 部品.写す(|()| false);
        let ctx = egui::Context::default();
        let mut 矩形 = egui::Rect::NOTHING;
        let _ = ctx.run(Default::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                矩形 = ui.scope(|ui| 写した.描画して集める(ui)).response.rect;
            });
        });
        assert_eq!(矩形.height(), 期待);
    }
}
