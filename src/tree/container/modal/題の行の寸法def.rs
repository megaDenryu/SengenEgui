//! @contract 題名の幅の上限は、置ける幅から、左右それぞれに閉じるボタンの幅と間を除いた幅である。題名を左右の中央に置いても、閉じるボタンに重ならない。

const 題名と閉じるボタンの間: f32 = 8.0;

// @contract 題名を測る前の題の行とは、題名の幅の上限が決まっていて、題名の大きさがまだ無い題の行のことである。
#[derive(Clone, Copy)]
pub(super) struct 題名を測る前の題の行 {
    閉じるボタンの高さ: f32,
    題名の左右の空き: f32,
    題名の幅の上限: f32,
}

impl 題名を測る前の題の行 {
    pub(super) fn from置ける幅と閉じるボタンの大きさ(
        置ける幅: f32,
        閉じるボタンの大きさ: Option<egui::Vec2>,
    ) -> Self {
        let 題名の左右の空き =
            閉じるボタンの大きさ.map_or(0.0, |大きさ| 大きさ.x + 題名と閉じるボタンの間);
        Self {
            閉じるボタンの高さ: 閉じるボタンの大きさ.map_or(0.0, |大きさ| 大きさ.y),
            題名の左右の空き,
            題名の幅の上限: (置ける幅 - 2.0 * 題名の左右の空き).max(0.0),
        }
    }

    pub(super) const fn 題名の幅の上限(&self) -> f32 {
        self.題名の幅の上限
    }

    pub(super) const fn into寸法(self, 測った題名の大きさ: egui::Vec2) -> 題の行の寸法 {
        題の行の寸法 {
            測る前: self,
            題名の大きさ: 測った題名の大きさ,
        }
    }
}

// @contract 題の行の寸法とは、描く前に測った、題名の大きさと、閉じるボタンのために空ける幅と高さの組のことである。
#[derive(Clone, Copy)]
pub(super) struct 題の行の寸法 {
    測る前: 題名を測る前の題の行,
    題名の大きさ: egui::Vec2,
}

impl 題の行の寸法 {
    pub(super) fn 要る幅(&self) -> f32 {
        self.題名の大きさ.x + 2.0 * self.測る前.題名の左右の空き
    }

    pub(super) fn 高さ(&self) -> f32 {
        self.題名の大きさ.y.max(self.測る前.閉じるボタンの高さ)
    }

    /// @contract 幅は、題名の大きさでなく、測ったときの上限にする。測った大きさと描いた大きさの小さな差で、題名の折り返しが変わらないためである。
    pub(super) fn calc題名を置く矩形(&self, 行: egui::Rect) -> egui::Rect {
        egui::Rect::from_center_size(
            行.center(),
            egui::vec2(self.測る前.題名の幅の上限, self.題名の大きさ.y),
        )
    }
}
