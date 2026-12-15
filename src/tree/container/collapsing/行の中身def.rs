//! 行の中身。見出しの1行に置く、文字を組んだ結果と、意味の記号の一辺の組である。1行の大きさと、文字までの距離を、置くときと描くときが同じ式で読むために持つ。

use std::sync::Arc;

use crate::measure::論理画素;

/// 行の中身とは、見出しの1行に置く、組んだ文字と、意味の記号の一辺の長さ（記号を持たなければ無し）の組のことである。
pub(super) struct 行の中身 {
    pub(super) 組版: Arc<egui::Galley>,
    pub(super) 記号の一辺: Option<論理画素>,
}

impl 行の中身 {
    /// 行の左端から文字までの距離。開閉の印の幅に、記号があれば記号の一辺と間隔を足す。
    pub(super) fn 文字の左の余白(&self, ui: &egui::Ui) -> f32 {
        let 記号の幅 = self
            .記号の一辺
            .map_or(0.0, |一辺| 一辺.eguiへ渡す値() + ui.spacing().icon_spacing);
        ui.spacing().indent + 記号の幅
    }

    /// 1行の内容の大きさ。幅は、文字の右端に余白を足した長さ、高さは、文字か記号の高い方に余白を足した長さである。
    pub(super) fn 内容の大きさ(&self, ui: &egui::Ui) -> egui::Vec2 {
        let 余白 = ui.spacing().button_padding;
        let 記号の高さ = self.記号の一辺.map_or(0.0, |一辺| 一辺.eguiへ渡す値());
        egui::vec2(
            self.文字の左の余白(ui) + self.組版.size().x + 余白.x,
            self.組版.size().y.max(記号の高さ) + 2.0 * 余白.y,
        )
    }
}
