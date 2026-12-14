//! 比べる長さ。折り返す横並びと残りの長さを渡す並べ方が、描いた寸法を比べるときに、egui の丸めの差を許す。

// 比べる長さとは、egui が部品の位置と大きさを丸める刻み(`GUI_ROUNDING`)の差を許して比べる長さのことである。
// 同じものを描いても、寸法にこの刻みほどの差が出うるためである。
#[derive(Clone, Copy)]
pub(in crate::tree::container) struct 比べる長さ(pub(in crate::tree::container) f32);

impl 比べる長さ {
    const 丸めの刻み: f32 = egui::emath::GUI_ROUNDING;

    pub(super) fn より長いか(self, 相手: Self) -> bool {
        self.0 > 相手.0 + Self::丸めの刻み
    }

    pub(super) fn より短いか(self, 相手: Self) -> bool {
        self.0 < 相手.0 - Self::丸めの刻み
    }

    pub(in crate::tree::container) fn 違うか(self, 相手: Self) -> bool {
        self.より長いか(相手) || self.より短いか(相手)
    }
}
