//! 部品が自分で描く印(タブを足す「+」・入りきらないものをまとめた「…」)の代わりに描くアイコンと、そのアイコンだけのボタンの説明の組。

use std::sync::Arc;

use crate::icon::アイコン;
use crate::measure::論理画素;

/// 説明つきの印のアイコンとは、部品が自分で描く印の代わりに描くアイコンと、そのアイコンだけのボタンの説明の組のことである。
/// 文字を持たない押せる部品は意味が読めないため、説明を必ず持つ。
#[derive(Clone, PartialEq)]
pub(super) struct 説明つきの印のアイコン {
    pub(super) アイコン: アイコン,
    pub(super) 説明: Arc<str>,
    /// 無ければ、本文の文字の大きさで描く。
    pub(super) 一辺指定: Option<論理画素>,
}

impl 説明つきの印のアイコン {
    pub(super) fn new(アイコン: &アイコン, 説明: impl Into<String>) -> Self {
        Self {
            アイコン: *アイコン,
            説明: Arc::from(説明.into()),
            一辺指定: None,
        }
    }

    pub(super) fn with一辺(self, 一辺: 論理画素) -> Self {
        Self {
            一辺指定: Some(一辺),
            ..self
        }
    }
}
