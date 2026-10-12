//! 枠。パネルを置く長方形の場所であり、置いたパネルをタブとして重ね、そのうち1つを前に出す。
//! タブが1つも無い枠は作れない。タブが無くなる書き換えは、枠を消すことを呼び出し側へ知らせる。

use super::error::枠の生成Error;

/// 枠とは、パネルを置く長方形の場所のことである。1つ以上のパネルをタブとして重ね、そのうち1つを前に出す。
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(try_from = "枠の保存の形<P>")]
pub struct 枠<P> {
    タブ: Vec<P>,
    前のタブ: usize,
}

/// 枠の保存の形とは、保存した枠を読むときに、タブの数と前のタブの番号を確かめる前に受け取る形のことである。
#[derive(serde::Deserialize)]
struct 枠の保存の形<P> {
    タブ: Vec<P>,
    前のタブ: usize,
}

impl<P> TryFrom<枠の保存の形<P>> for 枠<P> {
    type Error = 枠の生成Error;

    fn try_from(形: 枠の保存の形<P>) -> Result<Self, Self::Error> {
        if 形.前のタブ >= 形.タブ.len() {
            return Err(枠の生成Error::前のタブが範囲の外);
        }
        Self::try_fromタブ(形.タブ).map(|枠| Self {
            前のタブ: 形.前のタブ,
            ..枠
        })
    }
}

impl<P> 枠<P> {
    /// タブの並びから枠を作る。最初のタブを前に出す。タブが無ければ理由を返す。
    pub fn try_fromタブ(タブ: Vec<P>) -> Result<Self, 枠の生成Error> {
        if タブ.is_empty() {
            return Err(枠の生成Error::タブが無い);
        }
        Ok(Self {
            タブ, 前のタブ: 0
        })
    }

    /// パネル1つだけをタブに持つ枠。
    pub(crate) fn from一つのパネル(パネル: P) -> Self {
        Self {
            タブ: vec![パネル],
            前のタブ: 0,
        }
    }

    /// 左から順に並べたタブのパネル。
    pub fn タブ(&self) -> &[P] {
        &self.タブ
    }

    /// 前に出しているタブの番号。左端のタブが0である。
    pub fn 前のタブの番号(&self) -> usize {
        self.前のタブ
    }
}

impl<P: PartialEq> 枠<P> {
    /// 前に出しているタブのパネル。
    pub fn 前のパネル(&self) -> Option<&P> {
        self.タブ.get(self.前のタブ)
    }

    /// パネルをタブとして持っているか。
    pub fn パネルを持つか(&self, パネル: &P) -> bool {
        self.タブ.contains(パネル)
    }

    /// パネルのタブを前に出した枠。パネルを持たないなら同じ枠を返す。
    pub(crate) fn with前に出す(self, パネル: &P) -> Self {
        match self.タブ.iter().position(|タブ| タブ == パネル) {
            Some(番号) => Self {
                前のタブ: 番号,
                ..self
            },
            None => self,
        }
    }

    /// パネルを右端のタブとして足し、前に出した枠。
    pub(crate) fn withタブを足す(mut self, パネル: P) -> Self {
        self.タブ.push(パネル);
        self.前のタブ = self.タブ.len() - 1;
        self
    }

    /// パネルのタブを除いた枠。タブが無くなるなら None を返す。パネルを持たないなら同じ枠を返す。
    /// 前に出していたタブか、それより左のタブを除いたときは、前に出すタブを1つ左へずらす。
    pub(crate) fn パネルを除いた枠(mut self, パネル: &P) -> Option<Self> {
        let Some(番号) = self.タブ.iter().position(|タブ| タブ == パネル) else {
            return Some(self);
        };
        self.タブ.remove(番号);
        if self.タブ.is_empty() {
            return None;
        }
        if self.前のタブ >= 番号 && self.前のタブ > 0 {
            self.前のタブ -= 1;
        }
        Some(self)
    }
}
