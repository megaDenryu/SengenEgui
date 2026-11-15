//! パネルの並べ方。メインのウインドウの枠の木と、メインでないウインドウの並びを持つ。
//! 同じパネルを2か所に置かないことを、利用する側が木から作るときと保存した形を読むときに確かめる（invariant.rs・persist.rs）。
//! 操作を当てる計算は apply.rs、置き先へ置く計算は place.rs にある。

use super::frame::枠;
use super::other_window::メインでないウインドウ;
use super::other_window_list::メインでないウインドウList;
use super::tree::{枠の書き換え, 枠の木};
use super::ウインドウの識別子def::ウインドウの識別子;

/// パネルの並べ方とは、どのウインドウのどの枠にどのパネルを置くか、枠をどう分けるか、どのパネルをタブとして重ねるかを合わせたもののことである。
/// 型引数 P は、利用する側がパネルを見分ける値の型である。この型はパネルの種類を知らない。
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(
    try_from = "super::persist::並べ方の保存の形<P>",
    bound(deserialize = "P: serde::Deserialize<'de> + PartialEq")
)]
pub struct パネルの並べ方<P> {
    pub(super) メインのウインドウ: Option<枠の木<P>>,
    pub(super) メインでないウインドウ: メインでないウインドウList<P>,
}

impl<P> パネルの並べ方<P> {
    /// どのウインドウにもパネルを置いていない並べ方。
    pub fn empty() -> Self {
        Self {
            メインのウインドウ: None,
            メインでないウインドウ: メインでないウインドウList::empty(),
        }
    }

    /// メインでないウインドウを、開いた順に並べたもの。
    pub fn メインでないウインドウ(&self) -> &[メインでないウインドウ<P>] {
        self.メインでないウインドウ.並び()
    }

    /// ウインドウの枠の木。ウインドウにパネルが無いか、ウインドウが無ければ None を返す。
    pub fn ウインドウの木(
        &self, ウインドウ: ウインドウの識別子
    ) -> Option<&枠の木<P>> {
        match ウインドウ {
            ウインドウの識別子::メイン => self.メインのウインドウ.as_ref(),
            ウインドウの識別子::メインでない(番号) => self
                .メインでないウインドウ
                .find(番号)
                .map(メインでないウインドウ::木),
        }
    }

    /// パネルが置かれたウインドウの識別子を、メインのウインドウから開いた順に並べたもの。
    pub fn iterウインドウ(&self) -> impl Iterator<Item = ウインドウの識別子> + '_ {
        let メイン = self
            .メインのウインドウ
            .as_ref()
            .map(|_| ウインドウの識別子::メイン);
        メイン
            .into_iter()
            .chain(self.メインでないウインドウ.iter識別子())
    }

    /// 開いているパネルの枠を、ウインドウの順に、各ウインドウの中では左か上の枠から順に並べたもの。
    pub fn iter枠(&self) -> impl Iterator<Item = &枠<P>> {
        self.iterウインドウ()
            .filter_map(|ウインドウ| self.ウインドウの木(ウインドウ))
            .flat_map(枠の木::iter枠)
            .collect::<Vec<_>>()
            .into_iter()
    }

    /// 開いているすべてのパネル。`iter枠` の枠の順に、各枠の中では左のタブから順に並べる。
    pub fn iter開いているパネル(&self) -> impl Iterator<Item = &P> {
        self.iter枠().flat_map(|枠| 枠.タブ().iter())
    }

    /// すべてのウインドウの枠へ書き換えを当てた並べ方。枠が無くなったメインでないウインドウは閉じる。
    pub(super) fn 枠を書き換えた並べ方(
        self,
        mut 書き換え: impl FnMut(枠<P>) -> 枠の書き換え<P>,
    ) -> Self {
        let メインのウインドウ = self
            .メインのウインドウ
            .and_then(|木| 木.枠を書き換えた木(&mut 書き換え));
        let メインでないウインドウ = self
            .メインでないウインドウ
            .with木を書き換える(|木| 木.枠を書き換えた木(&mut 書き換え));
        Self {
            メインのウインドウ,
            メインでないウインドウ,
        }
    }
}

impl<P: PartialEq> パネルの並べ方<P> {
    /// パネルが開いているか。
    pub fn パネルが開いているか(&self, パネル: &P) -> bool {
        self.iter枠().any(|枠| 枠.パネルを持つか(パネル))
    }

    /// パネルが置かれたウインドウ。開いていなければ None を返す。
    pub fn findパネルのウインドウ(
        &self,
        パネル: &P,
    ) -> Option<ウインドウの識別子> {
        self.iterウインドウ().find(|ウインドウ| {
            self.ウインドウの木(*ウインドウ)
                .is_some_and(|木| 木.iter枠().any(|枠| 枠.パネルを持つか(パネル)))
        })
    }

    /// ウインドウのいちばん広い枠の、前に出しているパネル。広さは、ウインドウの全体に対する面積の割合で比べる。
    /// 同じ広さの枠が複数あれば、左か上の枠を選ぶ。ウインドウにパネルが無ければ None を返す。
    pub fn find最も広い枠の前のパネル(
        &self,
        ウインドウ: ウインドウの識別子,
    ) -> Option<&P> {
        self.ウインドウの木(ウインドウ)?
            .find最も広い枠()?
            .前のパネル()
    }
}
