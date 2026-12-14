//! 残りを渡すときの後ろの子の控え。残りの長さを渡す子の後ろに見積もれない子があるとき、後ろの子が前の回に占めた主軸の長さを覚える。
//! 控えは egui の一時記憶に縦積みか横並びの容器ごとに置く。見積もれない子のためにだけ描画をまたいで覚える、前の描画の控えである(見積もりは描画をまたいで覚えない)。

// 残りを渡すときの後ろの子の控えとは、残りの長さを渡す子の後ろに置いた子が、前の回に、間隔を含めて主軸に占めた長さのことである。
// まだ描いていない容器は控えを持たない。
#[derive(Clone, Copy, PartialEq)]
pub(super) struct 残りを渡すときの後ろの子の控え(f32);

impl 残りを渡すときの後ろの子の控え {
    pub(super) const fn new(長さ: f32) -> Self {
        Self(長さ)
    }

    pub(super) const fn 長さ(self) -> f32 {
        self.0
    }

    pub(super) fn read(ui: &egui::Ui, 識別子: egui::Id) -> Option<Self> {
        ui.data(|記憶域| 記憶域.get_temp::<Self>(識別子))
    }

    // egui の一時記憶へ書く。
    pub(super) fn write(self, ui: &egui::Ui, 識別子: egui::Id) {
        ui.data_mut(|記憶域| 記憶域.insert_temp(識別子, self));
    }
}
