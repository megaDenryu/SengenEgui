//! @contract 題の行と中身の場所は、この型だけが決める。描く側は、この型が答えた矩形のほかに座標を持たない。
//! @contract 縦の場所は全部、描く前に決まる。題の行の左右だけは、描いた中身の幅を受け取って決まる。描かないと幅の分からない中身があるためである。
//! @rejected 描いた題名の大きさを次の回まで控えて、題名を描く幅の上限にする作り。初めの回に狭い幅で折り返した大きさが控えに残ると、次の回も同じ幅で折り返し、そこから戻らない。
//! @rejected 題の行の高さを空けた後に、同じ Ui の `set_max_height` で中身の上限を変える作り。egui は次に置く位置を、使った範囲の上端へ戻すので、空けた場所が無くなる。

use super::題の行の寸法def::題の行の寸法;

pub(super) struct モーダルの置き場所 {
    左上: egui::Pos2,
    題の行: Option<題の行の寸法>,
    中身の矩形: egui::Rect,
}

// @contract 題の行の矩形とは、題の行の全体の矩形と、その中で題名を置く矩形の組のことである。閉じるボタンは、行の右上の角にそろえて置く。
pub(super) struct 題の行の矩形 {
    pub(super) 行: egui::Rect,
    pub(super) 題名: egui::Rect,
}

impl モーダルの置き場所 {
    pub(super) fn from範囲と題の行と間(
        範囲: egui::Rect,
        題の行: Option<題の行の寸法>,
        題の行と中身の間: f32,
    ) -> Self {
        let 中身の上端 = 題の行.map_or(範囲.top(), |題の行| {
            範囲.top() + 題の行.高さ() + 題の行と中身の間
        });
        Self {
            左上: 範囲.min,
            題の行,
            中身の矩形: egui::Rect::from_min_max(
                egui::pos2(範囲.left(), 中身の上端),
                egui::pos2(範囲.right(), 範囲.bottom().max(中身の上端)),
            ),
        }
    }

    pub(super) const fn 中身の矩形(&self) -> egui::Rect {
        self.中身の矩形
    }

    pub(super) fn 中身の最小の幅(&self) -> f32 {
        self.題の行.map_or(0.0, |題の行| 題の行.要る幅())
    }

    /// @contract 題の行が無ければ None である。
    pub(super) fn calc題の行の矩形(
        &self, 描いた中身の幅: f32
    ) -> Option<題の行の矩形> {
        self.題の行.map(|題の行| {
            let 行 = egui::Rect::from_min_size(
                self.左上,
                egui::vec2(描いた中身の幅, 題の行.高さ()),
            );
            題の行の矩形 {
                行,
                題名: 題の行.calc題名を置く矩形(行),
            }
        })
    }
}
