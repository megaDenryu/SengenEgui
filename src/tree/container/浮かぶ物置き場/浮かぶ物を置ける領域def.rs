//! 浮かぶ物を置ける領域。パネルを置いた後の残りの範囲から取る。

use super::{
    パネルを置いた後の残り,
    浮かぶ物を開く基準,
    置き場所の候補::{上か下の中央の候補を作る, 点の近くの候補を作る},
};

/// 浮かぶ物を置ける領域とは、画面から固定したツールバーとパネルを除いた、浮かぶ物を置いてよい範囲のことである。
/// 除くパネルは、egui の本体へ直接置いたパネルと、Ui の中に置いた画面の縁に付くパネル(判定は `縁の種類::画面の縁に付くか`、残りは `パネルを置いた後の残り`)である。
/// 同じ描画でパネルを置いた後の残りから取り、前の描画の値を覚えない。
/// 注意: 取る時点までに描いたパネルだけが除かれる。浮かぶ物は、パネルを描いた後に描く順で使う。
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct 浮かぶ物を置ける領域 {
    矩形: egui::Rect,
}

impl 浮かぶ物を置ける領域 {
    /// パネルを置いた後の残りから作る。今の描画で Ui の中に画面の縁に付くパネルを置いていればその残りを、置いていなければ egui の残りの範囲を使う。
    /// パネルが画面を使い切った回は、置く場所を失わないよう画面の全体を領域にする。
    pub(crate) fn from残りの範囲(eguiの本体: &egui::Context) -> Self {
        let 残り = パネルを置いた後の残り::find今の描画の矩形(eguiの本体)
            .unwrap_or_else(|| eguiの本体.available_rect());
        let 矩形 = if 残り.is_positive() {
            残り
        } else {
            eguiの本体.screen_rect()
        };
        Self { 矩形 }
    }

    /// 画面の座標で持つ領域を、変換のある層の座標へ変換する。変換が無ければそのままである。層の座標で子を描く浮かぶ物が、その層の中で置き場所を決めるために使う。
    pub(crate) fn to層の座標(self, 変換: Option<egui::emath::TSTransform>) -> Self {
        Self {
            矩形: 変換.map_or(self.矩形, |変換| 変換 * self.矩形),
        }
    }

    /// 領域の矩形。
    pub(crate) fn 矩形(self) -> egui::Rect {
        self.矩形
    }

    /// 領域の中央の点。
    pub(crate) fn 中央(self) -> egui::Pos2 {
        self.矩形.center()
    }

    /// 矩形を、領域の内側へ平行移動した矩形を返す。領域より大きい軸は、領域の左か上に合わせる。
    pub(crate) fn calc領域へ収めた矩形(self, 矩形: egui::Rect) -> egui::Rect {
        let 左 = (self.矩形.max.x - 矩形.width())
            .min(矩形.min.x)
            .max(self.矩形.min.x);
        let 上 = (self.矩形.max.y - 矩形.height())
            .min(矩形.min.y)
            .max(self.矩形.min.y);
        egui::Rect::from_min_size(egui::pos2(左, 上), 矩形.size())
    }

    // 矩形が領域の内側に収まっているか。
    fn 収まるか(self, 矩形: egui::Rect) -> bool {
        self.矩形.contains_rect(矩形)
    }

    /// 基準の近くに、指定した大きさの浮かぶ物を置く矩形を計算する。
    pub(crate) fn calc基準から置く矩形(
        self,
        基準: 浮かぶ物を開く基準,
        大きさ: egui::Vec2,
    ) -> egui::Rect {
        match 基準 {
            浮かぶ物を開く基準::ポインタの位置(位置) => {
                self.calc点の近くに置く矩形(位置.eguiの位置へ渡す値(), 大きさ, None)
            }
            浮かぶ物を開く基準::部品の矩形(矩形) => {
                let 部品 = 矩形.eguiへ渡す値();
                self.calc点の近くに置く矩形(部品.left_top(), 大きさ, Some(部品))
            }
            浮かぶ物を開く基準::領域の中央 => {
                self.calc点の近くに置く矩形(self.中央() - 大きさ * 0.5, 大きさ, None)
            }
        }
    }

    /// 点の近くに、浮かぶ物を置く矩形を計算する。避ける矩形が無ければ点を左上にして開く候補から、あれば避ける矩形の外へ開く候補から選ぶ(候補の順は `点の近くの候補を作る`)。
    /// 領域に収まる最初の候補を採る。収まる候補が無いときの選び方は、`候補から選ぶ` にある。
    pub(crate) fn calc点の近くに置く矩形(
        self,
        点: egui::Pos2,
        大きさ: egui::Vec2,
        避ける矩形: Option<egui::Rect>,
    ) -> egui::Rect {
        self.候補から選ぶ(点の近くの候補を作る(点, 大きさ, 避ける矩形), 避ける矩形)
    }

    /// 基準の矩形の上の中央に、浮かぶ物を置く矩形を計算する。領域に収まらないときは下の中央に置く(候補の順は `上か下の中央の候補を作る`)。
    /// どちらも収まらないときの選び方は、`calc点の近くに置く矩形` と同じである。
    pub(crate) fn calc上か下の中央に置く矩形(
        self,
        基準: egui::Rect,
        大きさ: egui::Vec2,
    ) -> egui::Rect {
        self.候補から選ぶ(上か下の中央の候補を作る(基準, 大きさ), Some(基準))
    }

    // 候補のうち、領域に収まる最初の候補を採る。収まる候補が無いときは、候補を領域へ寄せた結果のうち、避ける矩形と重ならない最初の候補を採り、
    // それも無ければ第1候補を領域へ寄せる。
    fn 候補から選ぶ<const N: usize>(
        self,
        候補: [egui::Rect; N],
        避ける矩形: Option<egui::Rect>,
    ) -> egui::Rect {
        候補
            .into_iter()
            .find(|矩形| self.収まるか(*矩形))
            .or_else(|| {
                候補
                    .into_iter()
                    .map(|矩形| self.calc領域へ収めた矩形(矩形))
                    .find(|矩形| 避ける矩形.is_none_or(|避ける| !避ける.intersects(*矩形)))
            })
            .unwrap_or_else(|| self.calc領域へ収めた矩形(候補[0]))
    }
}
