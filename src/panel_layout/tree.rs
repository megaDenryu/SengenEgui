//! 枠の木。1つのウインドウの中の枠を、縦か横の分割を重ねた2分木で表す。葉が枠であり、分割は2つの子と、前の子が占める比率を持つ。
//! 枠を足す・消す・分ける書き換えは、枠ごとの書き換えを1つの走査で当てる `枠を書き換えた木` へまとめる。
//! 子が消えた分割は残った子に置き換わるため、消えた枠の場所を隣の枠が占める。

use super::error::枠の生成Error;
use super::frame::枠;
use super::split::{分割の側, 分割の向き, 枠の分割};
use crate::measure::割合;

/// 枠の木とは、1つのウインドウの中の枠を、縦か横の分割を重ねて表した2分木のことである。
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum 枠の木<P> {
    /// パネルをタブとして重ねる1つの枠。
    枠(枠<P>),
    /// 2つの子へ分けた場所。
    分割(Box<枠の分割<P>>),
}

/// 枠の書き換えとは、木の1つの枠をどう置き換えるかの区別のことである。
pub(crate) enum 枠の書き換え<P> {
    残す(枠<P>),
    消す,
    分ける(枠の分割<P>),
}

impl<P> 枠の木<P> {
    /// タブの並びから、枠1つだけの木を作る。最初のタブを前に出す。タブが無ければ理由を返す。
    pub fn try_fromタブ(タブ: Vec<P>) -> Result<Self, 枠の生成Error> {
        枠::try_fromタブ(タブ).map(Self::枠)
    }

    /// 2つの木を、向きと前の木の比率で並べた木を作る。
    pub fn from分割(向き: 分割の向き, 前の比率: 割合, 前: Self, 後: Self) -> Self {
        Self::分割(Box::new(枠の分割::new(向き, 前の比率, 前, 後)))
    }

    /// 木の枠を、左か上の枠から順に並べた並び。
    pub fn iter枠(&self) -> impl Iterator<Item = &枠<P>> {
        let mut 並び = Vec::new();
        self.枠を順に積む(&mut 並び);
        並び.into_iter()
    }

    /// 木のいちばん広い枠。広さは、木の全体に対する面積の割合で比べる。同じ広さの枠が複数あれば、左か上の枠を選ぶ。
    pub fn find最も広い枠(&self) -> Option<&枠<P>> {
        let mut 並び = Vec::new();
        self.枠と面積を順に積む(1.0, &mut 並び);
        並び
            .into_iter()
            .reduce(|最も広い, 次| {
                if 次.1 > 最も広い.1 {
                    次
                } else {
                    最も広い
                }
            })
            .map(|(枠, _)| 枠)
    }

    fn 枠と面積を順に積む<'a>(&'a self, 面積: f32, 並び: &mut Vec<(&'a 枠<P>, f32)>) {
        match self {
            Self::枠(枠) => 並び.push((枠, 面積)),
            Self::分割(分割) => {
                let 前の比率 = 分割.前の比率.eguiへ渡す値();
                分割.前.枠と面積を順に積む(面積 * 前の比率, 並び);
                分割.後.枠と面積を順に積む(面積 * (1.0 - 前の比率), 並び);
            }
        }
    }

    fn 枠を順に積む<'a>(&'a self, 並び: &mut Vec<&'a 枠<P>>) {
        match self {
            Self::枠(枠) => 並び.push(枠),
            Self::分割(分割) => {
                分割.前.枠を順に積む(並び);
                分割.後.枠を順に積む(並び);
            }
        }
    }

    /// 木のすべての枠へ書き換えを当てた木。枠がすべて消えたら None を返す。片方の子が消えた分割は、残った子に置き換わる。
    pub(crate) fn 枠を書き換えた木(
        self,
        書き換え: &mut impl FnMut(枠<P>) -> 枠の書き換え<P>,
    ) -> Option<Self> {
        match self {
            Self::枠(枠) => match 書き換え(枠) {
                枠の書き換え::残す(枠) => Some(Self::枠(枠)),
                枠の書き換え::消す => None,
                枠の書き換え::分ける(分割) => Some(Self::分割(Box::new(分割))),
            },
            Self::分割(分割) => {
                let 枠の分割 {
                    向き,
                    前の比率,
                    前,
                    後,
                } = *分割;
                match (前.枠を書き換えた木(書き換え), 後.枠を書き換えた木(書き換え))
                {
                    (Some(前), Some(後)) => Some(Self::from分割(向き, 前の比率, 前, 後)),
                    (Some(残った), None) | (None, Some(残った)) => Some(残った),
                    (None, None) => None,
                }
            }
        }
    }

    /// たどる側の並びが指す分割の比率を置き換えた木。並びが分割を指さないなら同じ木を返す。
    pub(crate) fn with分割の比率(self, たどる側: &[分割の側], 比率: 割合) -> Self {
        let Self::分割(分割) = self else {
            return self;
        };
        let mut 分割 = *分割;
        match たどる側.split_first() {
            None => 分割.前の比率 = 比率,
            Some((分割の側::前, 残り)) => 分割.前 = 分割.前.with分割の比率(残り, 比率),
            Some((分割の側::後, 残り)) => 分割.後 = 分割.後.with分割の比率(残り, 比率),
        }
        Self::分割(Box::new(分割))
    }
}
