//! タブバーの描画結果。タブの帯を描いて得た、タブの出来事と、置いたタブである。

use super::タブの出来事def::タブの出来事;
use crate::tree::container::docking::置いたタブdef::置いたタブ;

/// タブバーの描画結果とは、タブの帯を描いて得た、タブの出来事と、前に出ているタブと、奥のタブ（左から）の組のことである。
pub(in crate::tree::container::docking) struct タブバーの描画結果<'描画, P> {
    pub(in crate::tree::container::docking) 出来事list: Vec<タブの出来事<P>>,
    pub(in crate::tree::container::docking) 前のタブ: Option<置いたタブ<'描画, P>>,
    pub(in crate::tree::container::docking) 奥のタブlist: Vec<置いたタブ<'描画, P>>,
}
