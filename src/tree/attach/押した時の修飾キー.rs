//! 押した時の修飾キー。部品が押されたと分かるのは放した描画であり、その描画の修飾キーは、押した時点のものとは限らない。
//! そのため、ポインタを押したことを受けた描画で、押下の出来事の修飾キーを部品の識別子ごとに覚え、放した描画で読む。

/// 反応の部品が押された描画なら、押した時点の修飾キーを返す。キーボードの焦点で押した場合は、今の修飾キーを返す。
/// 押下の出来事は押した描画にしか無いので、押せる部品を描くたびに呼ぶ。
pub(super) fn find押されたときの修飾キー(
    ui: &egui::Ui,
    反応: &egui::Response,
) -> Option<egui::Modifiers> {
    let 識別子 = 反応.id;
    if 反応.is_pointer_button_down_on() || 反応.clicked_by(egui::PointerButton::Primary) {
        let 押下の修飾キー = ui.input(|入力| {
            入力.events.iter().rev().find_map(|出来事| match 出来事 {
                egui::Event::PointerButton {
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    modifiers,
                    ..
                } => Some(*modifiers),
                _ => None,
            })
        });
        if let Some(修飾キー) = 押下の修飾キー {
            ui.data_mut(|記憶| 記憶.insert_temp(識別子, 修飾キー));
        }
    }
    if !反応.clicked() {
        return None;
    }
    let 覚えた修飾キー = 反応
        .clicked_by(egui::PointerButton::Primary)
        .then(|| ui.data_mut(|記憶| 記憶.remove_temp::<egui::Modifiers>(識別子)))
        .flatten();
    Some(覚えた修飾キー.unwrap_or_else(|| ui.input(|入力| 入力.modifiers)))
}
