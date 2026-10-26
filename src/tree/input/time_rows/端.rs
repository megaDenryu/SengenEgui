//! 時間の塊の端。端を動かせる塊の当たりと、端を掴んだときの操作を定める。
use super::hit::画面上の塊;
use super::operation::時間の塊の操作;

/// 時間の塊の端Kindとは、塊の左の始まりか右の終わりかの区別のことである。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum 時間の塊の端Kind {
    /// 左の始まり。
    始まり,
    /// 右の終わり。
    終わり,
}
impl 時間の塊の端Kind {
    pub(super) fn 操作に端を添える(
        self, 操作: 時間の塊の操作
    ) -> 時間の塊の操作 {
        match 操作 {
            時間の塊の操作::掴み始めた { 行 } => {
                時間の塊の操作::端を掴み始めた { 端: self, 行 }
            }
            時間の塊の操作::動かしている {
                開始点からの移動量
            } => 時間の塊の操作::端を動かしている {
                端: self,
                開始点からの時間の差: 開始点からの移動量.時間,
            },
            時間の塊の操作::放した {
                開始点からの移動量
            } => 時間の塊の操作::端を放した {
                端: self,
                開始点からの時間の差: 開始点からの移動量.時間,
            },
            _ => 操作,
        }
    }
}
impl<鍵> 画面上の塊<'_, 鍵> {
    pub(super) fn 座標に当たる端(
        &self, 座標: egui::Pos2
    ) -> Option<時間の塊の端Kind> {
        if !self.置いた塊.端を動かせるか {
            return None;
        }
        let 幅 = (self.描く矩形.width() / 3.0).min(6.0);
        let 左 = (座標.x - self.描く矩形.left()).abs();
        let 右 = (座標.x - self.描く矩形.right()).abs();
        if 左.min(右) > 幅 {
            None
        } else if 左 <= 右 {
            Some(時間の塊の端Kind::始まり)
        } else {
            Some(時間の塊の端Kind::終わり)
        }
    }
}

pub(super) fn 両端のつまみを描く(描き手: &egui::Painter, 矩形: egui::Rect) {
    let 幅 = (矩形.width() / 3.0).min(4.0);
    for 横 in [矩形.left(), 矩形.right() - 幅] {
        let つまみ = egui::Rect::from_min_size(
            egui::pos2(横, 矩形.top() + 2.0),
            egui::vec2(幅, (矩形.height() - 4.0).max(0.0)),
        );
        描き手.rect_filled(
            つまみ,
            1.0,
            描き手.ctx().style().visuals.strong_text_color(),
        );
    }
}
