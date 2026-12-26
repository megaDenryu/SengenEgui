//! 選択欄の欄と一覧を、egui が覚える識別子。egui の非公開の作り方に頼る知識は、このファイルだけが持つ。

use crate::tree::操作の途中を分ける鍵def::操作の途中を分ける鍵;

/// @contract egui の欄(`ComboBox::from_id_salt`)へ渡す識別子。当たっている `操作の途中を分ける鍵` を混ぜる。
pub(super) fn 欄へ渡す識別子(
    ui: &egui::Ui, 識別子: &str, 世代: u32
) -> egui::Id {
    操作の途中を分ける鍵::識別子へ混ぜる(ui.ctx(), egui::Id::new((識別子, 世代)))
}

/// 指定した世代の欄の一覧を、egui が開閉を覚える識別子。
/// `ComboBox::from_id_salt` は渡された識別子を `Id::new` でもう一度ハッシュし、egui は欄の識別子に "popup" を足して一覧の識別子にする
/// （egui 0.32.3 の `containers/combo_box.rs` の `widget_to_popup_id`）。
pub(super) fn 一覧の識別子(ui: &egui::Ui, 識別子: &str, 世代: u32) -> egui::Id {
    欄の識別子(ui, 識別子, 世代).with("popup")
}

/// 開いている欄の一覧を、`一覧の識別子` の値でも開いていると答えるか。egui の非公開の作り方に頼るため、開き直す前に公開の入口の答えと比べる。
/// 合わなければ、開き直すと開いている一覧が閉じるので、開き直さずに前の世代の一覧を続ける。開発中のビルドでは止めて知らせる。
pub(super) fn 一覧の識別子の作り方が合うか(
    ui: &egui::Ui,
    識別子: &str,
    世代: u32,
) -> bool {
    let 合う = egui::Popup::is_id_open(ui.ctx(), 一覧の識別子(ui, 識別子, 世代));
    debug_assert!(
        合う,
        "egui の選択欄の一覧の識別子の作り方が変わった。`widget_to_popup_id` と比べる"
    );
    合う
}

fn 欄の識別子(ui: &egui::Ui, 識別子: &str, 世代: u32) -> egui::Id {
    ui.make_persistent_id(egui::Id::new(欄へ渡す識別子(ui, 識別子, 世代)))
}

/// 指定した世代の欄の一覧が開いているか。
pub(super) fn 一覧が開いているか(ui: &egui::Ui, 識別子: &str, 世代: u32) -> bool {
    egui::ComboBox::is_open(ui.ctx(), 欄の識別子(ui, 識別子, 世代))
}
