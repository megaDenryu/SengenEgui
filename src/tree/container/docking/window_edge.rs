//! タブの帯が OS の題の帯を兼ねるときの、ウインドウの縁での大きさの変更。OS の縁が無いため、ウインドウの内側の縁の細い帯を掴むと
//! OS に大きさの変更を始めさせる。最大化しているときは縁を掴めない。枠の描画の後に入力を受け、縁の帯をほかの部品より優先させる。

use egui::ResizeDirection as 向き;

const 縁の帯の太さ: f32 = 4.0;
const 角の大きさ: f32 = 8.0;

/// 縁の帯を置き、掴まれた縁の向きで大きさの変更を始める命令を送る。
pub(super) fn 縁で大きさを変える(
    ui: &egui::Ui,
    識別子: egui::Id,
    ウインドウの矩形: egui::Rect,
) {
    let 最大化している = ui
        .ctx()
        .input(|入力| 入力.viewport().maximized)
        .unwrap_or(false);
    if 最大化している {
        return;
    }
    for (番号, (掴んだ向き, 帯)) in (0_u8..).zip(縁の帯の並び(ウインドウの矩形))
    {
        let 反応 = ui.interact(帯, 識別子.with(("縁", 番号)), egui::Sense::drag());
        if 反応.hovered() || 反応.dragged() {
            ui.ctx().set_cursor_icon(向きのカーソル(掴んだ向き));
        }
        if 反応.drag_started_by(egui::PointerButton::Primary) {
            ui.ctx()
                .send_viewport_cmd(egui::ViewportCommand::BeginResize(掴んだ向き));
        }
    }
}

/// 辺を先に、角を後に並べる。後に置いた部品が入力を受けるため、角と辺が重なる所では角が優先する。
fn 縁の帯の並び(矩形: egui::Rect) -> [(向き, egui::Rect); 8] {
    let 太さ = 縁の帯の太さ;
    let 角 = |x: f32, y: f32| {
        egui::Rect::from_center_size(
            egui::pos2(x, y),
            egui::vec2(角の大きさ * 2.0, 角の大きさ * 2.0),
        )
        .intersect(矩形)
    };
    [
        (
            向き::North,
            egui::Rect::from_min_max(矩形.left_top(), egui::pos2(矩形.right(), 矩形.top() + 太さ)),
        ),
        (
            向き::South,
            egui::Rect::from_min_max(
                egui::pos2(矩形.left(), 矩形.bottom() - 太さ),
                矩形.right_bottom(),
            ),
        ),
        (
            向き::West,
            egui::Rect::from_min_max(
                矩形.left_top(),
                egui::pos2(矩形.left() + 太さ, 矩形.bottom()),
            ),
        ),
        (
            向き::East,
            egui::Rect::from_min_max(
                egui::pos2(矩形.right() - 太さ, 矩形.top()),
                矩形.right_bottom(),
            ),
        ),
        (向き::NorthWest, 角(矩形.left(), 矩形.top())),
        (向き::NorthEast, 角(矩形.right(), 矩形.top())),
        (向き::SouthWest, 角(矩形.left(), 矩形.bottom())),
        (向き::SouthEast, 角(矩形.right(), 矩形.bottom())),
    ]
}

fn 向きのカーソル(掴んだ向き: 向き) -> egui::CursorIcon {
    match 掴んだ向き {
        向き::North => egui::CursorIcon::ResizeNorth,
        向き::South => egui::CursorIcon::ResizeSouth,
        向き::West => egui::CursorIcon::ResizeWest,
        向き::East => egui::CursorIcon::ResizeEast,
        向き::NorthWest => egui::CursorIcon::ResizeNorthWest,
        向き::NorthEast => egui::CursorIcon::ResizeNorthEast,
        向き::SouthWest => egui::CursorIcon::ResizeSouthWest,
        向き::SouthEast => egui::CursorIcon::ResizeSouthEast,
    }
}
