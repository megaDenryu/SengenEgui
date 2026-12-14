//! 行の送り。折り返す横並びで、次の子を置く位置・今の行の下端・置いた子が使った範囲を、子を置くたびに一緒に進める。

use super::置く前の行def::{子の置き場所, 置く前の行};

// 行の送りとは、折り返す横並びの矩形の中で次の子を置く位置と、今の行の下端と、それまでに置いた子が使った範囲の組のことである。
// 一行の高さは、子を置く前の行の高さであり、行の下端は置いた子のうち一番低い所まで下がる。
pub(super) struct 行の送り {
    領域: egui::Rect,
    一行の高さ: f32,
    間隔: egui::Vec2,
    位置: egui::Pos2,
    行の下端: f32,
    使用範囲: egui::Rect,
}

impl 行の送り {
    pub(super) fn new(領域: egui::Rect, 一行の高さ: f32, 間隔: egui::Vec2) -> Self {
        let 位置 = 領域.left_top();
        Self {
            領域,
            一行の高さ,
            間隔,
            位置,
            行の下端: 位置.y + 一行の高さ,
            使用範囲: egui::Rect::from_min_size(位置, egui::Vec2::ZERO),
        }
    }

    // 次の子を置く直前の行の様子。
    pub(super) fn 置く前の行(&self) -> 置く前の行 {
        let 全幅 = self.領域.width();
        if self.位置.x > self.領域.left() {
            置く前の行::行の途中 {
                全幅,
                残り幅: self.残り幅(),
                一行の高さ: self.一行の高さ,
            }
        } else {
            置く前の行::行の頭 { 全幅 }
        }
    }

    // 置き場所へ進む。次の行の頭へ回す子のためにだけ、位置を次の行の頭へ移す。
    pub(super) fn 置き場所へ進む(&mut self, 置き場所: 子の置き場所) {
        if 置き場所 == 子の置き場所::次の行の頭へ回す {
            self.位置 = egui::pos2(self.領域.left(), self.行の下端 + self.間隔.y);
            self.行の下端 = self.位置.y + self.一行の高さ;
        }
    }

    // 今の位置に子を描く矩形。幅は容器の右端まで、高さは一行の高さである。
    pub(super) fn 子を描く矩形(&self) -> egui::Rect {
        egui::Rect::from_min_size(self.位置, egui::vec2(self.残り幅(), self.一行の高さ))
    }

    // 今の行に続ける子の矩形を、容器の右端で切る。行の頭の子は切らない(行全体の幅にも入らない子は、はみ出して描く)。
    pub(super) fn 右端で切る(
        &self,
        置き場所: 子の置き場所,
        mut 矩形: egui::Rect,
    ) -> egui::Rect {
        if 置き場所 == 子の置き場所::今の行に続ける {
            矩形.max.x = 矩形.right().min(self.領域.right());
        }
        矩形
    }

    // 置いた子が占めた矩形の分だけ、位置と行の下端と使用範囲を進める。大きさの無い子は、間隔も空けずに飛ばす。
    pub(super) fn 子が占めた分を進める(&mut self, 矩形: egui::Rect) {
        if 矩形.size() == egui::Vec2::ZERO {
            return;
        }
        self.使用範囲 = self.使用範囲.union(矩形);
        self.行の下端 = self.行の下端.max(矩形.bottom());
        self.位置.x = 矩形.right() + self.間隔.x;
    }

    // 子を置く前の行の高さ。子を描く矩形の高さである。
    pub(super) const fn 一行の高さ(&self) -> f32 {
        self.一行の高さ
    }

    pub(super) const fn 使用範囲(&self) -> egui::Rect {
        self.使用範囲
    }

    fn 残り幅(&self) -> f32 {
        (self.領域.right() - self.位置.x).max(0.0)
    }
}
