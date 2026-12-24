//! タブの振り分け。タブバーに並べるタブと、「…」のメニューに入れるタブを、1つの計算から決める。
//! 前に出ているタブは必ず並べる。残りの幅には、前に出ているタブ以外を先頭から入るだけ並べる。

use crate::measure::論理画素;
use crate::tree::container::メニューにまとめる詰め込みdef::メニューにまとめる詰め込み;
use crate::tree::container::置き終えた位置def::置き終えた位置;

/// タブの振り分けとは、タブバーに並べるタブと、「…」のメニューに入れるタブの組のことである。どちらも枠の持つ順である。
pub(super) struct タブの振り分け<T> {
    並べるタブlist: Vec<T>,
    まとめるタブlist: Vec<T>,
}

impl<T> タブの振り分け<T> {
    pub(super) fn from全部を並べる(タブlist: Vec<T>) -> Self {
        Self {
            並べるタブlist: タブlist,
            まとめるタブlist: Vec::new(),
        }
    }

    /// タブと幅の組を、枠の持つ順で受ける。前に出ているタブは、幅が足りなくても並べる側に入る。
    pub(super) fn from幅(
        幅つきのタブlist: Vec<(T, 論理画素)>,
        前のタブの番号: Option<usize>,
        タブの間隔: 論理画素,
        詰め込み: &メニューにまとめる詰め込み,
    ) -> Self {
        let mut 詰める順list: Vec<(usize, (T, 論理画素))> =
            幅つきのタブlist.into_iter().enumerate().collect();
        // @contract 安定な並べ替えなので、前に出ているタブが先頭に来て、残りは枠の持つ順のままになる。
        詰める順list.sort_by_key(|(番号, _)| Some(*番号) != 前のタブの番号);
        let mut 右端 = 論理画素::生成する(0.0);
        let mut 置き終えた位置list = Vec::with_capacity(詰める順list.len());
        for (順, (_, (_, 幅))) in 詰める順list.iter().enumerate() {
            if 順 > 0 {
                右端 = 右端 + タブの間隔;
            }
            右端 = 右端 + *幅;
            置き終えた位置list.push(置き終えた位置 {
                子の終わり: 右端,
                次に置く位置: 右端,
            });
        }
        let 前のタブの数 = usize::from(前のタブの番号.is_some());
        let 並べる数 = 詰め込み
            .calc並べる数(&置き終えた位置list)
            .max(前のタブの数)
            .min(詰める順list.len());
        let まとめる側 = 詰める順list.split_off(並べる数);
        Self {
            並べるタブlist: 枠の持つ順に戻す(詰める順list),
            まとめるタブlist: 枠の持つ順に戻す(まとめる側),
        }
    }

    pub(super) fn 並べるタブlist(&self) -> &[T] {
        &self.並べるタブlist
    }

    pub(super) fn まとめるタブlist(&self) -> &[T] {
        &self.まとめるタブlist
    }
}

fn 枠の持つ順に戻す<T>(mut 番号つきlist: Vec<(usize, (T, 論理画素))>) -> Vec<T> {
    番号つきlist.sort_by_key(|(番号, _)| *番号);
    番号つきlist.into_iter().map(|(_, (タブ, _))| タブ).collect()
}

#[cfg(test)]
#[path = "タブの振り分け足場tests.rs"]
mod 足場tests;
