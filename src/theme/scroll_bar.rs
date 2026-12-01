//! スクロールの棒の見た目。egui の既定は、カーソルを乗せるまで棒が出ない浮く棒（`ScrollStyle::floating`）であり、
//! 中身が欄より多くても欄の下が切れただけに見える。テーマを適用すると、乗せていなくても棒が見える固定の棒（`ScrollStyle::solid`）にする。

/// 乗せていなくても見える固定の棒を様式へ書く。棒の幅は egui の固定の棒の既定（6論理画素）のままにして、パネルの横幅を大きく食わせない。
pub(super) fn 常に見える棒を様式へ書く(様式: &mut egui::Style) {
    様式.spacing.scroll = egui::style::ScrollStyle::solid();
}
