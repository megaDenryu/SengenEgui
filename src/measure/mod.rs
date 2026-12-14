//! 寸法と割合の単位付きの数値。裸の f32 を寸法として公開APIへ出さないための層である。
//! 生の f32 へ戻すのは egui と OS へ渡す境界だけであり、その API は `eguiへ渡す値`・`osへ渡す値` と名前で明示する。

mod band_range;
mod band_value;
mod dimensionless_ratio;
mod integer_pixel;
mod logical_pixel;
mod logical_rect;
mod non_negative_pixel;
mod pair;
mod ratio;
mod ratio_difference;
mod ratio_rect;
mod ratio_rect_error;
mod side_margin;
mod zoom;
#[path = "大きさの見積もりdef.rs"]
mod 大きさの見積もりdef;
#[path = "帯の全体の範囲の刻み.rs"]
mod 帯の全体の範囲の刻み;
#[path = "置ける範囲def.rs"]
mod 置ける範囲def;
#[path = "長さの上限def.rs"]
mod 長さの上限def;
#[path = "物理画素def.rs"]
mod 物理画素def;
#[path = "物理画素の位置def.rs"]
mod 物理画素の位置def;
#[path = "物理画素の大きさdef.rs"]
mod 物理画素の大きさdef;
#[path = "物理画素の矩形def.rs"]
mod 物理画素の矩形def;

pub(crate) use band_range::範囲との位置関係;
pub use band_range::{帯の全体の範囲, 帯の全体の範囲の不正};
pub use band_value::{帯の値, 帯の値の差};
pub(crate) use dimensionless_ratio::次元の無い比;
pub use integer_pixel::{余白の画素, 整数画素の範囲外, 角丸の画素, 角丸画素};
pub use logical_pixel::{画素, 論理画素};
pub use logical_rect::論理画素の矩形;
pub(crate) use non_negative_pixel::負でない論理画素;
pub use pair::{画素の組, 縦横の論理画素};
pub use ratio::{割合, 割合の範囲外};
pub use ratio_difference::{割合の差, 縦横の割合の差};
pub use ratio_rect::割合で表した矩形;
pub use ratio_rect_error::割合で表した矩形の不正;
pub use side_margin::{上下左右の余白, 余白画素};
pub use zoom::{拡大率, 拡大率の範囲外};
pub use 大きさの見積もりdef::大きさの見積もり;
pub use 置ける範囲def::置ける範囲;
pub use 物理画素def::物理画素;
pub use 物理画素の位置def::物理画素の位置;
pub use 物理画素の大きさdef::物理画素の大きさ;
pub use 物理画素の矩形def::物理画素の矩形;
pub use 長さの上限def::長さの上限;

/// 倍精度の小数（f64）を、egui が使う単精度の小数（f32）の最も近い値へ丸める。単精度の範囲を超える値は無限大になる。
/// lint が `as` による変換を禁じているため、egui の数の変換を使う。
fn 単精度の小数へ丸める(値: f64) -> f32 {
    <f32 as egui::emath::Numeric>::from_f64(値)
}
