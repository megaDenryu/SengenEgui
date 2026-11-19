//! スライダーの向き。軌道を横に置くか縦に置くかを表す。

/// スライダーの向きとは、スライダーの軌道を横に置くか縦に置くかの区別のことである。
/// 縦に置いたスライダーは、上が大きい値、下が小さい値である。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum スライダーの向き {
    /// 軌道を横に置く。左が小さい値、右が大きい値である。
    横,
    /// 軌道を縦に置く。下が小さい値、上が大きい値である。
    縦,
}

impl スライダーの向き {
    pub(super) fn eguiの向き(self) -> egui::SliderOrientation {
        match self {
            Self::横 => egui::SliderOrientation::Horizontal,
            Self::縦 => egui::SliderOrientation::Vertical,
        }
    }
}
