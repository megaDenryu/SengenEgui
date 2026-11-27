//! 枠の描き手の見本。既定の矩形の枠の代わりに、角を丸めたタブと、前のタブの下の強調線と、タブバーの下の細い線で枠を描く。
//! 枠の描き手は egui の `Painter` を呼ばず、枠を描く材料の矩形と見た目を読み、図形を描き先へ足すだけである。
//! 中身の余白とタブバーの高さとタブの間隔は、枠の寸法で既定から変えている。

use sengen_egui::{
    eguiの図形, 余白画素, 枠の寸法, 枠の描き手, 枠を描く材料, 画素
};

use crate::panels::見本のパネル;

const タブの角丸: f32 = 6.0;
const 強調線の太さ: f32 = 2.0;
const タブバーの下の線の太さ: f32 = 1.0;

/// 枠の描き手の見本とは、角を丸めたタブを描く枠の描き手のことである。
pub struct 枠の描き手の見本;

impl 枠の描き手<見本のパネル> for 枠の描き手の見本 {
    fn 中身の下に描く(
        &self,
        材料: &枠を描く材料<'_, 見本のパネル>,
        描き先: &mut Vec<eguiの図形>,
    ) {
        let 見た目 = 材料.見た目();
        描き先.push(eguiの図形::rect_filled(
            材料.タブバーの矩形().eguiへ渡す値(),
            0.0,
            見た目.faint_bg_color,
        ));
        for タブ in 材料
            .奥のタブ()
            .iter()
            .filter(|タブ| タブ.ポインタが乗っているか())
        {
            描き先.push(eguiの図形::rect_filled(
                タブ.矩形().eguiへ渡す値(),
                タブの角丸,
                見た目.widgets.hovered.weak_bg_fill,
            ));
        }
        if let Some(タブ) = 材料.前のタブ() {
            let 矩形 = タブ.矩形().eguiへ渡す値();
            描き先.push(eguiの図形::rect_filled(
                矩形,
                タブの角丸,
                見た目.selection.bg_fill,
            ));
            描き先.push(eguiの図形::rect_filled(
                矩形.with_min_y(矩形.bottom() - 強調線の太さ),
                0.0,
                見た目.selection.stroke.color,
            ));
        }
        if 材料.中身の地を塗るか() {
            描き先.push(eguiの図形::rect_filled(
                材料.中身の矩形().eguiへ渡す値(),
                0.0,
                見た目.panel_fill,
            ));
        }
    }

    fn 中身の上に描く(
        &self,
        材料: &枠を描く材料<'_, 見本のパネル>,
        描き先: &mut Vec<eguiの図形>,
    ) {
        let タブバー = 材料.タブバーの矩形().eguiへ渡す値();
        描き先.push(eguiの図形::rect_filled(
            タブバー.with_min_y(タブバー.bottom() - タブバーの下の線の太さ),
            0.0,
            材料.見た目().widgets.noninteractive.bg_stroke.color,
        ));
    }

    fn 枠の寸法(&self) -> 枠の寸法 {
        枠の寸法::default()
            .withタブバーの高さ(画素(28.0))
            .with中身の余白(余白画素(2))
            .withタブの間隔(画素(2.0))
    }
}
