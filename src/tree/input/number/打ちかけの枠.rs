//! 数値入力の直接入力の打ちかけ（打ったがまだ確定していない状態）を覚え、打ちかけの間だけ枠線を描く。
//! egui の `DragValue` は、直接入力で打った文字を確定するまで値に入れないが、打ったことを答えないため、
//! 打鍵で文字が変わった印を egui の一時記憶に覚える。欄がフォーカスを失うか、値が変わる（確定か矢印キー）まで打ちかけである。

use crate::style::スタイル;
use crate::tree::input::直接入力の経過def::直接入力の経過;

pub(super) fn 打ちかけなら枠を描く(
    ui: &egui::Ui,
    反応: &egui::Response,
    値が変わったか: bool,
    装飾: スタイル,
) {
    let 記憶の識別子 = 反応.id.with("SengenEgui の打ちかけ");
    let 打ちかけか = 直接入力の経過::欄が焦点を持つか(ui.ctx(), 反応.id)
        && !値が変わったか
        && (反応.changed()
            || ui.data(|記憶域| 記憶域.get_temp::<bool>(記憶の識別子).unwrap_or(false)));
    ui.data_mut(|記憶域| 記憶域.insert_temp(記憶の識別子, 打ちかけか));
    if 打ちかけか {
        装飾.部品の周りに枠線を描く(ui.painter(), 反応.rect, ui.visuals());
    }
}
