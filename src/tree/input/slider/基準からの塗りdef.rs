//! @purpose スライダーの軌道を、基準の値の所からつまみの縁まで塗り、値が基準からどちらへどれだけ離れているかを見せる。
//! @external egui 0.32.3 の `Slider` は、軌道とつまみを続けて描き、その間へ図形を入れる所を持たない。左端からの塗り(`trailing_fill`)は、塗り始める値を選べない。
//! @rejected つまみの中心まで塗ってから、つまみを描き直す形は採らない。使えない部品では色が薄まっているので、重ねた所だけ濃くなる。

use std::ops::RangeInclusive;

use super::{スライダーの向き, スライダー型};
use crate::eguiの図形;
use crate::部品の描き手の差し替え::図形の場所;

const 縁取りの太さ: f32 = 1.0;

/// @contract スライダーを描く前に作り、描いた直後に `描く` を呼ぶ。
pub(super) struct 基準からの塗り {
    基準: f64,
    範囲: RangeInclusive<f64>,
    スライダーを描く前の場所: 図形の場所,
}

struct 描かれた軌道とつまみ {
    軌道: egui::Rect,
    つまみの横の範囲: egui::Rangef, // @contract つまみの輪郭の線を含む
}

impl<M, 数: egui::emath::Numeric> スライダー型<M, 数> {
    /// 軌道を、基準の値の所からつまみの縁まで、選ばれたものの地の色で塗り、字の色の細い線で縁取る。基準から変えた量と向きを見せるときに使う。
    /// @contract 横に置いた、等間隔の目盛りのスライダーでだけ効く。縦に置いたとき(`向き`)と、`桁ごとの目盛りにする` を指定したときは塗らない。
    /// @contract 大きさ・つまみの操作・発する応答は、指定しないときと同じである。
    /// @contract つまみには重ねない。値が基準と同じときと、基準の所がつまみに隠れるほど値が近いときは、塗りが見えない。基準が範囲の外なら、範囲の端から塗る。
    pub fn 基準の値から塗る(mut self, 基準: 数) -> Self {
        self.塗る基準 = Some(基準);
        self
    }

    pub(super) fn 基準からの塗りを始める(
        &self,
        ui: &egui::Ui,
    ) -> Option<基準からの塗り> {
        let 基準 = self.塗る基準?;
        if self.向き == スライダーの向き::縦 || self.桁ごとの目盛りにする {
            return None;
        }
        Some(基準からの塗り {
            基準: 基準.to_f64(),
            範囲: self.範囲.start().to_f64()..=self.範囲.end().to_f64(),
            スライダーを描く前の場所: 図形の場所::取る(ui.painter().clone()),
        })
    }
}

impl 基準からの塗り {
    pub(super) fn 描く(self, ui: &egui::Ui) {
        let Some(描かれたもの) = self.find描かれた軌道とつまみ() else {
            return;
        };
        let 基準の位置 = self.calc基準の位置(ui, 描かれたもの.軌道.x_range());
        let つまみ = 描かれたもの.つまみの横の範囲;
        let 塗る横の範囲 = if 基準の位置 < つまみ.min {
            egui::Rangef::new(基準の位置, つまみ.min)
        } else if つまみ.max < 基準の位置 {
            egui::Rangef::new(つまみ.max, 基準の位置)
        } else {
            return;
        };
        ui.painter().rect(
            egui::Rect::from_x_y_ranges(塗る横の範囲, 描かれたもの.軌道.y_range()),
            egui::CornerRadius::ZERO,
            ui.visuals().selection.bg_fill,
            egui::Stroke::new(縁取りの太さ, ui.visuals().text_color()),
            egui::StrokeKind::Inside,
        );
    }

    // @external egui 0.32.3 の `Slider` は、軌道の矩形、つまみ(円か矩形)の順に描き、見える範囲の外ではどちらも描かない。
    // @contract つまみの位置は、描かれた図形から読む。引いている間も、この描画で動いた後の位置になる。
    fn find描かれた軌道とつまみ(&self) -> Option<描かれた軌道とつまみ> {
        let 図形list = self.スライダーを描く前の場所.直後に描かれた図形list(2);
        let (軌道, つまみの横の範囲) = match 図形list.as_slice() {
            [eguiの図形::Rect(軌道), eguiの図形::Circle(円)] => (
                軌道,
                egui::Rangef::point(円.center.x).expand(円.radius + 円.stroke.width / 2.0),
            ),
            [eguiの図形::Rect(軌道), eguiの図形::Rect(四角)] => {
                (軌道, 四角.rect.x_range())
            }
            _ => return None,
        };
        Some(描かれた軌道とつまみ {
            軌道: 軌道.rect,
            つまみの横の範囲,
        })
    }

    // @external 幅の無い範囲(始めと終わりが同じ)では、egui はつまみを軌道の中央に置く。
    fn calc基準の位置(&self, ui: &egui::Ui, 軌道: egui::Rangef) -> f32 {
        let 動く範囲 = calcつまみの中心が動く範囲(ui, 軌道);
        if self.範囲.start() == self.範囲.end() {
            return 動く範囲.center();
        }
        <f32 as egui::emath::Numeric>::from_f64(egui::emath::remap_clamp(
            self.基準,
            self.範囲.clone(),
            f64::from(動く範囲.min)..=f64::from(動く範囲.max),
        ))
    }
}

// @external egui 0.32.3 の `Slider` の `add_contents`(太さ)・`handle_radius`・`position_range` と同じ式である。
fn calcつまみの中心が動く範囲(ui: &egui::Ui, 軌道: egui::Rangef) -> egui::Rangef {
    let 太さ = ui
        .text_style_height(&egui::TextStyle::Body)
        .max(ui.spacing().interact_size.y);
    let 半径 = 太さ / 2.5;
    軌道.shrink(match ui.visuals().handle_shape {
        egui::style::HandleShape::Circle => 半径,
        egui::style::HandleShape::Rect { aspect_ratio } => 半径 * aspect_ratio,
    })
}
