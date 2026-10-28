//! 枠のタブを足すボタンと候補の一覧。候補の応答を直接積み、並べ方の操作は作らない。

use crate::tree::input::選択肢;

pub(super) type 候補を作る関数<M, P> = dyn Fn(&P) -> Vec<選択肢<M>>;

pub(super) fn タブを足す一覧を描く<M>(
    ui: &mut egui::Ui,
    識別子: egui::Id,
    矩形: egui::Rect,
    候補: Vec<選択肢<M>>,
    発行した応答: &mut Vec<M>,
) {
    let mut 内側 = ui.new_child(egui::UiBuilder::new().id_salt(識別子).max_rect(矩形));
    内側.set_clip_rect(矩形.intersect(ui.clip_rect()));
    let ボタン = 内側
        .add_enabled_ui(!候補.is_empty(), |ui| {
            ui.put(矩形, egui::Button::new("+"))
        })
        .inner;
    egui::Popup::menu(&ボタン).show(|ui| {
        for 項目 in 候補 {
            if ui.button(項目.表示文字列).clicked() {
                発行した応答.push(項目.応答);
                ui.close();
                break;
            }
        }
    });
}
