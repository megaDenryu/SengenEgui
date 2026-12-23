//! 見せる項目の求め。高さを覚える仮想列が、画面の外の項目を見える所へ一度だけ動かすための、項目の番号と合図の組である。
//! 画面の外の項目は組まないので、項目の位置は覚えた高さ(測っていない項目は見込み)から計算してスクロール領域へ渡す。
//! 動かした先で項目が測られて位置が変わったら、変わらなくなるまで求め直し、その後は何もしない(利用者がその後にスクロールした位置を戻さない)。

use crate::tree::attach::{求めた項目の位置, 見える所へ動かす合図};

const 同じ位置とみなす幅: f32 = 0.5;

pub(super) struct 見せる項目の求め {
    番号: usize,
    合図: 見える所へ動かす合図,
}

impl 見せる項目の求め {
    pub(super) fn new(番号: usize, 合図: 見える所へ動かす合図) -> Self {
        Self { 番号, 合図 }
    }

    /// 求めがまだ残っているときの、項目の番号。
    pub(super) fn find残っている番号(&self, 項目数: usize) -> Option<usize> {
        (self.番号 < 項目数 && !self.合図.使ったか()).then_some(self.番号)
    }

    /// 項目を描いて高さを測った後に、今の位置へスクロールを求めるか、合図を使い切る。
    /// 使い切るのは、この描画で項目を組んでいて、前に求めた位置から動いていないときである。
    pub(super) fn apply(
        &self,
        中身: &mut egui::Ui,
        領域: egui::Rect,
        位置: 求めた項目の位置,
        この描画で組んだか: bool,
    ) {
        // @external 大きさを測るだけの回と見えない Ui と高さの無い領域では位置が定まらないので、求めを残す。
        if !中身.is_visible() || 中身.is_sizing_pass() || 中身.clip_rect().height() <= 0.0 {
            return;
        }
        // @external egui は、求めたスクロールを次の描画の表示位置には使わず、その次の描画から使う。待たずに求め直すと、動く量が二重に足されて通り過ぎる。
        if self.合図.効くのを待つ描画か() {
            中身.ctx().request_repaint();
            return;
        }
        let 前と同じ位置か = self.合図.find比べる位置().is_some_and(|前| {
            (前.上端 - 位置.上端).abs() < 同じ位置とみなす幅
                && (前.高さ - 位置.高さ).abs() < 同じ位置とみなす幅
        });
        if 前と同じ位置か && この描画で組んだか {
            self.合図.take();
            return;
        }
        let 矩形 = egui::Rect::from_min_size(
            egui::pos2(領域.left(), 領域.top() + 位置.上端),
            egui::vec2(領域.width(), 位置.高さ),
        );
        // @rejected 動きを付ける。動いている間は毎回求め直すことになり、利用者の転がしと取り合う時間が延びる。
        中身.scroll_to_rect_animation(矩形, None, egui::style::ScrollAnimation::none());
        self.合図.set求めた位置(位置);
        中身.ctx().request_repaint();
    }
}
