//! 図の線分List。まとめた線が引く、2点ずつの線分の並びである。

use std::sync::Arc;

use crate::tree::input::drawing_area::figure_point::図の点;

/// 図の線分Listとは、複製しても同じ実体を指す、作った後は中身の変わらない線分(始点と終点の組)の並びのことである。
/// 等しさは同じ実体かだけで決め、中身は比べない。まとめた図が前に分けた三角形を使い回すかは、この等しさで決まる。
/// 利用する側は、線分が変わらないあいだ同じ値を持ち続け、変わったときに新しく作る。
#[derive(Clone, Debug)]
pub struct 図の線分List(Arc<[[図の点; 2]]>);

impl 図の線分List {
    pub(super) fn iter(&self) -> impl Iterator<Item = [図の点; 2]> + '_ {
        self.0.iter().copied()
    }
}

impl From<Vec<[図の点; 2]>> for 図の線分List {
    fn from(線分list: Vec<[図の点; 2]>) -> Self {
        Self(線分list.into())
    }
}

impl PartialEq for 図の線分List {
    fn eq(&self, 相手: &Self) -> bool {
        Arc::ptr_eq(&self.0, &相手.0)
    }
}
