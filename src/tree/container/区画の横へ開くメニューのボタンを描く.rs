//! 押すと子の一覧を、ボタンが入っている区画の横へ開くボタンを置く。egui の `MenuButton` は開く場所を指定できないため、
//! 吹き出しを直に組む。基準の矩形を区画の横幅に広げるので、区画の左か右の外に出る。
//! 受け取るのはボタンと一覧の中身、返すのはボタンの応答と一覧が開いていたかの結果である。

use egui::containers::menu::MenuConfig;
use egui::{Popup, Rect, RectAlign, UiKind, UiStackInfo, Widget as _};

// 区画の左にも右にも収まらないときに試す向き。
const 収まらないときの向き: [RectAlign; 5] = [
    RectAlign::RIGHT_START,
    RectAlign::BOTTOM_START,
    RectAlign::BOTTOM_END,
    RectAlign::TOP_START,
    RectAlign::TOP_END,
];

pub(super) fn 区画の横へ開くメニューのボタンを描く(
    ui: &mut egui::Ui,
    土台: egui::Button<'_>,
    中身: impl FnOnce(&mut egui::Ui),
) -> egui::InnerResponse<Option<()>> {
    let 区画の横幅 = ui.max_rect().x_range();
    let 反応 = 土台.ui(ui);
    let 基準 = Rect::from_x_y_ranges(区画の横幅, 反応.rect.y_range());
    let 元の設定 = MenuConfig::find(ui);
    let 設定 = MenuConfig::new()
        .close_behavior(元の設定.close_behavior)
        .style(元の設定.style.clone());
    let 中の結果 = Popup::menu(&反応)
        .anchor(基準)
        .align(RectAlign::LEFT_START)
        .align_alternatives(&収まらないときの向き)
        .close_behavior(設定.close_behavior)
        .style(設定.style.clone())
        .info(
            UiStackInfo::new(UiKind::Menu)
                .with_tag_value(MenuConfig::MENU_CONFIG_TAG, 設定),
        )
        .show(中身);
    egui::InnerResponse::new(中の結果.map(|中| 中.inner), 反応)
}
