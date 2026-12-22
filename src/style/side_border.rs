//! 辺ごとの枠線と枠線の線種。上下左右の辺に別々の太さと色の線を引き、枠線を実線でなく破線にする。
//! 辺の線と破線の枠は、枠の外形の矩形へ重ねて描く（角丸には沿わない）。

use crate::measure::{画素, 論理画素};
use crate::style::{スタイル, 枠線の色};

const 破線の線の長さ: 論理画素 = 画素(4.0);
const 破線の隙間の長さ: 論理画素 = 画素(3.0);

/// 枠線の線種とは、枠線を連続した線で引くか、途切れた線で引くかの区別のことである。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum 枠線の線種 {
    /// 連続した線で引く。指定しないときもこの線種である。
    実線,
    /// 4画素の線と3画素の隙間を繰り返す破線で引く。四辺の枠は角丸に沿わない矩形になる。
    破線,
}

/// 辺の枠線とは、枠の1つの辺に引く線の太さと色のことである。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct 辺の枠線 {
    /// 線の太さ。
    pub 太さ: 論理画素,
    /// 線の色。
    pub 色: 枠線の色,
}

impl 辺の枠線 {
    /// 太さと色を指定して作る。
    pub const fn 新規(太さ: 論理画素, 色: 枠線の色) -> Self {
        Self { 太さ, 色 }
    }
}

/// 辺ごとの枠線とは、枠の上下左右の辺それぞれの線のことである。None の辺には線を引かない。
/// 右だけ・下だけの境界線を引くときは `右だけ`・`下だけ` などで作る。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct 辺ごとの枠線 {
    /// 上の辺の線。
    pub 上: Option<辺の枠線>,
    /// 下の辺の線。
    pub 下: Option<辺の枠線>,
    /// 左の辺の線。
    pub 左: Option<辺の枠線>,
    /// 右の辺の線。
    pub 右: Option<辺の枠線>,
}

impl 辺ごとの枠線 {
    /// どの辺にも線を引かない。定数定義で `..辺ごとの枠線::無し` の形の基底に使う。
    pub const 無し: 辺ごとの枠線 = 辺ごとの枠線 {
        上: None,
        下: None,
        左: None,
        右: None,
    };

    /// 上の辺だけに線を引く。
    pub const fn 上だけ(線: 辺の枠線) -> Self {
        Self {
            上: Some(線),
            ..Self::無し
        }
    }

    /// 下の辺だけに線を引く。
    pub const fn 下だけ(線: 辺の枠線) -> Self {
        Self {
            下: Some(線),
            ..Self::無し
        }
    }

    /// 左の辺だけに線を引く。
    pub const fn 左だけ(線: 辺の枠線) -> Self {
        Self {
            左: Some(線),
            ..Self::無し
        }
    }

    /// 右の辺だけに線を引く。
    pub const fn 右だけ(線: 辺の枠線) -> Self {
        Self {
            右: Some(線),
            ..Self::無し
        }
    }
}

impl スタイル {
    /// 辺ごとの枠線と破線の枠を、枠の外形の矩形へ重ねて描く。どちらも指定が無ければ何も描かない。
    pub(crate) fn 辺の線と破線の枠を描く(
        &self,
        描き手: &egui::Painter,
        矩形: egui::Rect,
        見た目: &egui::Visuals,
    ) {
        let 破線か = self.枠線の線種 == Some(枠線の線種::破線);
        if let (true, Some(色)) = (破線か, self.枠線の色を決める(見た目)) {
            let 太さ = self.枠線太さ.unwrap_or(画素(1.0)).eguiへ渡す値();
            let 内側 = 矩形.shrink(太さ / 2.0);
            let 一周 = [
                内側.left_top(),
                内側.right_top(),
                内側.right_bottom(),
                内側.left_bottom(),
                内側.left_top(),
            ];
            self.線を描く(描き手, &一周, egui::Stroke::new(太さ, 色));
        }
        let Some(辺ごと) = self.辺の枠線 else {
            return;
        };
        let 各辺 = [
            (
                辺ごと.上,
                矩形.left_top(),
                矩形.right_top(),
                egui::vec2(0.0, 1.0),
            ),
            (
                辺ごと.下,
                矩形.left_bottom(),
                矩形.right_bottom(),
                egui::vec2(0.0, -1.0),
            ),
            (
                辺ごと.左,
                矩形.left_top(),
                矩形.left_bottom(),
                egui::vec2(1.0, 0.0),
            ),
            (
                辺ごと.右,
                矩形.right_top(),
                矩形.right_bottom(),
                egui::vec2(-1.0, 0.0),
            ),
        ];
        for (辺, 始点, 終点, 内向き) in 各辺 {
            let Some(辺) = 辺 else {
                continue;
            };
            let 太さ = 辺.太さ.eguiへ渡す値();
            let ずれ = 内向き * (太さ / 2.0);
            let 色 = 辺.色.見た目から決める(見た目);
            self.線を描く(
                描き手,
                &[始点 + ずれ, 終点 + ずれ],
                egui::Stroke::new(太さ, 色),
            );
        }
    }

    /// 部品の矩形を内余白の分だけ外へ広げた矩形へ、このスタイルの枠線（実線か破線）と辺の線を描く。場所は取らない。
    /// 部品の中身を描いた後に重ねて描く。
    pub(crate) fn 部品の周りに枠線を描く(
        &self,
        描き手: &egui::Painter,
        部品の矩形: egui::Rect,
        見た目: &egui::Visuals,
    ) {
        let 矩形 = self
            .内余白
            .map_or(部品の矩形, |余白| 部品の矩形 + 余白.eguiへ渡す値());
        let 実線か = self.枠線の線種 != Some(枠線の線種::破線);
        if let (true, Some(色)) = (実線か, self.枠線の色を決める(見た目)) {
            let 太さ = self.枠線太さ.unwrap_or(画素(1.0)).eguiへ渡す値();
            let 角丸 = self.角丸.map_or(egui::CornerRadius::ZERO, |丸み| {
                egui::CornerRadius::same(丸み.eguiへ渡す値())
            });
            let 線 = egui::Stroke::new(太さ, 色);
            描き手.rect_stroke(矩形, 角丸, 線, egui::StrokeKind::Inside);
        }
        self.辺の線と破線の枠を描く(描き手, 矩形, 見た目);
    }

    /// 折れ線を、線種に応じて実線か破線で描く。
    fn 線を描く(&self, 描き手: &egui::Painter, 点列: &[egui::Pos2], 線: egui::Stroke) {
        if self.枠線の線種 == Some(枠線の線種::破線) {
            描き手.extend(egui::Shape::dashed_line(
                点列,
                線,
                破線の線の長さ.eguiへ渡す値(),
                破線の隙間の長さ.eguiへ渡す値(),
            ));
        } else {
            描き手.add(egui::Shape::line(点列.to_vec(), 線));
        }
    }
}
