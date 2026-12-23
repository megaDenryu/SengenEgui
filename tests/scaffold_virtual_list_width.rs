//! 足場テスト(使い終えたら消す)。広い項目が見えなくなっても、中身の幅が狭くならない。
use sengen_egui::{ノード, 文字表示, 画素, 高さを覚える仮想縦スクロール};
fn 幅を測る(保つか: bool) -> (f32, f32) {
    let 本体 = egui::Context::default();
    let 回す = |出来事: Vec<egui::Event>| {
        let mut 幅 = 0.0;
        let 入力 = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(300.0, 300.0))),
            events: 出来事,
            ..Default::default()
        };
        let _ = 本体.run(入力, |本体| {
            egui::CentralPanel::default().show(本体, |ui| {
                ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
                let 列 = 高さを覚える仮想縦スクロール("仮想", 500, 画素(20.0), &0_u64, |番号| 番号, |番号| 文字表示(if 番号 == 0 { "w".repeat(200) } else { "a".to_owned() }).into());
                let 木: ノード<()> = if 保つか { 列.描いた幅を保つ().into() } else { 列.into() };
                let _ = 木.描画して集める(ui);
                幅 = ui.min_rect().width();
            });
        });
        幅
    };
    回す(vec![]);
    let 前 = 回す(vec![]);
    回す(vec![
        egui::Event::PointerMoved(egui::pos2(40.0, 40.0)),
        egui::Event::MouseWheel { unit: egui::MouseWheelUnit::Point, delta: egui::vec2(0.0, -900.0), modifiers: egui::Modifiers::default() },
    ]);
    let mut 後 = 0.0;
    for _ in 0..60 {
        後 = 回す(vec![]);
    }
    (前, 後)
}
#[test]
fn 広い項目が見えなくなっても幅を保つ() {
    println!("前 保たない {:?} 保つ {:?}", 幅を測る(false), 幅を測る(true));
    let (前, 後) = 幅を測る(true);
    assert!(前 > 500.0 && (前 - 後).abs() < 0.5);
}
