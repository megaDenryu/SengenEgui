//! ボタンの見た目。ボタンの表示文字列・装飾・有効・大きさの指定と、アイコンだけのボタンかの判定である。応答の型には依存しない。egui のボタンを組む手順は `ボタンの部品を組む.rs` にある。

use crate::icon::アイコン;
use crate::measure::論理画素;
use crate::style::スタイル;
use crate::tree::文字の折り返し方Kind;
use crate::部品の描き手の差し替え::部品の種類;

/// ボタンの見た目とは、ボタンの表示文字列と、装飾と、有効・最小幅・小さい・枠なし・前のアイコン・強調色の上・文字の折り返し方の指定の組のことである。
/// 応答と写す文字列は持たない。
pub(super) struct ボタンの見た目 {
    pub(super) 表示文字列: String,
    pub(super) 装飾値: スタイル,
    pub(super) 有効指定: bool,
    pub(super) 最小幅指定: Option<論理画素>,
    pub(super) 小さい指定: bool,
    pub(super) 枠なし指定: bool,
    pub(super) 前のアイコン: Option<アイコン>,
    pub(super) 強調色の上: bool,
    pub(super) 折り返し方: 文字の折り返し方Kind,
    pub(super) アイコンの説明: Option<String>, // アイコンだけのボタンが必ず持つ説明。文字つきのボタンは持たない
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
            強調色の上: false,
            折り返し方: 文字の折り返し方Kind::折り返さない,
            アイコンの説明: None,
        }
    }

    /// アイコンの説明を、ポインタが乗ったときに出す。egui の `on_hover_text`(押せるときだけ出る)と `on_disabled_hover_text`(押せないときだけ出る)を両方呼ぶので、どちらの状態でも読める。
    /// 説明を持たないボタン(文字つきのボタン)には何もしない。
    pub(super) fn アイコンの説明を付ける(
        &self, 反応: egui::Response
    ) -> egui::Response {
        match &self.アイコンの説明 {
            Some(文) => 反応
                .on_hover_text(文.clone())
                .on_disabled_hover_text(文.clone()),
            None => 反応,
        }
    }

    /// 文字を持たず、前のアイコンだけを持つか。
    fn アイコンだけか(&self) -> bool {
        self.表示文字列.is_empty() && self.前のアイコン.is_some()
    }

    /// 文字も説明も持たず、前のアイコンだけを付けたか。説明を持たない押せるアイコンになるため、アイコンを描かず、失敗の印の「?」を置く。
    pub(super) fn 説明の無いアイコンだけか(&self) -> bool {
        self.アイコンだけか() && self.アイコンの説明.is_none()
    }

    /// 描き手へ渡す種類。文字を持たず、アイコンと説明を持つボタンはアイコンのボタン、それ以外はボタンである。
    pub(super) fn 描き手へ渡す種類(&self) -> 部品の種類<'static> {
        if self.アイコンだけか() && self.アイコンの説明.is_some() {
            部品の種類::アイコンのボタン
        } else {
            部品の種類::ボタン
        }
    }
}
