//! 現れたときに焦点を持つ指定。欄が前のフレームで描かれていなかったフレームでだけ、その欄へ焦点を求め、本文の全部を選んだ状態にする。
//!
//! 「前のフレームで描かれていたか」は、欄の識別子で決まる egui の一時記憶に、最後に描いたフレームの番号を置いて調べる。
//! 番号が前のフレームのものでなければ、欄は現れたものとして扱う。欄が描かれなかったフレームがあれば番号は古くなるので、
//! 記憶を消す処理は要らない。同じフレームの2回目の描画（egui の描き直し）では番号が同じなので、焦点を求め直さない。
//! 同じフレームに2つの欄が現れたときは、後に描いた欄が焦点を持つ（egui は最後に求めた欄へ焦点を渡す）。

use egui::text::{CCursor, CCursorRange};

/// 最後に描いたフレームとは、欄を最後に描いたときの egui のフレームの番号のことである。
#[derive(Clone, Copy)]
struct 最後に描いたフレーム(u64);

/// 現れたときの焦点とは、この描画で描く1つの欄について、欄が現れたときの焦点の求め方を持つ値のことである。
/// 欄の識別子は、確定時のみ発行の識別子があればそれから、無ければ描く Ui の次の自動の識別子から作る。
/// 自動の識別子は、同じ Ui の中で先に置いた部品の数が変わると変わるので、欄が現れたと見なされる。
#[derive(Clone, Copy)]
pub(super) struct 現れたときの焦点 {
    欄の識別子: egui::Id,
}

impl 現れたときの焦点 {
    /// これから描く欄の現れたときの焦点。欄を置く前の Ui から作る。
    pub(super) fn from描画前の欄(
        ui: &egui::Ui,
        確定時識別子: Option<&str>,
    ) -> Self {
        let 識別子の元 = match 確定時識別子 {
            Some(識別子) => ui.make_persistent_id(識別子),
            None => ui.next_auto_id(),
        };
        Self {
            欄の識別子: 識別子の元.with("現れたときに焦点を持つ"),
        }
    }

    /// egui の部品の識別子を、この欄の識別子にする。焦点を求める識別子と、部品の識別子を同じにするためである。
    pub(super) fn 部品へ識別子を指定する<'a>(
        self,
        部品: egui::TextEdit<'a>,
    ) -> egui::TextEdit<'a> {
        部品.id(self.欄の識別子)
    }

    /// 欄が前のフレームで描かれていなければ、焦点を求め、本文の全部を選んだ状態にする。欄を置く前に呼ぶ。
    /// 描いたフレームの番号は、現れたかにかかわらず更新する。
    pub(super) fn 現れていれば焦点を求める(self, ui: &egui::Ui, 本文: &str) {
        let 記憶 = ui.ctx();
        let 現在のフレーム = 記憶.cumulative_frame_nr();
        let 前に描いたフレーム = 記憶.data(|データ| {
            データ.get_temp::<最後に描いたフレーム>(self.欄の識別子)
        });
        記憶.data_mut(|データ| {
            データ.insert_temp(
                self.欄の識別子,
                最後に描いたフレーム(現在のフレーム),
            )
        });
        if 前に描いたフレーム.is_some_and(|前| 前.0 + 1 >= 現在のフレーム) {
            return;
        }
        記憶.memory_mut(|メモリ| メモリ.request_focus(self.欄の識別子));
        self.本文の全部を選ぶ(記憶, 本文);
    }

    /// 欄の選択範囲を、本文の先頭から末尾までにする。打ち始めると本文が置き換わる。
    fn 本文の全部を選ぶ(self, 記憶: &egui::Context, 本文: &str) {
        let mut 欄の状態 =
            egui::TextEdit::load_state(記憶, self.欄の識別子).unwrap_or_default();
        欄の状態.cursor.set_char_range(Some(CCursorRange::two(
            CCursor::new(0),
            CCursor::new(本文.chars().count()),
        )));
        egui::TextEdit::store_state(記憶, self.欄の識別子, 欄の状態);
    }
}
