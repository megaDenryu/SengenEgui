//! 部品の地と枠を消す。描き手を当てた部品は、egui の部品の地と枠を消して描き、描き手の図形だけを地と輪郭にする。
//! 消すのは、その部品を描くあいだだけである。余白と大きさ（`frame` の有無・内余白）は変えないため、egui が描く部品の寸法は今と同じである。

/// 部品の面を消した見た目を作る。`widgets` の各状態の塗り（`bg_fill`・`weak_bg_fill`）を透明にし、枠線（`bg_stroke`）を無しにする。
/// ボタン・アイコンのボタン・チェックボックスなど、egui が `widgets` の見た目から地と枠を描く部品が使う。
pub(crate) fn 部品の面を消す(見た目: &mut egui::Visuals) {
    for 状態 in [
        &mut 見た目.widgets.noninteractive,
        &mut 見た目.widgets.inactive,
        &mut 見た目.widgets.hovered,
        &mut 見た目.widgets.active,
        &mut 見た目.widgets.open,
    ] {
        状態.bg_fill = egui::Color32::TRANSPARENT;
        状態.weak_bg_fill = egui::Color32::TRANSPARENT;
        状態.bg_stroke = egui::Stroke::NONE;
    }
}

/// 描き手に任せる単独のボタンを置く間の見た目を作る。面を消し、使えない中身の色を描き手が決めるときは、egui の使えない部品の薄めも外す。
/// 薄めは、ボタンを置く間だけ外す。呼ぶ側は、`見た目を変えて描く` の中で呼んで、置き終えたら様式を戻す。
pub(crate) fn 任せるボタンの見た目にする(
    見た目: &mut egui::Visuals,
    描き手が決める使えない中身の色: Option<egui::Color32>,
) {
    部品の面を消す(見た目);
    if 描き手が決める使えない中身の色.is_some() {
        見た目.disabled_alpha = 1.0;
    }
}

/// 選ばれている間の面を消した見た目を作る。egui の選択ボタンは、選ばれている間の面を `selection.bg_fill` で塗る。
/// 範囲選択の地も同じ値なので、文字を範囲選択できる部品には使わない。
pub(crate) fn 選ばれている間の面を消す(見た目: &mut egui::Visuals) {
    見た目.selection.bg_fill = egui::Color32::TRANSPARENT;
}

/// 枠の塗りと線と影を消した枠を作る。モーダルとウィンドウが、egui の既定の枠を元にして、描き手を呼ぶときに使う。
/// 内側の余白は変えない。線は、太さを残して透明にする。egui は枠の外形を、内側の余白に線の太さを足して決めるため、
/// 太さを0にすると中身の位置が線の太さの分だけずれる。
pub(crate) fn 枠の塗りと線と影を消す(枠: egui::Frame) -> egui::Frame {
    let 線の太さ = 枠.stroke.width;
    枠.fill(egui::Color32::TRANSPARENT)
        .stroke(egui::Stroke::new(線の太さ, egui::Color32::TRANSPARENT))
        .shadow(egui::Shadow::NONE)
}

/// 見た目を変えて描き、描き終えたら元の見た目へ戻す。戻すのは様式の全体であり、描く側の閉包が変えた余白などの様式の値も戻る。
/// 変えるのはその部品を描くあいだだけで、後に並ぶ部品へは影響しない。
/// 子の領域を作らないため、egui が部品を置く位置は、変えないときと同じである。
pub(crate) fn 見た目を変えて描く<R>(
    ui: &mut egui::Ui,
    変える: impl FnOnce(&mut egui::Visuals),
    描く: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    let 元の様式 = ui.style().clone();
    変える(ui.visuals_mut());
    let 結果 = 描く(ui);
    ui.set_style(元の様式);
    結果
}
