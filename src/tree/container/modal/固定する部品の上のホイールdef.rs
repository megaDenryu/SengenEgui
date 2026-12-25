//! @contract 固定する部品の上で回したホイールは、中身のスクロールを送る。
//! @external egui の `ScrollArea` は、ポインタが自分の矩形の上にあるときだけホイールを受け、受けた分は `smooth_scroll_delta` を0にする。固定する部品の中のスクロール領域が受けた分は、ここへは残らない。
//! @rejected `Ui::scroll_with_delta` で渡すこと。egui は端を超えた位置を1回描いてから切り詰め、切り詰めた後に描き直しを求めないので、端で中身がずれたまま残る。

/// @contract `固定した行の縦` は、固定する部品の上端から中身の上端までである。左右は、中身の見える幅である。
pub(super) fn 固定する部品の上のホイールを渡す(
    内側: &egui::Ui,
    中身: egui::scroll_area::ScrollAreaOutput<()>,
    固定した行の縦: egui::Rangef,
) {
    let 回した量 = 内側.input(|入力| 入力.smooth_scroll_delta);
    let 行 = egui::Rect::from_x_y_ranges(中身.inner_rect.x_range(), 固定した行の縦);
    if 回した量 == egui::Vec2::ZERO || !内側.rect_contains_pointer(行) {
        return;
    }
    let 上限 = (中身.content_size - 中身.inner_rect.size()).max(egui::Vec2::ZERO);
    let mut 状態 = 中身.state;
    状態.offset = (状態.offset - 回した量).clamp(egui::Vec2::ZERO, 上限);
    状態.store(内側.ctx(), 中身.id);
    内側.ctx().request_repaint();
}
