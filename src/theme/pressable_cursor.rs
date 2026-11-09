//! 押せる部品の上のカーソル。テーマが決めた形を、選ばれた項目と範囲選択の色と同じく egui の一時記憶へ置き、部品が描くときに読む。
//! 注意: egui の `Visuals::interact_cursor` には書かない。egui がその値を部品の描画で読むように変わると、
//! 手のひらにしてはならない部品（ドラッグで操作する部品・描画の欄）の上まで黙って変わるためである。

use crate::カーソルの形;

/// 押せる部品の上のカーソルとは、テーマが決めた、押せる部品の上のカーソルの形のことである。None なら形を変えない。
#[derive(Clone, Copy, Default)]
pub(crate) struct 押せる部品の上のカーソル {
    pub(super) 形: Option<カーソルの形>,
}

impl 押せる部品の上のカーソル {
    fn 識別子() -> egui::Id {
        egui::Id::new("sengen_egui_押せる部品の上のカーソル")
    }

    /// egui の一時記憶へ置く。テーマの適用から呼ぶ。
    pub(super) fn 一時記憶へ置く(self, eguiの本体: &egui::Context) {
        eguiの本体.data_mut(|記憶域| 記憶域.insert_temp(Self::識別子(), self));
    }

    /// 押せる部品の反応にポインタが乗っているなら、テーマが決めた形をカーソルにする。押せる部品を描く箇所は、描いた後にこの関数を呼ぶ。
    /// egui は、無効の部品と、押下を受ける部品が重なった下側の部品の反応を「乗っている」とみなさない。そのため、押せないボタンの上と、
    /// 押せる領域の中の入力欄の上では、形が変わらない。テーマを適用していないか、形が None なら、何もしない。
    pub(crate) fn 当てる(ui: &egui::Ui, 反応: &egui::Response) {
        if !反応.hovered() {
            return;
        }
        let 記憶 = ui
            .data(|記憶域| 記憶域.get_temp::<Self>(Self::識別子()))
            .unwrap_or_default();
        if let Some(形) = 記憶.形 {
            ui.ctx().set_cursor_icon(形);
        }
    }
}
