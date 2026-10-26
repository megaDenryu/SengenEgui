//! 試験の描く役が開いたウインドウへ渡す1フレームの入力。eframe と同じく、前の設定と新しい設定の差から OS のウインドウへの命令を作って記録する。

use super::docking_viewport::開いたウインドウの様子;

/// 開いたウインドウの1フレームの入力。設定は前の設定との差を命令として記録する（eframe が OS のウインドウへ送るのと同じ差である）。
pub fn ビューポートの入力(
    中: &mut 開いたウインドウの様子,
    識別子: egui::ViewportId,
    設定: &egui::ViewportBuilder,
) -> egui::RawInput {
    中.受け取った設定.push(設定.clone());
    中.描いたビューポート.push(識別子);
    match 中.前の設定.as_mut() {
        Some(前) => 中.出た命令.extend(前.patch(設定.clone()).0),
        None => 中.前の設定 = Some(設定.clone()),
    }
    let 情報 = egui::ViewportInfo {
        inner_rect: 中.矩形,
        outer_rect: 中.矩形,
        native_pixels_per_point: Some(中.倍率),
        events: if 中.閉じる要求 {
            vec![egui::ViewportEvent::Close]
        } else {
            Vec::new()
        },
        ..Default::default()
    };
    let 大きさ = 中.矩形.map_or(egui::vec2(800.0, 600.0), |矩形| 矩形.size());
    egui::RawInput {
        viewport_id: 識別子,
        viewports: std::iter::once((識別子, 情報)).collect(),
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, 大きさ)),
        events: std::mem::take(&mut 中.出来事),
        ..Default::default()
    }
}
