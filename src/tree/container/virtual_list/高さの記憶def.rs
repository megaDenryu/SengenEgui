//! 高さの記憶。高さを覚える仮想列が、項目ごとの測った高さを、egui の記憶に持つ値である。
//! 高さは、項目の鍵(呼ぶ側が渡す値のハッシュ)で覚え、並び順の番号の表は、鍵から引いて作る。並びの版か項目数が変わったときだけ、鍵から表を作り直し、
//! 鍵が今の並びに無い項目の高さを捨てる。そのため、行の開閉などで番号がずれても高さを取り違えず、もう無い項目の高さが溜まり続けない。

use std::collections::HashMap;

use crate::tree::attach::求めた項目の位置;

const 高さの違いとみなさない幅: f32 = 0.01;

#[derive(Clone, Default)]
pub(super) struct 高さの記憶 {
    並びの版: u64,
    項目数: usize,
    幅: f32,
    高さlist: Vec<Option<f32>>, // 番号の順。まだ測っていない項目は None
    鍵ごとの高さmap: HashMap<u64, f32>,
    描いた幅の最大: f32, // 今の並びになってから描いた項目のうち、いちばん広い幅
}

/// 並びの測りとは、今の見える範囲に入る項目の範囲と、全体の高さの組のことである。
pub(super) struct 並びの測り {
    pub(super) 最初: usize,
    pub(super) 最後: usize,
    pub(super) 最初の上端: f32,
    pub(super) 全体の高さ: f32,
    pub(super) 並べておく項目の上端: Option<f32>,
}

impl 高さの記憶 {
    /// 並びの版と項目数が前と同じなら、そのまま返す。違うときは、鍵から高さの表を作り直し、今の並びに鍵が無い項目の高さを捨てる。
    pub(super) fn 並びに合わせる(
        self,
        並びの版: u64,
        項目数: usize,
        項目の鍵: &dyn Fn(usize) -> u64,
    ) -> Self {
        if self.並びの版 == 並びの版 && self.項目数 == 項目数 {
            return self;
        }
        let mut 鍵ごとの高さmap = HashMap::new();
        let 高さlist = (0..項目数)
            .map(|番号| {
                let 鍵 = 項目の鍵(番号);
                let 高さ = self.鍵ごとの高さmap.get(&鍵).copied();
                if let Some(高さ) = 高さ {
                    鍵ごとの高さmap.insert(鍵, 高さ);
                }
                高さ
            })
            .collect();
        Self {
            並びの版,
            項目数,
            幅: self.幅,
            高さlist,
            鍵ごとの高さmap,
            描いた幅の最大: 0.0,
        }
    }

    /// 項目が幅で折り返して高さが変わるときだけ、幅が変わったら測った高さを全部忘れる。
    pub(super) fn 幅に合わせる(&mut self, 幅: f32, 幅が変わると忘れるか: bool) {
        if 幅が変わると忘れるか && (self.幅 - 幅).abs() > 0.5 {
            self.高さlist.iter_mut().for_each(|高さ| *高さ = None);
            self.鍵ごとの高さmap.clear();
        }
        self.幅 = 幅;
    }

    pub(super) fn 高さ(&self, 番号: usize, 見込み: f32) -> f32 {
        self.高さlist.get(番号).copied().flatten().unwrap_or(見込み)
    }

    /// 項目を上から順に足して、見える範囲(上端と下端は、中身の上端からの距離)に入る最初と最後の項目と、全体の高さを求める。
    /// 作る物は無く、行う仕事は項目の数だけ高さを足すことである。項目数は0より大きいこと。
    pub(super) fn 測る(
        &self,
        見込み: f32,
        間隔: f32,
        見える上端: f32,
        見える下端: f32,
        並べておく項目: Option<usize>,
    ) -> 並びの測り {
        let mut 上端 = 0.0_f32;
        let mut 最初: Option<(usize, f32)> = None;
        let mut 最後 = 0;
        let mut 並べておく項目の上端 = None;
        for (番号, 高さ) in self.高さlist.iter().enumerate() {
            let 下端 = 上端 + 高さ.unwrap_or(見込み);
            if 最初.is_none() && 下端 >= 見える上端 {
                最初 = Some((番号, 上端));
            }
            if 上端 <= 見える下端 {
                最後 = 番号;
            }
            if 並べておく項目 == Some(番号) {
                並べておく項目の上端 = Some(上端);
            }
            上端 = 下端 + 間隔;
        }
        let 全体の高さ = (上端 - 間隔).max(0.0);
        let 最後の番号 = self.高さlist.len().saturating_sub(1);
        let (最初, 最初の上端) =
            最初.unwrap_or_else(|| (最後の番号, 全体の高さ - self.高さ(最後の番号, 見込み)));
        並びの測り {
            最初,
            最後: 最後.max(最初),
            最初の上端,
            全体の高さ,
            並べておく項目の上端,
        }
    }

    /// 項目の番号の位置(中身の上端からの距離と高さ)。測っていない項目の高さは見込みで数える。番号が項目数以上なら無い。
    pub(super) fn find項目の位置(
        &self,
        番号: usize,
        見込み: f32,
        間隔: f32,
    ) -> Option<求めた項目の位置> {
        let 前の高さ = self.高さlist.get(..番号)?;
        self.高さlist.get(番号)?;
        Some(求めた項目の位置 {
            上端: 前の高さ
                .iter()
                .map(|高さ| 高さ.unwrap_or(見込み) + 間隔)
                .sum(),
            高さ: self.高さ(番号, 見込み),
        })
    }

    /// 全体の高さだけを求める。測った高さが変わった後に、広げる高さを決めるために使う。
    pub(super) fn 全体の高さ(&self, 見込み: f32, 間隔: f32) -> f32 {
        let 合計: f32 = self
            .高さlist
            .iter()
            .map(|高さ| 高さ.unwrap_or(見込み) + 間隔)
            .sum();
        (合計 - 間隔).max(0.0)
    }

    pub(super) fn 幅を覚える(&mut self, 幅: f32) {
        self.描いた幅の最大 = self.描いた幅の最大.max(幅);
    }

    pub(super) fn 描いた幅の最大(&self) -> f32 {
        self.描いた幅の最大
    }

    /// 測った高さを、番号の表と鍵の表の両方に覚える。覚える前の高さ(測っていなければ見込み)と違ったかを返す。
    pub(super) fn 覚える(
        &mut self, 番号: usize, 鍵: u64, 高さ: f32, 見込み: f32
    ) -> bool {
        let Some(覚えている高さ) = self.高さlist.get_mut(番号) else {
            return false;
        };
        let 違ったか =
            (覚えている高さ.unwrap_or(見込み) - 高さ).abs() > 高さの違いとみなさない幅;
        *覚えている高さ = Some(高さ);
        self.鍵ごとの高さmap.insert(鍵, 高さ);
        違ったか
    }
}
