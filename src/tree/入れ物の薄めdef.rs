//! 入れ物の薄め。`有効(false)` の入れ物は、中の図形と文字へ不透明度の倍率を掛ける。その倍率を入れ物の Ui の札(`egui::UiTags`)に残し、中の部品が読めるようにする。
//! 札は入れ物の Ui の木にだけ付くので、入れ物の中から開いたメニューのような別の層の Ui には伝わらない。`重ね型` が覆った下地へ掛ける薄めは、札を残さない。

const 札の鍵: &str = "sengen_egui_入れ物の薄め";

#[derive(Clone, Copy)]
struct 入れ物の薄めの札(f32); // 入れ物1つが掛けた不透明度の倍率

/// 有効の指定を当てた子の Ui で、`描く` を呼ぶ。無効なら、egui の使えない部品の薄めを掛け、その倍率を札に残す。
pub(crate) fn 有効の指定を当てて描く<R>(
    ui: &mut egui::Ui,
    有効: bool,
    描く: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    let 作り = if 有効 {
        egui::UiBuilder::new()
    } else {
        let 札 = 入れ物の薄めの札(ui.visuals().disabled_alpha());
        egui::UiBuilder::new()
            .ui_stack_info(egui::UiStackInfo::default().with_tag_value(札の鍵, 札))
    };
    ui.scope_builder(作り, |内側| {
        if !有効 {
            内側.disable();
        }
        描く(内側)
    })
    .inner
}

/// Ui を包む入れ物の薄めだけを外した不透明度。入れ物の薄めが掛かっていない Ui では None である。ほかの薄め(覆った下地・領域の現れ方)は残る。
pub(crate) fn find入れ物の薄めを外した不透明度(
    ui: &egui::Ui
) -> Option<f32> {
    let 倍率 = ui
        .stack()
        .iter()
        .filter_map(|段| 段.tags().get_downcast::<入れ物の薄めの札>(札の鍵))
        .map(|札| 札.0)
        .product::<f32>();
    (倍率 > 0.0 && 倍率 < 1.0).then(|| ui.opacity() / 倍率)
}

/// `不透明度` を当てて `描く` を呼び、終えたら元の不透明度へ戻す。指定が無ければ、そのまま呼ぶ。
pub(crate) fn 不透明度を当てて描く<R>(
    ui: &mut egui::Ui,
    不透明度: Option<f32>,
    描く: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    let 元の不透明度 = ui.opacity();
    if let Some(値) = 不透明度 {
        ui.set_opacity(値);
    }
    let 結果 = 描く(ui);
    ui.set_opacity(元の不透明度);
    結果
}
