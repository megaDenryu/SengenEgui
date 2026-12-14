//! 読み込み中表示。処理中であることを回転する円弧で示す。

use crate::measure::{大きさの見積もり, 縦横の論理画素, 論理画素};
use crate::tree::大きさを見積もる材料;

/// 読み込み中表示型とは、処理中を回転で示す部品の記述のことである。
pub struct 読み込み中表示型 {
    大きさ指定: Option<論理画素>,
}

impl 読み込み中表示型 {
    pub(crate) fn 新規() -> Self {
        Self {
            大きさ指定: None
        }
    }

    /// 円の直径を指定する。未指定なら周囲の文字の高さに合わせる。
    pub fn 大きさ(mut self, 大きさ: 論理画素) -> Self {
        self.大きさ指定 = Some(大きさ);
        self
    }

    // 大きさの見積もり。1辺の長さは、指定があればその大きさ、無ければ押せる部品の最小の高さになる。
    pub(crate) fn 大きさを見積もる(
        &self,
        材料: &大きさを見積もる材料,
    ) -> 大きさの見積もり {
        let 辺 = self.大きさ指定.unwrap_or(材料.押せる部品の最小の高さ());
        大きさの見積もり::大きさ(縦横の論理画素::生成する(辺, 辺))
    }

    pub(crate) fn 描画する(&self, ui: &mut egui::Ui) -> egui::Response {
        let mut 部品 = egui::Spinner::new();
        if let Some(大きさ) = self.大きさ指定 {
            部品 = 部品.size(大きさ.eguiへ渡す値());
        }
        ui.add(部品)
    }
}
