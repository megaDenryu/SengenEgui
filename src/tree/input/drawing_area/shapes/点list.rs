//! 図の点List。まとめた円が置く点の並びである。

use std::sync::Arc;

use crate::tree::input::drawing_area::figure_point::図の点;

/// 図の点Listとは、複製しても同じ実体を指す、作った後は中身の変わらない図の点の並びのことである。
/// 等しさは同じ実体かだけで決め、中身は比べない。まとめた図が前に分けた三角形を使い回すかは、この等しさで決まる。
/// 利用する側は、点が変わらないあいだ同じ値を持ち続け、変わったときに新しく作る。
#[derive(Clone, Debug)]
pub struct 図の点List(Arc<[図の点]>);

impl 図の点List {
    pub(super) fn iter(&self) -> impl Iterator<Item = 図の点> + '_ {
        self.0.iter().copied()
    }
}

impl From<Vec<図の点>> for 図の点List {
    fn from(点list: Vec<図の点>) -> Self {
        Self(点list.into())
    }
}

impl PartialEq for 図の点List {
    fn eq(&self, 相手: &Self) -> bool {
        Arc::ptr_eq(&self.0, &相手.0)
    }
}
