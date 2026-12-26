//! ボタンの見た目。ボタンの表示文字列・装飾・有効・大きさの指定と、前のアイコンと説明を共有する扱い(`前のアイコン付きの文字`)へ渡す写しである。応答の型には依存しない。egui のボタンを組む手順は `ボタンの部品を組む.rs` にある。

use crate::icon::アイコン;
use crate::measure::論理画素;
use crate::style::スタイル;
use crate::tree::input::ボタンの中身の寄せkind::ボタンの中身の寄せKind;
use crate::tree::input::前のアイコン付きの文字def::前のアイコン付きの文字;
use crate::tree::input::前の絵kind::前の絵Kind;
use crate::tree::文字の折り返し方Kind;
use crate::色;
use crate::部品の描き手の差し替え::{描き手へ渡す印, 部品の種類};

/// ボタンの見た目とは、ボタンの表示文字列と、装飾と、有効・最小幅・小さい・枠なし・前のアイコン・強調色の上・文字の折り返し方・中身の寄せ・描き手へ渡す印・危険な操作の色・押せないときの説明の指定の組のことである。
/// 応答と写す文字列は持たない。
pub(super) struct ボタンの見た目 {
    pub(super) 表示文字列: String,
    pub(super) 装飾値: スタイル,
    pub(super) 有効指定: bool,
    pub(super) 最小幅指定: Option<論理画素>,
    pub(super) 小さい指定: bool,
    pub(super) 枠なし指定: bool,
    pub(super) 前のアイコン: Option<アイコン>,
    pub(super) 前のアイコンの一辺指定: Option<論理画素>,
    pub(super) 強調色の上: bool,
    pub(super) 折り返し方: 文字の折り返し方Kind,
    pub(super) 寄せ: ボタンの中身の寄せKind,
    pub(super) アイコンの説明: Option<String>, // アイコンだけのボタンが必ず持つ説明。文字つきのボタンは持たない
    pub(super) 印: Option<描き手へ渡す印>,
    pub(super) 危険な操作: bool,
    pub(super) 押せないときの説明: Option<String>,
}

impl ボタンの見た目 {
    pub(super) fn 新規(表示文字列: String) -> Self {
        Self {
            表示文字列,
            装飾値: スタイル::無指定,
            有効指定: true,
            最小幅指定: None,
            小さい指定: false,
            枠なし指定: false,
            前のアイコン: None,
            前のアイコンの一辺指定: None,
            強調色の上: false,
            折り返し方: 文字の折り返し方Kind::折り返さない,
            寄せ: ボタンの中身の寄せKind::置く先の配置に従う,
            アイコンの説明: None,
            印: None,
            危険な操作: false,
            押せないときの説明: None,
        }
    }

    /// 装飾が文字の色を決めておらず、強調色の上にも置かないボタンに、描き手が答えた文字の色を当てた装飾。
    pub(super) fn with描き手の文字の色(&self, 色: Option<色>) -> スタイル {
        if self.装飾値.文字色.is_some() || self.強調色の上 {
            return self.装飾値;
        }
        スタイル {
            文字色: 色,
            ..self.装飾値
        }
    }

    /// 前のアイコンと説明を、文字つきボタンと共有する扱いへ渡すために、借りた値の組にする。
    pub(super) fn 前のアイコン付き(&self) -> 前のアイコン付きの文字<'_> {
        前のアイコン付きの文字 {
            表示文字列: &self.表示文字列,
            前の絵: self.前のアイコン.map(前の絵Kind::アイコン),
            前のアイコンの一辺指定: self.前のアイコンの一辺指定,
            説明: self.アイコンの説明.as_deref(),
            寄せ: self.寄せ,
        }
    }

    /// 描き手へ渡す種類。文字を持たず、アイコンと説明を持つボタンはアイコンのボタン、それ以外はボタンである。
    pub(super) fn 描き手へ渡す種類(&self) -> 部品の種類<'static> {
        self.前のアイコン付き().描き手へ渡す種類()
    }
}
