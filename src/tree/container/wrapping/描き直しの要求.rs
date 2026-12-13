//! 折り返す横並びと egui の複数回の描画のやりとり。子を置き直す回の描画を捨てて同じ入力でもう一度描くよう egui へ求め、
//! 子がこの回の描画を捨てるよう求めたか(子の大きさがこの回だけの仮のものか)を、egui の出力に積まれた要求の数で見る。

// 描画を捨てる要求の数とは、egui がこの回の出力に積んだ、描画を捨てる要求(`request_discard`)の数のことである。
// 子を描く前に読み、描いた後の数と比べる。入れ子の折り返す横並びや egui の表など、仮の大きさで描いた部品は要求を積むので、
// 外側の並びはその回の大きさを覚えない。
pub(super) struct 描画を捨てる要求の数(usize);

impl 描画を捨てる要求の数 {
    pub(super) fn from今の回(ctx: &egui::Context) -> Self {
        Self(要求の数を数える(ctx))
    }

    // 読んだ後に要求が増えたか。
    pub(super) fn 増えたか(&self, ctx: &egui::Context) -> bool {
        要求の数を数える(ctx) > self.0
    }
}

// 子を置き直すので、この回の描画を捨てて同じ入力でもう一度描くよう egui へ求める。egui がこの回の後にもう描かないとき
// (1フレームに描く回数の上限 `max_passes` に達したとき)は、置き直した配置を次のフレームで描くよう求める。
pub(super) fn 置き直すので描き直しを求める(ctx: &egui::Context) {
    ctx.request_discard("折り返す横並びの子の置き場所が変わった");
    if !ctx.will_discard() {
        ctx.request_repaint();
    }
}

fn 要求の数を数える(ctx: &egui::Context) -> usize {
    ctx.output(|出力| 出力.request_discard_reasons.len())
}
