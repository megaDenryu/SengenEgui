//! 図のまとめた線。たくさんの線分を1つの描き方で引き、分けた三角形を使い回す図形である。

use super::線の描き方;
use super::線分list::図の線分List;
use crate::tree::input::drawing_area::coordinate_map::欄の座標の写し;

/// 図のまとめた線とは、線分の並びと、全部の線分に使う線の描き方の組のことである。
/// 見た目は、同じ線分を1本ずつ `図の折れ線` で置いた場合と同じである。欄は、線分と描き方と倍率と画素の条件が同じあいだ、
/// 三角形への分割をやり直さず、前に分けた三角形を置く。
#[derive(Clone, Debug, PartialEq)]
pub struct 図のまとめた線 {
    線分list: 図の線分List,
    描き方: 線の描き方,
}

impl 図のまとめた線 {
    /// 線分の並びと線の描き方から作る。
    pub fn new(線分list: 図の線分List, 描き方: 線の描き方) -> Self {
        Self { 線分list, 描き方 }
    }

    pub(super) fn eguiの図形へ(
        &self,
        写し: &欄の座標の写し,
        足す先: &mut Vec<egui::Shape>,
    ) {
        for 線分 in self.線分list.iter() {
            let 位置の並び = 線分
                .map(|点| 写し.図の点を画面の位置へ写す(点))
                .to_vec();
            self.描き方.位置を結ぶ(位置の並び, false, 足す先);
        }
    }

    pub(super) fn 破線か(&self) -> bool {
        self.描き方.破線か()
    }
}
