//! 積みの向きと寄せから egui の配置を決める。積み型の描画が使う純粋な対応表である。

use crate::measure::論理画素;

/// 積む向きとは、縦積み・横並び・折り返す横並びの区別のことである。
#[derive(Clone, Copy)]
pub enum 積む向き {
    /// 上から下へ積む。
    縦,
    /// 左から右へ並べる。幅が足りなくても折り返さない。
    横,
    /// 左から右へ並べ、幅が足りなければ次の行へ折り返す。
    折り返す横,
}

/// 寄せとは、並びの中で子をどこへ寄せるかの区別のことである。
#[derive(Clone, Copy)]
pub enum 寄せ {
    /// egui の既定（縦積みは左、横並びは上）。
    既定,
    /// 縦積みでは左右中央、横並びでは上下中央。
    中央,
    /// 横並びで右から左へ詰める。
    右,
}

impl 寄せ {
    /// 行の高さをそろえるときの寄せ。子を行の縦の中央に置くため、既定の寄せを中央にする。右寄せは、右から左へ詰めながら上下中央に置くので、そのままにする。
    pub(super) const fn 行の高さをそろえるときの寄せ(self) -> Self {
        match self {
            Self::既定 => Self::中央,
            Self::中央 | Self::右 => self,
        }
    }

    /// 横並びで、残りの幅を渡す指定が効く寄せか。子を左から右へ置く既定と中央で効く。右寄せは子を右から左へ詰めるため、残りの幅の測り方が合わず効かない。
    pub(super) const fn 残りの幅を渡せるか(self) -> bool {
        matches!(self, Self::既定 | Self::中央)
    }

    /// 折り返す横並びで、子が描いた大きさから置き場所を決める配置(`wrapping/`)が効く寄せか。子を左上から置く既定だけで効く。
    /// 中央寄せと右寄せは、行の中で子を縦の中央に置き、右寄せは右から左へ詰めるため、egui の折り返す配置のまま置く。
    pub(super) const fn 子の大きさで折り返せるか(self) -> bool {
        matches!(self, Self::既定)
    }
}

impl 積む向き {
    /// 向きと寄せから egui の配置を作る。
    pub(super) fn 配置を決める(self, 寄せ: 寄せ) -> egui::Layout {
        match (self, 寄せ) {
            (Self::縦, 寄せ::既定) => egui::Layout::top_down(egui::Align::Min),
            (Self::縦, 寄せ::中央) => egui::Layout::top_down(egui::Align::Center),
            (Self::縦, 寄せ::右) => egui::Layout::top_down(egui::Align::Max),
            (Self::横 | Self::折り返す横, 寄せ::既定) => {
                egui::Layout::left_to_right(egui::Align::Min).with_main_wrap(self.折り返すか())
            }
            (Self::横 | Self::折り返す横, 寄せ::中央) => {
                egui::Layout::left_to_right(egui::Align::Center).with_main_wrap(self.折り返すか())
            }
            (Self::横 | Self::折り返す横, 寄せ::右) => {
                egui::Layout::right_to_left(egui::Align::Center).with_main_wrap(self.折り返すか())
            }
        }
    }

    /// 横の並びで最初に確保する行の大きさ。egui の `horizontal` と同じく、幅は使える幅、
    /// 高さは操作部品の高さとする。行の高さを指定したときは、操作部品の高さと指定した高さの大きいほうにする
    /// （先に置く低い子の中央の基準を、後から来る高い子の中央と同じ高さにするため）。縦積みは確保せず、親の配置に従う（None）。
    pub(super) fn 行の初期の大きさ(
        self,
        ui: &egui::Ui,
        行の高さ: Option<論理画素>,
    ) -> Option<egui::Vec2> {
        match self {
            Self::縦 => None,
            Self::横 | Self::折り返す横 => Some(egui::vec2(
                ui.available_size_before_wrap().x,
                Self::行の初めの高さ(ui, 行の高さ),
            )),
        }
    }

    /// 横の並びが、行に何も置く前に確保する高さ。操作部品の高さか、行の高さを指定したときは指定した高さとの大きいほうである。
    /// 折り返す横並びは、子が縮んだかを比べる高さにも使う(`wrapping/`)。
    pub(super) fn 行の初めの高さ(ui: &egui::Ui, 行の高さ: Option<論理画素>) -> f32 {
        let 操作部品の高さ = ui.spacing().interact_size.y;
        行の高さ.map_or(操作部品の高さ, |高さ| {
            操作部品の高さ.max(高さ.eguiへ渡す値())
        })
    }

    fn 折り返すか(self) -> bool {
        matches!(self, Self::折り返す横)
    }
}
