//! 装飾。構造（ノード木）から分離し、名前付き定数として集約する（lib.rs 方針3）。
//! C#版の StyleResolver（GUIStyle 変換のキャッシュ）は、egui に相当する変換工程が
//! 無いため持たない。

mod apply;
mod border_color;
mod button_apply;
mod definition;
mod frame_draw;
mod input_apply;
mod shadow;
mod side_border;
mod theme_background;

pub(crate) use apply::{
    calc_eguiの本体で書体の物理画素へ丸めた1行の高さ, calc書体の物理画素へ丸めた1行の高さ,
};
pub use border_color::枠線の色;
pub use definition::スタイル;
pub use shadow::影の指定;
pub use side_border::{枠線の線種, 辺ごとの枠線, 辺の枠線};
pub use theme_background::背景色のテーマ指定;
