//! まとめた図。三角形への分割を使い回す図形の種類の区別である。

use super::まとめた円::図のまとめた円;
use super::まとめた線::図のまとめた線;
use crate::tree::input::drawing_area::coordinate_map::欄の座標の写し;

/// まとめた図とは、分割を使い回す図形(まとめた線かまとめた円)のことである。
#[derive(Clone, PartialEq)]
pub(super) enum まとめた図 {
    線(図のまとめた線),
    円(図のまとめた円),
}

impl まとめた図 {
    pub(super) fn eguiの図形へ(
        &self,
        写し: &欄の座標の写し,
        足す先: &mut Vec<egui::Shape>,
    ) {
        match self {
            Self::線(線) => 線.eguiの図形へ(写し, 足す先),
            Self::円(円) => 円.eguiの図形へ(写し, 足す先),
        }
    }

    /// @external 破線は egui が画素の格子へ丸めて引くので、原点で分けた三角形を移すと、直接引いた場合と画素がずれる。
    pub(super) fn 平行移動で写せるか(&self) -> bool {
        match self {
            Self::線(線) => !線.破線か(),
            Self::円(_) => true,
        }
    }
}
