//! 折り返す横並びと残りの長さを渡す並べ方の、egui の複数回の描画のやりとり。子を置き直す回の描画を捨てて同じ入力でもう一度描くよう egui へ求め、
//! 子が置き直しか描画を捨てることを求めたか(子の大きさがこの回だけの仮のものか)を、要求の数で見る。

// 描き直しの要求の数とは、この回までに折り返す横並びか残りの長さを渡す並べ方が子を置き直すと決めた通しの数と、egui がこの回の出力に積んだ描画を捨てる要求
// (`request_discard`)の数の組のことである。子を描く前に読み、描いた後の数と比べる。入れ子の折り返す横並びや egui の表など、
// 仮の大きさで描いた部品はどちらかを増やすので、外側の容器はその回の大きさを覚えない。入力のある回は捨てる要求を積まないので、
// 置き直しの数も数える。
#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::tree::container) struct 描き直しの要求の数 {
    置き直し: u64,
    捨てる要求: usize,
}

impl 描き直しの要求の数 {
    pub(in crate::tree::container) fn from今の回(ctx: &egui::Context) -> Self {
        Self {
            置き直し: ctx
                .data(|記憶域| 記憶域.get_temp::<u64>(置き直しの数の識別子()))
                .unwrap_or(0),
            捨てる要求: ctx.output(|出力| 出力.request_discard_reasons.len()),
        }
    }

    // 読んだ後に要求が増えたか。
    pub(in crate::tree::container) fn 増えたか(self, ctx: &egui::Context) -> bool {
        Self::from今の回(ctx) != self
    }
}

// 子を置き直すので、この回の描画を捨てて同じ入力でもう一度描くよう egui へ求める。ただし、この回に入力があるときと、egui がこの回の後に
// もう描かないとき(1フレームに描く回数の上限 `max_passes` に達したとき)は、捨てずに、置き直した配置を次のフレームで描くよう求める。
// 注意: `Context::run` は入力を最初の回にだけ渡す。入力のある回を捨てると、その回の押下・キー・文字・ホイール・ドラッグの動きが失われる。
pub(in crate::tree::container) fn 置き直すので描き直しを求める(ctx: &egui::Context) {
    ctx.data_mut(|記憶域| {
        let 数 = 記憶域.get_temp_mut_or_default::<u64>(置き直しの数の識別子());
        *数 = 数.wrapping_add(1);
    });
    if !入力のある回か(ctx) {
        ctx.request_discard("並べた子の置き場所が変わった");
    }
    if !ctx.will_discard() {
        ctx.request_repaint();
    }
}

// この回に入力があるか。ポインタの移動・押下・離す・ホイール・キー・文字はどれも出来事の列に入り、ファイルのドロップと、上に乗っているファイルは出来事の列の外にある。
fn 入力のある回か(ctx: &egui::Context) -> bool {
    ctx.input(|入力| {
        !入力.events.is_empty()
            || !入力.raw.dropped_files.is_empty()
            || !入力.raw.hovered_files.is_empty()
    })
}

fn 置き直しの数の識別子() -> egui::Id {
    egui::Id::new("折り返す横並びの置き直しの数")
}
