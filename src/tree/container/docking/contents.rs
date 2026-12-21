//! パネルの中身。利用する側がパネルごとに組んだノードと、タブに出す題名と、枠の中での見せ方の組である。
//! 部品は並べ方のどの枠にどのパネルがあるかを知っており、中身はパネルの識別子で探す。

use super::content_usage::中身が使った範囲;
use crate::icon::アイコン;
use crate::measure::論理画素の矩形;
use crate::panel_layout::枠の木;
use crate::tree::ノード;
use crate::tree::区画の測り方list::区画の測り方List;

/// 中身の見せ方とは、枠の中の中身の下に地を塗り（地は枠の描き手が塗る）、入りきらない中身を縦にスクロールさせるかの区別のことである。
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum 中身の見せ方 {
    地を塗ってスクロールする,
    地を塗らずスクロールしない,
}

/// パネルの中身とは、パネルの識別子と、タブの題名と、枠の中に描くノードと、その見せ方の組のことである。
pub(super) struct パネルの中身<M, P> {
    pub(super) パネル: P,
    pub(super) 題名: String,
    pub(super) ノード: ノード<M>,
    pub(super) 見せ方: 中身の見せ方,
}

impl<M: Clone, P: std::hash::Hash> パネルの中身<M, P> {
    /// 中身を枠の中へ描き、子が使った矩形を見えている範囲に限って返す。中身の識別子はパネルごとに分ける。
    /// 使った矩形は、中央パネルや重ねた子の中まで、描いたノードの矩形を集めて求める（`区画の測り方List`）。
    pub(super) fn 描く(
        &self,
        ui: &mut egui::Ui,
        矩形: egui::Rect,
        発行した応答: &mut Vec<M>,
    ) -> 中身が使った範囲 {
        let 設定 = egui::UiBuilder::new()
            .id_salt(("パネルの中身", &self.パネル))
            .max_rect(矩形)
            .layout(egui::Layout::top_down(egui::Align::Min));
        let mut 内側 = ui.new_child(設定);
        内側.set_clip_rect(矩形.intersect(ui.clip_rect()));
        let 使った矩形 =
            区画の測り方List::測りながら描く(&mut 内側, |内側| match self.見せ方 {
                中身の見せ方::地を塗ってスクロールする => {
                    egui::ScrollArea::vertical()
                        .id_salt(("パネルの中身のスクロール", &self.パネル))
                        .auto_shrink([false, false])
                        .show(内側, |中| {
                            self.ノード.描画する(中, 発行した応答);
                        });
                }
                中身の見せ方::地を塗らずスクロールしない => {
                    self.ノード.描画する(内側, 発行した応答);
                }
            });
        if 内側.is_sizing_pass() || !内側.is_visible() {
            return 中身が使った範囲::測っていない;
        }
        match 使った矩形.map(|矩形| 矩形.intersect(内側.clip_rect())) {
            Some(見えている矩形) if 見えている矩形.is_positive() => {
                中身が使った範囲::矩形(論理画素の矩形::eguiの矩形から作る(
                    見えている矩形,
                ))
            }
            Some(_) | None => 中身が使った範囲::何も使っていない,
        }
    }
}

/// パネルの中身Listとは、利用する側が置いたパネルの中身を、置いた順に並べたもののことである。
pub(super) struct パネルの中身List<M, P> {
    並び: Vec<パネルの中身<M, P>>,
    アイコンの並び: Vec<(P, アイコン)>,
}

impl<M, P: PartialEq> パネルの中身List<M, P> {
    pub(super) fn empty() -> Self {
        Self {
            並び: Vec::new(),
            アイコンの並び: Vec::new(),
        }
    }

    /// 中身を足した並び。同じパネルの中身を2回置いたら、後に置いた中身で置き換える。
    pub(super) fn with中身を足す(mut self, 中身: パネルの中身<M, P>) -> Self {
        self.並び.retain(|置いた| 置いた.パネル != 中身.パネル);
        self.並び.push(中身);
        self
    }

    /// タブの題名の前に置くアイコンを決めた並び。同じパネルへ2回決めたら、後に決めたもので置き換える。中身の有無とは別に覚える。
    pub(super) fn withアイコンを置く(
        mut self, パネル: P, アイコン: アイコン
    ) -> Self {
        self.アイコンの並び.retain(|(置いた, _)| *置いた != パネル);
        self.アイコンの並び.push((パネル, アイコン));
        self
    }

    /// パネルのタブの題名の前のアイコン。決めていなければ無い。
    pub(super) fn アイコン(&self, パネル: &P) -> Option<アイコン> {
        self.アイコンの並び
            .iter()
            .find(|(置いた, _)| 置いた == パネル)
            .map(|(_, アイコン)| *アイコン)
    }

    pub(super) fn find(&self, パネル: &P) -> Option<&パネルの中身<M, P>> {
        self.並び.iter().find(|中身| 中身.パネル == *パネル)
    }

    /// パネルのタブの題名。中身を置いていないパネルは空の題名にする。
    pub(super) fn 題名(&self, パネル: &P) -> &str {
        self.find(パネル).map_or("", |中身| 中身.題名.as_str())
    }

    /// 木の左か上の枠の、前に出しているパネルの題名。メインでないウインドウの OS の題名に使う。
    pub(super) fn 最初の枠の題名(&self, 木: &枠の木<P>) -> String {
        let 前のパネル = 木.iter枠().next().and_then(|枠| 枠.前のパネル());
        前のパネル.map_or_else(String::new, |パネル| self.題名(パネル).to_owned())
    }
}
