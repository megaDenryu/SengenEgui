//! 見出しの見た目。折り畳み見出しの見出しの文字・識別子・既定で開く指定・装飾・前のアイコンの組である。応答の型には依存しない。
//! 見出しの1行を置いて描く手順は `見出しの行を描く.rs` にある。

use crate::icon::アイコン;
use crate::measure::論理画素;
use crate::style::スタイル;

/// 見出しの見た目とは、折り畳み見出しの見出しの文字と、開閉の状態を覚える識別子の指定と、最初のフレームで開くかと、装飾と、文字の前に置くアイコンと、そのアイコンの一辺の指定の組のことである。
pub(super) struct 見出しの見た目 {
    pub(super) 見出し: String,
    pub(super) 識別子指定: Option<String>,
    pub(super) 既定で開く指定: bool,
    pub(super) 装飾値: スタイル,
    pub(super) 前のアイコン: Option<アイコン>,
    pub(super) 前のアイコンの一辺指定: Option<論理画素>,
}

impl 見出しの見た目 {
    pub(super) fn 新規(見出し: String) -> Self {
        Self {
            見出し,
            識別子指定: None,
            既定で開く指定: false,
            装飾値: スタイル::無指定,
            前のアイコン: None,
            前のアイコンの一辺指定: None,
        }
    }

    /// 開閉の状態を egui の記憶へ置く鍵の素。識別子の指定があればそれ、無ければ見出しの文字である(egui の `CollapsingHeader` と同じ)。
    pub(super) fn 識別子の素(&self) -> &str {
        self.識別子指定.as_deref().unwrap_or(&self.見出し)
    }
}
