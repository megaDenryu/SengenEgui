//! 枠と枠の境のドラッグ。境の帯を掴んでドラッグすると、ポインタの点から分割の比率を計算し、比率を変える操作を作る。
//! 境は並べ方の配置（panel_layout::placement）が持ち、egui を知らないため、egui の入力を読むこの工程を描く側に置く。
//! 比率は配置がどちらの枠も最小の長さより小さくならない範囲へ収める。

use crate::panel_layout::placed_border::置いた境;
use crate::panel_layout::{
    ウインドウの識別子, 並べ方の操作, 分割の向き, 分割の場所
};

/// 境の帯を描いて入力を受け、ドラッグされた境ごとに、比率を変える操作を返す。比率が変わらないドラッグは操作にしない。
pub(super) fn 境のドラッグから操作を作る<P>(
    ui: &egui::Ui,
    部品の識別子: egui::Id,
    ウインドウ: ウインドウの識別子,
    境の並び: &[置いた境],
) -> Vec<並べ方の操作<P>> {
    let mut 操作の並び = Vec::new();
    for 境 in 境の並び {
        let 識別 = 部品の識別子.with(("境", ウインドウ, &境.たどる側));
        let 反応 = ui.interact(境.掴む矩形, 識別, egui::Sense::drag());
        if 反応.hovered() || 反応.dragged() {
            ui.ctx().set_cursor_icon(match 境.向き {
                分割の向き::左右に並べる => egui::CursorIcon::ResizeHorizontal,
                分割の向き::上下に並べる => egui::CursorIcon::ResizeVertical,
            });
        }
        let Some(点) = 反応.interact_pointer_pos().filter(|_| 反応.dragged()) else {
            continue;
        };
        let 比率 = 境.calc点へ動かした比率(点);
        if 比率 != 境.今の比率 {
            操作の並び.push(並べ方の操作::分割の比率を変える(
                分割の場所::new(ウインドウ, 境.たどる側.clone()),
                比率,
            ));
        }
    }
    操作の並び
}
