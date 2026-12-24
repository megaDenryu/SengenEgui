//! @purpose 色を見せる四角のボタンと、押すと開く色の編集画面。
//! @external egui 0.32.3 の `color_edit_button_srgba` は、編集画面の識別子を、部品を置く前の並び順から作り、外から渡せない。並び順で覚えると、画面を開いている間に前の行が増減したとき、同じ順に来た別の部品の画面に変わる。

use egui::widgets::color_picker::{Alpha, color_picker_color32, show_color_at};

const 色のスライダーの幅: f32 = 275.0; // @external egui の `color_edit_button_hsva` と同じ値
const 縁の太さ: f32 = 1.0;
const 角丸の上限: u8 = 2; // @purpose 透けて見える市松模様の下地は角を丸めないので、大きく丸めると角で下地がはみ出す

/// @contract 色が変わったら、`色` を書き換え、返す反応に変わったことを印す。
pub(super) fn 描く(
    ui: &mut egui::Ui,
    画面の識別子: egui::Id,
    色: &mut egui::Color32,
    不透明度の欄: Alpha,
) -> egui::Response {
    let 開いているか = egui::Popup::is_id_open(ui.ctx(), 画面の識別子);
    let mut 反応 = 四角のボタンを描く(ui, *色, 開いているか);
    egui::Popup::menu(&反応)
        .id(画面の識別子)
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
        .show(|ui| {
            ui.spacing_mut().slider_width = 色のスライダーの幅;
            if color_picker_color32(ui, 色, 不透明度の欄) {
                反応.mark_changed();
            }
        });
    反応
}

// @external egui の `color_button` は公開されていないので、同じ見た目を公開の描画の関数で描く。
fn 四角のボタンを描く(
    ui: &mut egui::Ui,
    色: egui::Color32,
    開いているか: bool,
) -> egui::Response {
    let 大きさ = ui.spacing().interact_size;
    let (矩形, 反応) = ui.allocate_exact_size(大きさ, egui::Sense::click());
    反応.widget_info(|| egui::WidgetInfo::new(egui::WidgetType::ColorButton));
    if ui.is_rect_visible(矩形) {
        let 見た目 = if 開いているか {
            ui.visuals().widgets.open
        } else {
            *ui.style().interact(&反応)
        };
        let 矩形 = 矩形.expand(見た目.expansion);
        show_color_at(ui.painter(), 色, 矩形.shrink(縁の太さ));
        ui.painter().rect_stroke(
            矩形,
            見た目.corner_radius.at_most(角丸の上限),
            (縁の太さ, 見た目.bg_fill),
            egui::StrokeKind::Inside,
        );
    }
    反応
}
