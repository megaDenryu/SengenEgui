//! 二次元の描画の欄に置く図形。折れ線・凸多角形（矩形を含む）・円・文字・画像・メッシュと、たくさんの線や円を1つにまとめて
//! 分割を使い回すまとめた線・まとめた円の8種類がある。
//! 図形の位置は図の座標で渡し、描くときに視点で欄の位置へ写す。線の太さ・円の半径・文字の大きさは欄の論理画素で渡し、
//! 視点の拡大縮小で変えない（頂点の丸や数字が拡大で大きくならないため）。画像とメッシュは図の座標を占め、拡大縮小に従う。

mod circle;
mod image;
#[path = "まとめた円.rs"]
mod まとめた円;
#[path = "まとめた図def.rs"]
mod まとめた図def;
#[path = "まとめた線.rs"]
mod まとめた線;
#[path = "使い回すメッシュ.rs"]
mod 使い回すメッシュ;
#[path = "分ける条件def.rs"]
mod 分ける条件def;
#[path = "点list.rs"]
mod 点list;
#[path = "線分list.rs"]
mod 線分list;
mod line_style;
mod mesh;
mod polygon;
mod polyline;
mod text;
mod text_align;

pub use circle::図の円;
pub use image::図の画像;
pub use line_style::線の描き方;
pub use mesh::図のメッシュ;
pub use polygon::図の凸多角形;
pub use polyline::図の折れ線;
pub use text::図の文字;
pub use text_align::文字の寄せ;
pub use まとめた円::図のまとめた円;
pub use まとめた線::図のまとめた線;
pub use 点list::図の点List;
pub use 線分list::図の線分List;

use super::coordinate_map::欄の座標の写し;
use まとめた図def::まとめた図;
use 使い回すメッシュ::使い回して描く;

/// 図形の中身とは、二次元の描画の欄に置く図形の種類ごとの記述の区別のことである。
enum 図形の中身 {
    折れ線(図の折れ線),
    凸多角形(図の凸多角形),
    円(図の円),
    文字(図の文字),
    画像(図の画像),
    メッシュ(図のメッシュ),
    まとめた線(図のまとめた線),
    まとめた円(図のまとめた円),
}

/// 図形とは、二次元の描画の欄に置く1つの図の記述のことである。`図の折れ線` などの各図形から `into()` で作る。
pub struct 図形(図形の中身);

impl 図形 {
    /// 欄の矩形で切り抜いた筆で、この図形を描く。識別子は、まとめた図が分けた三角形を次の描画まで置く一時記憶の鍵である。
    pub(crate) fn 描く(
        &self,
        筆: &egui::Painter,
        写し: &欄の座標の写し,
        識別子: egui::Id,
    ) {
        match &self.0 {
            図形の中身::折れ線(中身) => 中身.描く(筆, 写し),
            図形の中身::凸多角形(中身) => 中身.描く(筆, 写し),
            図形の中身::円(中身) => 中身.描く(筆, 写し),
            図形の中身::文字(中身) => 中身.描く(筆, 写し),
            図形の中身::画像(中身) => 中身.描く(筆, 写し),
            図形の中身::メッシュ(中身) => 中身.描く(筆, 写し),
            図形の中身::まとめた線(中身) => {
                使い回して描く(まとめた図::線(中身.clone()), 筆, 写し, 識別子);
            }
            図形の中身::まとめた円(中身) => {
                使い回して描く(まとめた図::円(中身.clone()), 筆, 写し, 識別子);
            }
        }
    }
}

impl From<図の折れ線> for 図形 {
    fn from(中身: 図の折れ線) -> Self {
        Self(図形の中身::折れ線(中身))
    }
}

impl From<図の凸多角形> for 図形 {
    fn from(中身: 図の凸多角形) -> Self {
        Self(図形の中身::凸多角形(中身))
    }
}

impl From<図の円> for 図形 {
    fn from(中身: 図の円) -> Self {
        Self(図形の中身::円(中身))
    }
}

impl From<図の文字> for 図形 {
    fn from(中身: 図の文字) -> Self {
        Self(図形の中身::文字(中身))
    }
}

impl From<図の画像> for 図形 {
    fn from(中身: 図の画像) -> Self {
        Self(図形の中身::画像(中身))
    }
}

impl From<図のメッシュ> for 図形 {
    fn from(中身: 図のメッシュ) -> Self {
        Self(図形の中身::メッシュ(中身))
    }
}

impl From<図のまとめた線> for 図形 {
    fn from(中身: 図のまとめた線) -> Self {
        Self(図形の中身::まとめた線(中身))
    }
}

impl From<図のまとめた円> for 図形 {
    fn from(中身: 図のまとめた円) -> Self {
        Self(図形の中身::まとめた円(中身))
    }
}
